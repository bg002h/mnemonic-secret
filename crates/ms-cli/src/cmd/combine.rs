//! `ms combine` — recombine K-of-N codex32 shares into the original secret.
//!
//! Realizes SPEC_ms_v0_2_kofn §3 (`ms combine`). Takes K (or more) distributed
//! share strings; `ms_codec::combine_shares` recovers the secret-at-S and the
//! payload kind (entr / mnem). Emits per `--to`: a BIP-39 phrase (default;
//! mnem → on-wire language, entr → English), raw entropy hex, or a single ms1
//! string. The recovered secret is PrivateKeyMaterial (advisory) and
//! Zeroizing-wrapped.

use bip39::{Language, Mnemonic};
use clap::{Args, ValueEnum};
use ms_codec::codex32::{Codex32String, Fe};
use ms_codec::{Payload, Tag};
use serde_json::to_string;
use zeroize::Zeroizing;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::error::{CliError, Result};
use crate::format::CombineJson;
use crate::language::CliLanguage;

/// Output form for the recovered secret.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub enum CombineTo {
    /// BIP-39 mnemonic phrase (mnem → wire language; entr → English).
    Phrase,
    /// Raw entropy bytes as hex.
    Entropy,
    /// A single unshared ms1 string (re-encodes the recovered secret).
    Ms1,
}

/// `ms combine` arguments.
#[derive(Args, Debug)]
#[command(group = clap::ArgGroup::new("combine_input").required(true).args(["shares", "in_path"]))]
pub struct CombineArgs {
    /// Proceed even though secret material is on the command line.
    ///
    /// Other programs can read a command line while `ms` runs (`ps`, /proc), and the shell
    /// keeps it in its history. For a single-user air-gapped box, or an amnesic Tails session.
    // Read off raw argv by the guard, before clap; never consulted after parsing.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// The distributed share strings to recombine (K or more, distinct indices).
    pub shares: Vec<String>,

    /// Read the shares from FILE, ONE PER LINE, instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// Display separators are stripped per line exactly as the stdin path
    /// already does, so a grouped card typed back off metal re-ingests.
    #[arg(long = "in", value_name = "FILE")]
    pub in_path: Option<std::path::PathBuf>,

    /// Output form for the recovered secret. Default `phrase`.
    #[arg(long, value_enum, default_value = "phrase")]
    pub to: CombineTo,

    /// Emit a single JSON object on stdout instead of text.
    #[arg(long)]
    pub json: bool,

    /// Write the recovered secret to a new owner-only file.
    #[arg(
        long,
        value_name = "FILE",
        help = "Write the recovered secret in the --to form (a preimage under --to phrase: its 64 hex) to a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. Stdout then carries no secret: text mode keeps only the public lines and --json prints only public fields. FILE may not be an input or, when ms prints on stdout, a file that stdout is redirected to (refused, exit 8, even with --replace). `-` means stdout and cannot be used with --json. On Unix, where stream output is allowed, name only a FIFO you own with no group or other access (mkfifo -m 600), or your own terminal."
    )]
    pub out: Option<std::path::PathBuf>,

    #[arg(
        long,
        help = "Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has."
    )]
    pub replace: bool,
}

/// Where a share was read, for the two-strings refusal.
enum From<'a> {
    Argument,
    StdinLine,
    FileLine(&'a std::path::Path),
}

/// Keep one stripped argument or line as a share. One that holds two ms1 strings is refused as that:
/// it is not taken apart, and it is not one damaged share.
fn push_one(
    out: &mut crate::parse::LockedInput<Vec<String>>,
    share: String,
    from: From<'_>,
) -> Result<()> {
    let n = crate::parse::ms1_strings_in(&share);
    if n < 2 {
        out.push_share(share);
        return Ok(());
    }
    drop(Zeroizing::new(share));
    Err(CliError::BadInput(match from {
        From::Argument => format!(
            "one argument holds {n} ms1 strings; give each in its own argument: \
             `ms combine <share> <share>`"
        ),
        From::StdinLine => format!(
            "one line of stdin holds {n} ms1 strings; put each on its own line: `ms combine -`"
        ),
        From::FileLine(p) => format!(
            "one line of {} holds {n} ms1 strings; put each on its own line: \
             `ms combine --in FILE`",
            crate::argv_guard::flag_path("--in", p)
        ),
    }))
}

/// Read the share strings: positional `args` minus a leading `-`, which means
/// "read one share per line from stdin" (parallel to `ms split | ms combine -`
/// and mk-cli's `read_mk1_strings`). Each share (positional OR stdin line) is
/// stripped of mstring display separators (SPEC §3.2 / §15 C1+C3) so a grouped
/// or unbroken card both re-ingest. Shares are secret-equivalent → Zeroizing.
fn read_shares(
    args: &[String],
    in_path: Option<&std::path::Path>,
) -> Result<crate::parse::LockedInput<Vec<String>>> {
    let mut out = crate::parse::LockedInput::shares();
    // `--in` reads one share per line, separators stripped per line -- the
    // SAME loop the `-` path runs, so a grouped card re-ingests either way.
    // §6j J1: `--in -` with no positional shares is the positional `-` branch below.
    let in_path = match in_path {
        Some(p) if p == std::path::Path::new("-") && args.is_empty() => {
            return read_shares(&["-".to_string()], None);
        }
        other => other,
    };
    if let Some(p) = in_path {
        if !args.is_empty() {
            return Err(CliError::Usage(format!(
                "cannot read shares from both {} and the argument channel \
                 (one input source per invocation)",
                crate::argv_guard::flag_path("--in", p)
            )));
        }
        let buf = crate::parse::read_in_file(p)?;
        for line in buf.lines() {
            let s = crate::format::strip_display_separators(line);
            if !s.is_empty() {
                push_one(&mut out, s, From::FileLine(p))?;
            }
        }
        if out.is_empty() {
            return Err(CliError::BadInput(format!(
                "{} held no shares (expected one share per line)",
                crate::argv_guard::flag_path("--in", p)
            )));
        }
        return Ok(out);
    }
    // The override substitutes each admitted share with `-`, one for one, so
    // the first `admitted.len()` `-` markers are placeholders and any further
    // `-` is the user's genuine stdin request (F-679: the first `-` used to
    // drain every admitted share and the user's own `-` was then dropped).
    let mut admitted = crate::argv_guard::admitted(crate::argv_guard::CH_POSITIONAL)
        .unwrap_or(&[])
        .iter();
    let mut consumed_stdin = false;
    for a in args {
        if a == "-" {
            if let Some(share) = admitted.next() {
                let s = crate::format::strip_display_separators(share);
                if !s.is_empty() {
                    push_one(&mut out, s, From::Argument)?;
                }
                continue;
            }
            if consumed_stdin {
                // Already consumed stdin; ignore additional `-` markers.
                continue;
            }
            consumed_stdin = true;
            let buf = crate::parse::read_record_stdin("the shares", true)?;
            for line in buf.lines() {
                let s = crate::format::strip_display_separators(line);
                if !s.is_empty() {
                    push_one(&mut out, s, From::StdinLine)?;
                }
            }
        } else {
            let s = crate::format::strip_display_separators(a);
            push_one(&mut out, s, From::Argument)?;
        }
    }
    if out.is_empty() {
        return Err(CliError::BadInput(
            "the input is empty: expected at least one share (positional or via stdin with '-')"
                .into(),
        ));
    }
    Ok(out)
}

/// Does this invocation read the shares from standard input: `--in -` with no positional share, or a
/// `-` positional beyond the ones the argv guard substituted for admitted shares.
fn reads_stdin(args: &CombineArgs) -> bool {
    match args.in_path.as_deref() {
        Some(p) if p == std::path::Path::new("-") => args.shares.is_empty(),
        Some(_) => false,
        None => {
            let admitted = crate::argv_guard::admitted(crate::argv_guard::CH_POSITIONAL)
                .map_or(0, |a| a.len());
            args.shares.iter().filter(|a| *a == "-").count() > admitted
        }
    }
}

/// Run `ms combine`. Writes the recovered secret to stdout per the `--to` form.
pub fn run(mut args: CombineArgs) -> Result<u8> {
    // The checks that run before any share is read (spec section 5). Stdout carries something
    // only under `--json` or `--to phrase`.
    let reads_stdin = reads_stdin(&args);
    crate::out::gate_out_before_input(
        &mut args.out,
        args.replace,
        args.json,
        "combine",
        args.in_path.as_deref(),
        args.json || args.to == CombineTo::Phrase,
        reads_stdin,
    )?;
    let out_file = args.out.as_deref().map(|path| crate::out::OutTarget {
        path,
        replace: args.replace,
        verb: "combine",
    });
    // The share strings themselves are secret-equivalent — wrap them. `-` reads
    // one share per line from stdin; display separators are stripped per share.
    let shares = read_shares(&std::mem::take(&mut args.shares), args.in_path.as_deref())?;

    // Recover the secret. combine_shares surfaces the §2 error taxonomy
    // (SecretShareSuppliedToCombine / Codex32(ThresholdNotPassed/Mismatched*/
    // RepeatedIndex)) which the From<ms_codec::Error> mapping + codex32_friendly
    // render into clean messages.
    let (_tag, payload, bits): (Tag, Payload, u8) =
        match ms_codec::combine_shares_with_leftover_bits(&shares) {
            Ok(r) => r,
            Err(e) => {
                let exhausted = note_failing_checksums(&shares);
                let err = crate::error::foreign_shares(&shares, &e)
                    .unwrap_or_else(|| two_sets(&shares, e).into());
                if let (
                    true,
                    CliError::Codex32(e @ ms_codec::codex32::Error::InvalidChecksum { .. }),
                ) = (exhausted, &err)
                {
                    return Err(CliError::FormatViolation {
                        underlying_kind: "Codex32",
                        message: crate::codex32_friendly::checksum_advice(e, false),
                        details: err.details(),
                    });
                }
                return Err(err);
            }
        };
    crate::advisory::warn_shares_bits(&mut std::io::stderr().lock(), bits);

    // Extract the entropy + language for rendering. The on-wire language byte is
    // authoritative for mnem; entr renders as English.
    let (entropy, language, kind): (Zeroizing<Vec<u8>>, CliLanguage, &'static str) = match &payload
    {
        Payload::Entr(b) => (Zeroizing::new(b.clone()), CliLanguage::English, "entr"),
        Payload::Mnem {
            language: wire_code,
            entropy,
        } => {
            let lang = CliLanguage::from_code(*wire_code).unwrap_or(CliLanguage::English);
            (Zeroizing::new(entropy.clone()), lang, "mnem")
        }
        Payload::Preimage(x) => {
            // A recovered preimage prints as `decode` does and never as words
            // under `--to phrase` (the default). `--to entropy` and `--to ms1`
            // are honoured below with its 32 bytes, as for a seed.
            if args.to == CombineTo::Phrase {
                return crate::cmd::decode::emit_preimage(x, args.json, out_file.as_ref());
            }
            (Zeroizing::new(x.to_vec()), CliLanguage::English, "preimage")
        }
        // ms_codec::Payload is #[non_exhaustive]; guard against future variants.
        _ => unreachable!("combine_shares returned an unknown Payload variant"),
    };

    // The file is written before anything is printed on stdout or stderr, so a failed write ends
    // the run with its own text first (plan leg of T19) and stdout empty (spec 1.1, DP5).
    let public_only = out_file.is_some();
    if let Some(o) = &out_file {
        let body = artifact_body(args.to, &payload, &entropy, language)?;
        o.write(&body)?;
    }

    // First on stderr, for any kind but preimage, text and JSON (spec 1.10).
    if kind != "preimage" {
        eprintln!("{}", super::split::PASSPHRASE_NOTE);
    }
    match args.to {
        // --to phrase re-renders the words in-language → no loss → no advisory.
        CombineTo::Phrase => emit_phrase(&entropy, language, kind, args.json, public_only)?,
        // L26: --to entropy DROPS the wordlist language → advisory (stderr-only,
        // exit 0; non-English only). The hex itself is correct + unchanged.
        CombineTo::Entropy => {
            emit_entropy(&entropy, kind, args.json, public_only)?;
            // Bare hex drops the kind, and a preimage's 64 hex look exactly like
            // seed entropy (FIX_bughunt_ms #4). Text mode only: `--json` carries
            // `kind`.
            if matches!(payload, Payload::Preimage(_)) && !args.json {
                eprintln!("{PREIMAGE_AS_ENTROPY_WARNING}");
            }
            crate::advisory::non_english_seed_advisory(
                &mut std::io::stderr().lock(),
                language,
                "raw entropy",
            );
        }
        // --to ms1 re-encodes the mnem payload (carries the language byte) → no
        // loss → no advisory.
        CombineTo::Ms1 => emit_ms1(&payload, &entropy, kind, args.json, public_only)?,
    }

    if crate::out::stdout_carries_the_artifact(args.out.as_deref()) {
        emit_output_class_advisory(
            OutputClass::PrivateKeyMaterial,
            true,
            &mut std::io::stderr().lock(),
        );
    }
    Ok(0)
}

/// Two shares with one index and different ids are of two sets, not one share given twice.
fn two_sets(shares: &[String], e: ms_codec::Error) -> ms_codec::Error {
    use ms_codec::codex32::Error as Codex32Error;
    // `ms1`, the threshold digit, four characters of id, the index.
    let field = |s: &String, r: std::ops::Range<usize>| s.get(r).map(str::to_ascii_lowercase);
    if matches!(e, ms_codec::Error::Codex32(Codex32Error::RepeatedIndex(_))) {
        for (i, a) in shares.iter().enumerate() {
            for b in &shares[i + 1..] {
                if let (Some(x), Some(y)) = (field(a, 4..8), field(b, 4..8)) {
                    if x != y && field(a, 8..9) == field(b, 8..9) {
                        return ms_codec::Error::Codex32(Codex32Error::MismatchedId(x, y));
                    }
                }
            }
        }
    }
    e
}

/// Bug hunt 2026-11-25 ms#1: a set with one damaged share failed with a bare
/// checksum error that named no share. Name each share (by its place in the
/// input, never its text) whose checksum fails, and the verb that can propose
/// a correction. The error itself, its kind and exit code are unchanged.
fn note_failing_checksums(shares: &[String]) -> bool {
    let mut exhausted = false;
    let n = shares.len();
    // Places (from 1) of the shares that got a note.
    let mut noted: Vec<usize> = Vec::new();
    for (i, share) in shares.iter().enumerate() {
        let what = match ms_codec::correct_codeword(share) {
            Ok((corrected, fixes)) => {
                drop(Zeroizing::new(corrected));
                if fixes.is_empty() {
                    if share.as_bytes()[3] == b'0' {
                        // `ms decode` refuses a sound string without a card length.
                        let what = match ms_codec::correct_checksum(share) {
                            Ok(_) => "a single card, not a share: `ms decode` reads it",
                            Err(_) => "a single string, not a share",
                        };
                        eprintln!("note: share {} of {n} is {what}", i + 1);
                        noted.push(i + 1);
                    }
                    continue;
                }
                "does not pass its checksum; `ms repair --in FILE` (that share alone, in \
                 FILE) can propose a correction, as an unverified candidate"
            }
            // A sound checksum on a string no card has the length of: nothing to say about
            // the checksum (the error that follows names the length).
            Err(ms_codec::Error::NoCardLength { .. })
                if ms_codec::codex32::Codex32String::from_string(share.clone()).is_ok() =>
            {
                continue;
            }
            // Deep read 2026-12-25: name the length, in the words `ms repair` prints.
            Err(e @ ms_codec::Error::NoCardLength { .. }) => {
                eprintln!("note: share {} of {n}: {e}", i + 1);
                noted.push(i + 1);
                continue;
            }
            Err(ms_codec::Error::TooManyErrors { .. }) => {
                exhausted = true;
                if let Some(gap) = super::repair::long_erasure_run(share) {
                    eprintln!(
                        "note: share {} of {n} has {}",
                        i + 1,
                        super::repair::gap_message(gap)
                    );
                    noted.push(i + 1);
                    continue;
                }
                "does not pass its checksum, with more errors than `ms repair` can correct"
            }
            Err(ms_codec::Error::Codex32(ms_codec::codex32::Error::InvalidChar(_))) => {
                "holds a character that is not in the codex32 alphabet (b, i, o or 1 among \
                 them), which `ms repair` does not correct; check that character against the share"
            }
            Err(_) => "is not an ms1 share string",
        };
        eprintln!("note: share {} of {n} {what}", i + 1);
        noted.push(i + 1);
    }
    note_shares_to_leave_out(shares, &noted);
    exhausted
}

/// Deep read 2026-12-25: when the shares that got no note are enough and of one set, say which to
/// leave out. `ms` leaves none out itself; the secret this trial recovers is dropped (and wiped) at once.
fn note_shares_to_leave_out(shares: &[String], noted: &[usize]) {
    if noted.is_empty() {
        return;
    }
    let mut rest = crate::parse::LockedInput::shares();
    for (i, share) in shares.iter().enumerate() {
        if !noted.contains(&(i + 1)) {
            rest.push_share(share.clone());
        }
    }
    if ms_codec::combine_shares(&rest).is_err() || !are_of_one_set(shares, noted, &rest) {
        return;
    }
    let places: Vec<String> = noted.iter().map(usize::to_string).collect();
    let which = match places.split_last() {
        Some((last, head)) if !head.is_empty() => {
            format!("shares {} and {last}", head.join(", "))
        }
        _ => format!("share {}", places.concat()),
    };
    eprintln!(
        "note: the other shares are enough without {which}: leave {which} out and run \
         `ms combine` again"
    );
}

/// Are the shares of `rest`, which combine, of one set? Exactly K shares of two sets with one id can
/// combine too, to a secret of neither. More than K have checked each other. For exactly K a noted
/// share must bear them out: at an index that none of them has they make a share which it matches in
/// all but a third of the characters (chance gives a match in about one of 32).
fn are_of_one_set(shares: &[String], noted: &[usize], rest: &[String]) -> bool {
    // `rest` combined, so each string is `ms1`, the threshold digit, four characters of id, the index.
    if rest.len() > usize::from(rest[0].as_bytes()[3] - b'0') {
        return true;
    }
    let Ok(set) = rest
        .iter()
        .map(|s| Codex32String::from_string(s.to_ascii_lowercase()))
        .collect::<std::result::Result<Vec<_>, _>>()
    else {
        return false;
    };
    let has = |c: char| {
        rest.iter()
            .any(|s| s[8..9].eq_ignore_ascii_case(&c.to_string()))
    };
    "qpzry9x8gf2tvdw0s3jn54khce6mua7l"
        .chars()
        .filter(|&c| !has(c))
        .filter_map(|c| Codex32String::interpolate_at(&set, Fe::from_char(c).ok()?).ok())
        .any(|made| {
            let made = Zeroizing::new(made.to_string());
            noted
                .iter()
                .any(|&place| changes_at_most(&shares[place - 1], &made, made.len() / 3))
        })
}

/// Do at most `most` changed, missing or extra characters turn `a` into `b`, in either case?
fn changes_at_most(a: &str, b: &str, most: usize) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len().abs_diff(b.len()) > most {
        return false;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let kept = diagonal + usize::from(!x.eq_ignore_ascii_case(y));
            diagonal = row[j + 1];
            row[j + 1] = kept.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()] <= most
}

/// stderr line for `--to entropy` on a preimage share set, text mode only.
const PREIMAGE_AS_ENTROPY_WARNING: &str = "warning: these 64 hex characters are a hashlock \
     PREIMAGE, not seed entropy \u{2014} the first spend of the hash path publishes them in the \
     clear, so never use them as a seed (ms encode, ms split or ms derive --hex); --to ms1 \
     prints the preimage plate string";

/// The `--out` file body for the `--to` form: the phrase, the entropy hex or the ms1 string, each
/// followed by a newline (a preimage under `--to phrase` never gets here: `emit_preimage` writes it).
fn artifact_body(
    to: CombineTo,
    payload: &Payload,
    entropy: &[u8],
    language: CliLanguage,
) -> Result<Zeroizing<String>> {
    let body = match to {
        CombineTo::Phrase => {
            let lang: Language = language.into();
            // SAFETY: third-party-blocked, as in `emit_phrase`.
            Mnemonic::from_entropy_in(lang, entropy)
                .expect("combine_shares validates entropy length; from_entropy_in cannot fail")
                .to_string()
        }
        CombineTo::Entropy => hex::encode(entropy),
        CombineTo::Ms1 => ms_codec::encode(payload.kind().single_tag(), payload)?,
    };
    Ok(Zeroizing::new(format!("{body}\n")))
}

/// Render the recovered secret as a BIP-39 phrase in its language.
fn emit_phrase(
    entropy: &[u8],
    language: CliLanguage,
    kind: &'static str,
    json: bool,
    public_only: bool,
) -> Result<()> {
    let lang: Language = language.into();
    // SAFETY: third-party-blocked — `bip39::Mnemonic` has no Drop+Zeroize;
    // FOLLOWUP `rust-bip39-mnemonic-zeroize-upstream`.
    let mnemonic = Mnemonic::from_entropy_in(lang, entropy)
        .expect("combine_shares validates entropy length; from_entropy_in cannot fail");
    let phrase: Zeroizing<String> = Zeroizing::new(mnemonic.to_string());
    let word_count = phrase.split_whitespace().count();

    if json {
        let json = CombineJson {
            schema_version: "1",
            kind: kind.to_string(),
            ms1: None,
            entropy_hex: (!public_only).then(|| hex::encode(entropy)),
            phrase: (!public_only).then(|| phrase.to_string()),
            language: Some(language.as_str()),
            language_defaulted: Some(kind == "entr"),
            word_count: Some(word_count),
        };
        // cycle-15 Lane M (slug #8, defense-in-depth): scrub the serialized
        // secret-bearing JSON buffer on drop.
        let s: Zeroizing<String> = Zeroizing::new(
            to_string(&json).map_err(|e| CliError::Internal(format!("json serialization: {e}")))?,
        );
        println!("{}", *s);
    } else {
        if !public_only {
            println!("entropy: {}", hex::encode(entropy));
            println!("phrase: {}", *phrase);
        }
        // Bug hunt 2026-11-25 ms#2: an Entr share set carries no wordlist
        // language, so "english" is a default, not a fact read off the shares.
        // Say so the way `ms decode` does for an Entr card.
        if kind == "entr" {
            println!(
                "language: {} ({} words, default — verify against your records)",
                language.as_str(),
                word_count
            );
        } else {
            println!("language: {} ({} words)", language.as_str(), word_count);
        }
        println!("kind: {kind}");
    }
    // The same note in text and JSON mode: the language is a default, not a fact read off the shares.
    if kind == "entr" {
        eprintln!(
            "note: these shares carry no wordlist language, so the phrase is shown in the \
             default '{}'; if your wallet was created with a different wordlist, recombine \
             with --to ms1 and decode that card with `ms decode --language <lang>`.",
            language.as_str()
        );
    }
    Ok(())
}

/// Render just the raw entropy hex.
fn emit_entropy(entropy: &[u8], kind: &'static str, json: bool, public_only: bool) -> Result<()> {
    if json {
        let json = CombineJson {
            schema_version: "1",
            kind: kind.to_string(),
            ms1: None,
            entropy_hex: (!public_only).then(|| hex::encode(entropy)),
            phrase: None,
            language: None,
            language_defaulted: None,
            word_count: None,
        };
        // cycle-15 Lane M (slug #8, defense-in-depth): scrub the serialized
        // secret-bearing JSON buffer on drop.
        let s: Zeroizing<String> = Zeroizing::new(
            to_string(&json).map_err(|e| CliError::Internal(format!("json serialization: {e}")))?,
        );
        println!("{}", *s);
    } else if !public_only {
        println!("{}", hex::encode(entropy));
    }
    Ok(())
}

/// Re-encode the recovered secret as a single (unshared) ms1 string.
fn emit_ms1(
    payload: &Payload,
    entropy: &[u8],
    kind: &'static str,
    json: bool,
    public_only: bool,
) -> Result<()> {
    let ms1: Zeroizing<String> =
        Zeroizing::new(ms_codec::encode(payload.kind().single_tag(), payload)?);
    if json {
        let json = CombineJson {
            schema_version: "1",
            kind: kind.to_string(),
            ms1: (!public_only).then(|| ms1.to_string()),
            entropy_hex: (!public_only).then(|| hex::encode(entropy)),
            phrase: None,
            language: None,
            language_defaulted: None,
            word_count: None,
        };
        // cycle-15 Lane M (slug #8, defense-in-depth): scrub the serialized
        // secret-bearing JSON buffer on drop.
        let s: Zeroizing<String> = Zeroizing::new(
            to_string(&json).map_err(|e| CliError::Internal(format!("json serialization: {e}")))?,
        );
        println!("{}", *s);
    } else if !public_only {
        println!("{}", *ms1);
    }
    Ok(())
}

#[cfg(test)]
mod input_tests {
    use super::*;
    #[test]
    fn combine_input_named_file_leaves_stdin_free() {
        #[derive(clap::Parser)]
        struct Options {
            #[command(flatten)]
            args: CombineArgs,
        }
        use clap::Parser;
        for (path, expected) in [("shares.txt", false), ("./-", false), ("-", true)] {
            let opts = Options::try_parse_from(["combine", "--in", path]).unwrap();
            assert_eq!(reads_stdin(&opts.args), expected);
        }
    }

    #[test]
    fn combine_input_conflicting_dash_keeps_both_channels() {
        assert!(matches!(
            read_shares(&["placeholder".into()], Some(std::path::Path::new("-"))),
            Err(CliError::Usage(msg)) if msg.contains("cannot read shares from both")
        ));
    }
}
