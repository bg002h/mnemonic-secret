//! `ms encode` — produce an ms1 string from a BIP-39 mnemonic (or hex entropy).
//!
//! Realizes SPEC §2.1 (full command surface), §4 (multi-line stdout + stderr
//! engraving card + 5-char chunked form), §5.1 (--json schema).

use std::io::Write;

use bip39::{Language, Mnemonic};
use clap::Args;
use hex::FromHex;
use ms_codec::{Payload, Tag};
use serde_json::to_string;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::error::{CliError, Result};
use crate::format::{render_grouped, EncodeJson};
use crate::language::CliLanguage;
use crate::parse::{read_input, read_phrase_input, Source};

/// `ms encode` arguments.
///
/// `--phrase` and `--hex` form a mutually-exclusive group; exactly one MUST
/// be supplied. The `#[command(group = ...)]` declaration scopes the exclusion
/// to just `phrase` + `hex`; encode_arg_group_violations.rs (Phase 4) tests
/// this with exit 64 on both-supplied and neither-supplied inputs.
#[derive(Args, Debug)]
#[command(group = clap::ArgGroup::new("input").required(true).args(["phrase", "hex", "in_path"]))]
pub struct EncodeArgs {
    #[arg(
        long,
        value_name = "FILE",
        help = "Write a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. `-` means stdout and cannot be used with --json. FILE cannot be the --in file or a file read on stdin. On Unix, where stream output is allowed, name only a FIFO you own with no group or other access (mkfifo -m 600), or your own terminal."
    )]
    pub out: Option<std::path::PathBuf>,

    #[arg(
        long,
        help = "Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has."
    )]
    pub replace: bool,

    /// Proceed even though secret material is on the command line.
    ///
    /// Other programs can read a command line while `ms` runs (`ps`, /proc), and the shell
    /// keeps it in its history. For a single-user air-gapped box, or an amnesic Tails session.
    // Read off raw argv by the guard, before clap; never consulted after parsing.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// BIP-39 mnemonic. Use `-` to read from stdin.
    #[arg(long)]
    pub phrase: Option<String>,

    /// Hex-encoded entropy bytes (16/20/24/28/32 B = 32/40/48/56/64 hex chars).
    #[arg(long)]
    pub hex: Option<String>,

    /// Read the BIP-39 PHRASE from FILE (never hex — use `--hex - < FILE`). `-` reads stdin; a file named `-` is `./-`.
    ///
    /// `--in` always means a phrase; `ms` does not guess what a file holds, because a wrong guess
    /// would give a valid card of another wallet.
    #[arg(long = "in", value_name = "FILE")]
    pub in_path: Option<std::path::PathBuf>,

    /// BIP-39 wordlist for the input phrase. A --hex card carries no language,
    /// so a non-English value with --hex is refused (use the phrase instead).
    #[arg(long, default_value = "english")]
    pub language: CliLanguage,

    /// Suppress the stderr engraving card: the word count, language and
    /// passphrase lines (for tooling). The ms1 itself is on stdout either way.
    #[arg(long)]
    pub no_engraving_card: bool,

    /// Group the ms1 on stdout every N characters, for hand engraving
    /// (0 = unbroken, the default). `--out` receives the same bytes, also
    /// under `--json`; the `--json` report stays unbroken.
    #[arg(long, default_value_t = 0)]
    pub group_size: u16,

    /// Separator between groups: `space` (or the literal " ").
    /// `hyphen` and `comma` are no longer emitted; a card already
    /// grouped with them still decodes.
    #[arg(long, default_value = "space", value_parser = crate::format::SeparatorParser)]
    pub separator: char,

    /// Emit a single JSON object on stdout instead of multi-line text.
    #[arg(long)]
    pub json: bool,
}

/// Resolve a secret source (`--phrase` / `--hex`) to a `(Payload, language_for_card)`
/// pair — the shared entropy-resolution + AUTO-route used by `ms encode` AND
/// `ms split` (Task 2.1). Extracted verbatim from the former `encode::run`
/// inline logic.
///
/// - A non-English `--phrase` → `Payload::Mnem { language, entropy }` (the
///   wordlist language survives onto the wire).
/// - An English `--phrase` OR `--hex` → `Payload::Entr(entropy)` (byte-identical
///   to v0.1).
///
/// The 2nd tuple element is `language_for_card`: `Some(language.as_str())` for a
/// phrase (the BIP-39 wordlist used to parse it), `None` for `--hex`. A bare
/// `Payload` cannot tell an English phrase from `--hex` (both → `Payload::Entr`),
/// so callers that surface a `language` field MUST use this 2nd element rather
/// than re-deriving from the `Payload`.
///
/// Exactly one of `phrase` / `hex` MUST be `Some` (clap's required group enforces
/// this for both `encode` and `split`); both-`None` is a defensive `BadInput`.
pub(crate) fn resolve_secret_payload(
    phrase: Option<&str>,
    hex: Option<&str>,
    in_path: Option<&std::path::Path>,
    language: CliLanguage,
    verb: &str,
    json: bool,
    group_size: u16,
) -> Result<(Payload, Option<&'static str>)> {
    use zeroize::Zeroizing;

    // Bug hunt 2026-11-25 ms#2: `--hex` mints a language-less Entr card, so an
    // explicit non-English `--language` would be accepted and dropped, and the
    // backup would restore by default to the ENGLISH wallet -- a different seed
    // (`ms derive --hex --language` honours the same pair, so the operator has
    // every reason to think it took). Refuse the pair before anything is read,
    // and name the channel that keeps the language. English is the Entr default,
    // so `--language english` with `--hex` stays accepted, and no card changes.
    if in_path.is_none() && phrase.is_none() && hex.is_some() && language != CliLanguage::English {
        let lang = language.as_str();
        let report = if json { " --json" } else { "" };
        return Err(CliError::Usage(format!(
            "--language {lang} has no effect with --hex: a card minted from hex entropy carries \
             no wordlist language, so it would restore as English by default (a different \
             wallet). To keep the language on the card, give the {lang} phrase instead: \
             ms {verb} --phrase - --language {lang}{report} --group-size {group_size} (or replace --phrase - with --in FILE)"
        )));
    }

    // clap's mutually-exclusive group enforces exactly-one-of-{phrase,hex}.
    // `entropy` is the secret byte buffer; `language_for_card` is the 2nd
    // element returned to the caller. Both are bound here (lint anchor:
    // `let (entropy, language_for_card): (Zeroizing<Vec<u8>>`).
    // `--in` and `--phrase` are ONE channel -- the phrase channel -- reached
    // from two places. clap's required group already guarantees at most one is
    // present, so this is a routing decision and not a precedence one.
    // `verb` may carry the `--in` note's `--out=...` tail; the subcommand is its first word.
    let name = verb.split(' ').next().unwrap_or(verb);
    let phrase_source: Option<crate::parse::Source> = match (in_path, phrase) {
        (Some(p), _) => Some(Source::new(None, Some(p)).verb(name)),
        (None, Some(a)) => Some(Source::new(Some(a), None).on("--phrase").verb(name)),
        (None, None) => None,
    };

    let (entropy, language_for_card): (Zeroizing<Vec<u8>>, Option<&'static str>) =
        if let Some(src) = phrase_source {
            let phrase = read_phrase_input(src)?;
            let lang: Language = language.into();
            // SAFETY: third-party-blocked — `bip39::Mnemonic` has no Drop+
            // Zeroize; tracked at FOLLOWUP `rust-bip39-mnemonic-zeroize-upstream`
            // (companion of the mnemonic-toolkit cycle entry).
            let mnemonic = Mnemonic::parse_in(lang, phrase.as_str()).map_err(|e| {
                let capital = capital_word(&e, lang, phrase.as_str());
                capital.map_or_else(
                    || phrase_parse_error(e, in_path, verb),
                    CliError::Bip39Capital,
                )
            })?;
            (
                // F-579: NOT `mnemonic.to_entropy()`. That calls
                // `to_entropy_array`, which RE-DETECTS the language with
                // `Mnemonic::language_of_iter(self.words()).unwrap()` and
                // discards the `lang` we just parsed with, on the crate's own
                // comment that "this method can only be called on values that
                // were already previously validated". Validation was against a
                // KNOWN language; re-detection is a different question and can
                // be ambiguous.
                //
                // The English/French BIP-39 intersection is 100 words, and a
                // mnemonic drawn entirely from it panics -- exit 101, in
                // `ms encode` AND `ms split`, on every input channel, including
                // `--language english`. The reference wallet's own tier-3 seed
                // is one such phrase, so this crashed on a fixture in-tree.
                Zeroizing::new(entropy_in_language(&mnemonic, lang)),
                Some(language.as_str()),
            )
        } else if let Some(hex_arg) = hex {
            let hex_str = read_input(Source::new(Some(hex_arg), None).on("--hex").verb(name))?;
            let bytes = Zeroizing::new(parse_hex_entropy(&hex_str)?);
            (bytes, None)
        } else {
            // clap's required-group should have caught this; defensive.
            return Err(CliError::Usage(
                "exactly one of --phrase or --hex is required".into(),
            ));
        };

    // Route to Payload::Mnem when input is a phrase in a non-English language;
    // English phrases and --hex always stay Payload::Entr (byte-identical to v0.1).
    // ms_codec::Payload::Entr(Vec<u8>) / Payload::Mnem are the public-API
    // caller-wrap-contract shapes; clone the wrapped buffer's contents into the
    // public Vec at the call boundary. The original `entropy` Zeroizing<Vec<u8>>
    // scrubs on drop at function exit.
    let payload = if language != CliLanguage::English && phrase_source.is_some() {
        Payload::Mnem {
            language: language.code(),
            entropy: (*entropy).clone(),
        }
    } else {
        Payload::Entr((*entropy).clone())
    };
    Ok((payload, language_for_card))
}

/// The entropy behind `mnemonic`, read back in a KNOWN language (F-579).
///
/// `bip39::Mnemonic::to_entropy` re-detects the language and unwraps, which
/// panics for any mnemonic whose every word lies in two wordlists at once. This
/// mirrors the crate's bit-packing exactly, with one difference: the language is
/// the one the phrase was parsed in, passed in rather than guessed.
///
/// `find_word` cannot fail here -- the words came from a `Mnemonic` that
/// `parse_in` accepted in this very language -- but it is handled rather than
/// unwrapped, because "cannot fail" is what the upstream comment said too.
fn entropy_in_language(mnemonic: &Mnemonic, lang: Language) -> Vec<u8> {
    let mut entropy = [0u8; 33];
    let (mut cursor, mut offset, mut remainder) = (0usize, 0u32, 0u32);
    let mut words = 0usize;
    for word in mnemonic.words() {
        words += 1;
        let Some(idx) = lang.find_word(word) else {
            // Unreachable via `parse_in`; returning empty makes it a clean
            // failure downstream rather than a panic in a secret-handling path.
            return Vec::new();
        };
        remainder |= ((idx as u32) << (32 - 11)) >> offset;
        offset += 11;
        while offset >= 8 {
            entropy[cursor] = (remainder >> 24) as u8;
            cursor += 1;
            remainder <<= 8;
            offset -= 8;
        }
    }
    if offset != 0 {
        entropy[cursor] = (remainder >> 24) as u8;
    }
    entropy[..(words / 3) * 4].to_vec()
}

/// Run `ms encode` with the parsed args. Writes to stdout/stderr per SPEC §2.1.
pub fn run(mut args: EncodeArgs) -> Result<u8> {
    use zeroize::Zeroizing;
    // §6j J6: `--out -` is stdout; refused with `--json`. First, before any other check.
    crate::out::out_dash_means_no_out(&mut args.out, args.json, false)?;
    crate::out::check_replace_flag(args.replace, args.out.as_deref(), false)?;
    // SPEC v0.9.0 §1 item 2 — consume + immediately wrap the clap-owned
    // secret fields (phrase / hex) at `run()` entry. clap-derive does not
    // natively emit `Zeroizing<String>`, so we `mem::take` the Option
    // contents, wrapping the captured String. The clap-owned `Option<String>`
    // slots are left as `None` (its allocation freed; the actual bytes are
    // now in the Zeroizing wrapper and will be scrubbed on drop).
    let phrase_arg: Option<Zeroizing<String>> =
        std::mem::take(&mut args.phrase).map(Zeroizing::new);
    let hex_arg: Option<Zeroizing<String>> = std::mem::take(&mut args.hex).map(Zeroizing::new);

    // bh-ms-I1: `--out` and `--json` both print on stdout / write a file; if stdout
    // is that file, refuse before anything is read (text mode prints nothing there).
    if args.json {
        if let Some(path) = args.out.as_deref() {
            crate::out::refuse_stdout_alias(path)?;
        }
    }
    // §6j J8: `--out` is not the `--in` file.
    let reads_stdin = crate::parse::seed_reads_stdin(
        phrase_arg.as_ref().map(|p| p.as_str()),
        hex_arg.as_ref().map(|h| h.as_str()),
        args.in_path.as_deref(),
    );
    crate::out::refuse_same_file(args.out.as_deref(), args.in_path.as_deref(), reads_stdin)?;
    // BRIAN-1: an existing FILE is refused before anything is read, unless `--replace`.
    if let Some(path) = args.out.as_deref() {
        crate::out::refuse_existing_unless_replace(path, "encode", args.replace)?;
    }

    // Shared entropy-resolution + AUTO-route (also used by `ms split`).
    let (payload, language_for_card) = resolve_secret_payload(
        phrase_arg.as_ref().map(|p| p.as_str()),
        hex_arg.as_ref().map(|h| h.as_str()),
        args.in_path.as_deref(),
        args.language,
        &note_verb("encode", args.out.as_deref()),
        args.json,
        args.group_size,
    )?;

    let ms1 = ms_codec::encode(Tag::ENTR, &payload)?;

    // Re-derive the output `entropy` view from the resolved Payload (the
    // entropy bytes, sans prefix/language). word_count + entropy_hex use it.
    let entropy: Zeroizing<Vec<u8>> = Zeroizing::new(payload.as_bytes().to_vec());
    let word_count = entropy.len() * 3 / 4; // 16->12, 20->15, 24->18, 28->21, 32->24

    // `--out` receives the CANONICAL artifact -- ungrouped, newline-terminated
    // -- because it exists so the next tool can read the file. When it is given,
    // the text form no longer repeats the artifact on stdout: the operator asked
    // for it in a 0600 file, and printing it as well would put the same secret on
    // a stream that is usually redirected into a 0644 one. The stderr engraving
    // card is unaffected, and `--json` (a REPORT, not the artifact) still goes to
    // stdout.
    let artifact = format!(
        "{}\n",
        render_grouped(&ms1, args.group_size as usize, args.separator)
    );
    if let Some(path) = args.out.as_deref() {
        crate::out::write_artifact_for(path, &artifact, "encode", args.replace)?;
        if !args.json
            && !args.no_engraving_card
            && !args.replace
            && crate::out::classify(path) == crate::out::Exists::Present
            && !crate::out::names_stderr_stream(path)
        {
            let _ = writeln!(std::io::stderr(), "wrote the ms1 card to the --out file");
        }
    }

    if args.json {
        emit_json(
            &ms1,
            language_for_card,
            word_count,
            &entropy[..],
            args.out.is_some(),
        )?;
    } else {
        emit_text(
            &artifact,
            language_for_card,
            word_count,
            args.no_engraving_card,
            args.out.is_some(),
        )?;
    }
    // F-589: the advisory says "stdout carries private key material", and with
    // `--out FILE` in text mode STDOUT IS EMPTY -- measured: 0 bytes. A warning
    // that cries wolf on the safe path erodes the identical warning on the
    // unsafe one, which is the whole reason the line exists.
    //
    // THE CONDITION IS NOT `out.is_none()`. Measured all three modes:
    //
    //   --out FILE, text    stdout 0 bytes            -> no material
    //   no --out,   text    stdout 76 bytes (the ms1) -> material
    //   --out FILE, --json  stdout 225 bytes, and the object carries
    //                       `entropy_hex` AND `ms1`   -> material
    //
    // Keying on `--out` alone would have suppressed a TRUE warning on the
    // `--json` path, which is the defect this fix would otherwise have
    // introduced while closing a smaller one.
    //
    // The TEXT is untouched: it is byte-identical to mnemonic-toolkit's and a
    // parity test holds it that way. Only the decision to emit moved.
    // DP2/DP3 (spec 1.1): stdout carries a secret when there is no `--out`, or when `--out` names
    // stdout as a stream; `--out FILE --json` prints public fields only.
    if crate::out::stdout_carries_the_artifact(args.out.as_deref()) {
        emit_output_class_advisory(
            OutputClass::PrivateKeyMaterial,
            true,
            &mut std::io::stderr().lock(),
        );
    }
    Ok(0)
}

/// The BIP-39 parse failure — **and, when the material arrived through
/// `--in`, an executable redirect printed beside it.**
///
/// **The error KIND and exit code are unchanged, deliberately.** An earlier
/// draft returned `BadInput` here so the redirect could be part of the message,
/// which made the same file report `Bip39` through `--phrase -` and `BadInput`
/// through `--in` — one input, two error kinds, and `--json`'s envelope
/// disagreeing with itself depending on which private channel was used. The
/// note goes to stderr instead, which is where `ms`'s other advisories go, so
/// `error.kind` stays a property of the INPUT.
///
/// §6h: remedy text names channels that exist and commands that RUN. An
/// operator who points `--in` at a file of hex otherwise gets a wordlist error
/// and no way forward except `--allow-argv-secret`, which is the exposure this
/// phase exists to close.
fn phrase_parse_error(e: bip39::Error, in_path: Option<&std::path::Path>, verb: &str) -> CliError {
    // §6j J1: `--in -` reads stdin; the note's `--hex - < FILE` has no file to name.
    if let Some(p) = in_path.filter(|p| *p != std::path::Path::new("-")) {
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(
            stderr,
            "note: --in reads a PHRASE and never sniffs the file's contents. If \
             {path} holds hex entropy, use the hex channel:\n      \
             \x20   ms {verb} --hex - < {quoted}",
            // MSE-W2: the sentence names the file by its flag; the command
            // keeps the path `ms` just read, so it runs as printed.
            path = crate::argv_guard::flag_path("--in", p),
            // A warned (ms1-shaped) `--in` value is never printed, not even
            // inside a command: the holder fills the placeholder in.
            quoted = if crate::argv_guard::warned_name("--in", p).is_some() {
                "FILE".to_string()
            } else {
                sh_quote(&p.display().to_string())
            }
        );
    }
    CliError::Bip39(e)
}

/// Deep read 2026-12-25: the number (from 1) of the word `parse_in` did not know, when it has a
/// capital and is known in lower case. The phrase is refused either way.
pub(super) fn capital_word(e: &bip39::Error, lang: Language, phrase: &str) -> Option<usize> {
    let bip39::Error::UnknownWord(i) = *e else {
        return None;
    };
    let word = phrase.split_whitespace().nth(i)?;
    if !word.chars().any(char::is_uppercase) {
        return None;
    }
    let lower = zeroize::Zeroizing::new(phrase.to_lowercase());
    match Mnemonic::parse_in(lang, lower.as_str()) {
        Err(bip39::Error::UnknownWord(j)) if j == i => None,
        _ => Some(i + 1),
    }
}

/// One POSIX single-quoted shell word: `'` + `s` + `'`, each `'` in `s` written `'\''`.
pub(crate) fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The verb part of the `--in` note's command: `verb`, then ` --out='<FILE>'`
/// (quoted per [`sh_quote`]) when the holder gave `--out`.
pub(crate) fn note_verb(verb: &str, out: Option<&std::path::Path>) -> String {
    match out {
        Some(p) if crate::argv_guard::warned_name("--out", p).is_some() => {
            format!("{verb} --out=OUT")
        }
        Some(p) => format!("{verb} --out={}", sh_quote(&p.display().to_string())),
        None => verb.to_string(),
    }
}

pub(crate) fn parse_hex_entropy(hex_str: &str) -> Result<Vec<u8>> {
    if hex_str.is_empty() {
        return Err(CliError::BadInput(
            "expected hex of length 32/40/48/56/64 chars (got empty input)".into(),
        ));
    }
    if hex_str.len() % 2 != 0 {
        return Err(CliError::BadInput(format!(
            "expected even-length hex (one byte = 2 chars); got {} chars",
            hex_str.len()
        )));
    }
    Vec::<u8>::from_hex(hex_str).map_err(|e| match e {
        hex::FromHexError::InvalidHexCharacter { c, index } => {
            CliError::BadInput(format!("invalid character '{}' at position {}", c, index))
        }
        hex::FromHexError::OddLength => {
            CliError::BadInput("expected even-length hex (one byte = 2 chars)".into())
        }
        hex::FromHexError::InvalidStringLength => {
            CliError::BadInput("hex string length invalid".into())
        }
    })
}

/// `public_only` (spec 1.1 DP2): under `--out FILE` the secret is in the file, so the object keeps
/// `schema_version`, `language` and `word_count` and drops `ms1` and `entropy_hex`.
fn emit_json(
    ms1: &str,
    language: Option<&str>,
    word_count: usize,
    entropy: &[u8],
    public_only: bool,
) -> Result<()> {
    let json = EncodeJson {
        schema_version: "1",
        ms1: (!public_only).then_some(ms1),
        language,
        word_count,
        entropy_hex: (!public_only).then(|| hex::encode(entropy)),
    };
    // cycle-15 Lane M (slug #8, defense-in-depth): scrub the serialized
    // entropy-bearing JSON buffer on drop.
    let s: zeroize::Zeroizing<String> = zeroize::Zeroizing::new(
        to_string(&json).map_err(|e| CliError::Internal(format!("json serialization: {}", e)))?,
    );
    println!("{}", *s);
    Ok(())
}

fn emit_text(
    artifact: &str,
    language: Option<&str>,
    word_count: usize,
    no_engraving_card: bool,
    artifact_went_to_a_file: bool,
) -> Result<()> {
    // The ms1 is printed ONCE, on stdout (Brian 2026-11-22, reversing D4):
    // grouped only when `--group-size` asks, so the default is the canonical
    // artifact `ms encode | me sysw pack` reads. There is no stderr copy.
    if !artifact_went_to_a_file {
        print!("{artifact}");
    }

    if !no_engraving_card {
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr, "word count: {}", word_count).ok();
        if let Some(lang) = language {
            writeln!(stderr, "language: {} (BIP-39 checksum valid)", lang).ok();
        }
        writeln!(
            stderr,
            "passphrase: not stored in ms1 (record separately if used)"
        )
        .ok();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_entropy_accepts_canonical_zeros_16b() {
        let bytes = parse_hex_entropy("00000000000000000000000000000000").unwrap();
        assert_eq!(bytes.len(), 16);
        assert!(bytes.iter().all(|&b| b == 0));
    }

    #[test]
    fn parse_hex_entropy_rejects_odd_length() {
        let err = parse_hex_entropy("0").unwrap_err();
        assert!(matches!(err, CliError::BadInput(_)));
    }

    #[test]
    fn parse_hex_entropy_rejects_empty() {
        let err = parse_hex_entropy("").unwrap_err();
        assert!(matches!(err, CliError::BadInput(m) if m.contains("empty")));
    }

    #[test]
    fn parse_hex_entropy_rejects_non_hex_char() {
        let err = parse_hex_entropy("ZZ").unwrap_err();
        match err {
            CliError::BadInput(m) => {
                assert!(m.contains("'Z'"), "got: {}", m);
                assert!(m.contains("position 0"));
            }
            _ => panic!("expected BadInput"),
        }
    }
}
