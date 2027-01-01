//! `ms hashlock` (SPEC_ms_hashlock §4): derive or take a 32-byte preimage,
//! print the `hash:` record, back the preimage up as a plate string.
//!
//! THE POLARITY IS INVERTED HERE and the verb says so on stderr's first line:
//! stdout carries the PUBLIC digest record (`me sysw pack` reads it), stderr
//! carries the SECRET preimage on the card, `--out` carries it to a 0600
//! file, `--json` carries it in one object on stdout in place of the record.
//! The preimage is printed once: under `--out` or `--json` the card prints no
//! form of it and its first line says where it is instead.
//!
//! EXACTLY ONE SOURCE. Zero and two-or-more both exit 64 -- zero must not
//! default to stdin, or a bare `ms hashlock` at a terminal blocks with no
//! prompt and the phrase an operator then types lands in an ms1 parse error.
//!
//! `--random` REQUIRES `--out FILE` (`--json` and `--out -` are stdout, which `| jq` filters
//! away -- the constructed loss of R0 r0 adversarial C-1) and its `--out`
//! never overwrites (a random preimage is a function of nothing, so a
//! clobbered file cannot be re-made: adversarial C-2). `--random-phrase`
//! follows both rules, in text mode too (the card, on stderr, holds the
//! phrase and is as easily thrown away).

use std::io::Write;
use std::path::PathBuf;

use clap::{Args, ValueEnum};
use ms_codec::hashlock::{
    preimage_hardened, preimage_random, preimage_sha256, HashKind, HASHLOCK_DKLEN,
    HASHLOCK_ITERATIONS, HASHLOCK_SALT,
};
use ms_codec::{Payload, Tag};
use zeroize::Zeroizing;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::error::{CliError, Result};
use crate::hashlock_phrase::{read_phrase_stdin, validate_phrase};
use crate::parse::{read_input, Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Method {
    /// PBKDF2-HMAC-SHA256, salt "ms-hashlock-v1", 100000 iterations (default).
    Hardened,
    /// One SHA-256 of the phrase bytes -- the brainwallet construction.
    Sha256,
}

/// `ms hashlock` arguments.
#[derive(Args, Debug)]
pub struct HashlockArgs {
    /// The hashlock phrase, on argv. A SECRET channel: refused unless --allow-argv-secret. `-` reads it from stdin (same as `--hashlock-phrase-stdin`).
    #[arg(long, value_name = "TEXT")]
    pub hashlock_phrase: Option<String>,
    /// Read the hashlock phrase from stdin, byte-verbatim (one trailing newline stripped).
    #[arg(long)]
    pub hashlock_phrase_stdin: bool,
    /// Which hash the SCRIPT commits to: sha256, hash256, ripemd160, hash160.
    /// Omit it and every kind's digest is listed on stderr (under --json, in
    /// the object as `digests_by_kind`, with `kind_specified: false`), to be
    /// compared with the one your wallet uses. Lower case only.
    #[arg(long, value_name = "KIND", value_parser = parse_kind)]
    pub kind: Option<HashKind>,
    /// An existing preimage: exactly 32 bytes (64 hex characters). `-` reads stdin.
    #[arg(long, value_name = "HEX")]
    pub hex: Option<String>,
    /// A preimage-kind ms1 string, to re-derive the digest from a plate. `-` reads stdin.
    #[arg(value_name = "MS1")]
    pub ms1: Option<String>,
    /// Read the ms1 string from FILE (the six reading verbs' meaning of --in). `-` reads stdin; a file named `-` is `./-`.
    #[arg(long = "in", value_name = "FILE")]
    pub in_path: Option<PathBuf>,
    /// 32 bytes from the OS random source. Requires --out FILE.
    #[arg(long)]
    pub random: bool,
    /// Generate a new phrase: 11 BIP-39 English words (121 bits) from the OS random source,
    /// shown once, on the card. Requires --out FILE: FILE holds the preimage and must not exist.
    #[arg(long)]
    pub random_phrase: bool,
    /// Phrase -> preimage method (phrase sources only).
    #[arg(long, value_enum)]
    pub method: Option<Method>,
    #[arg(
        long,
        value_name = "FILE",
        help = "Write the preimage ms1 string to a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. With --random or --random-phrase an existing FILE is always refused, and --replace is a usage error (exit 64). The public digest stays on stdout, so a file that stdout is redirected to may not be FILE; nor may the --in file (refused, exit 8, even with --replace). `-` means no file: the preimage goes on the card (refused with --json, --random or --random-phrase, exit 64). On Unix, where stream output is allowed, name only a FIFO you own with no group or other access (mkfifo -m 600), or your own terminal."
    )]
    pub out: Option<PathBuf>,
    #[arg(
        long,
        help = "Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has."
    )]
    pub replace: bool,
    #[arg(
        long,
        help = "One JSON object on stdout in place of the record line. It carries the secret, except under --out FILE: then only public fields."
    )]
    pub json: bool,
    /// Suppress the stderr card.
    #[arg(long)]
    pub no_engraving_card: bool,
    #[arg(
        long,
        help = "Also print a `phrase:` record for `me sysw pack --pack-preimage`, so a PHRASE-form plate can be cut from this phrase without hand-encoding the hex. Requires a phrase source: `--hex` and `--random` have no phrase to record, and asking for one there is a usage error rather than a silent omission. THE RECORD CARRIES THE PHRASE, so it goes on the card and never in the stdout record. Under --json without --out FILE it is in the object (`phrase_record`) instead of on the card; with --out FILE it stays on the card, because the JSON then carries only public fields. Without the card it has nowhere else to go, so --emit-record --no-engraving-card is refused (exit 64) unless --json is given without --out FILE."
    )]
    pub emit_record: bool,
    /// In text mode without --out FILE (`--out -` counts as none), group the ms1 on the card every N characters (0 = no grouping).
    // `u16` and the same default as `ms split`, so every verb that groups takes the same values.
    #[arg(long, default_value_t = 5)]
    pub group_size: u16,
    /// Separator between groups: `space` (or the literal " ").
    /// `hyphen` and `comma` are no longer emitted; a card already
    /// grouped with them still decodes.
    // The shared parser, as in `ms encode` and `ms split`: a separator inside the codex32
    // alphabet would give a plate string that `ms` itself refuses.
    #[arg(long, default_value = "space", value_parser = crate::format::SeparatorParser)]
    pub separator: char,
    /// Admit a secret on argv (see `ms encode --help`).
    #[arg(long)]
    pub allow_argv_secret: bool,
    /// Confirm a phrase that LOOKS LIKE a digest in hex.
    ///
    /// A phrase of exactly 40 or 64 hex characters is very likely a digest
    /// someone means to commit to, not a phrase they mean to hash -- and
    /// hashing it commits the wallet to the ASCII of the digest instead, a
    /// preimage they do not hold. Without this flag that case WARNS AND STOPS;
    /// with it, it proceeds.
    ///
    /// If you really chose an all-hex phrase, this flag uses it.
    #[arg(long)]
    pub phrase_looks_like_digest_ok: bool,
}

enum SourceKind {
    Phrase { argv: bool },
    Hex,
    Ms1,
    Random,
    RandomPhrase,
}

impl SourceKind {
    fn name(&self) -> &'static str {
        match self {
            SourceKind::Phrase { argv: true } => "--hashlock-phrase",
            SourceKind::Phrase { argv: false } => "--hashlock-phrase-stdin",
            SourceKind::Hex => "--hex",
            SourceKind::Ms1 => "an ms1 string (argument, `-`, or --in FILE)",
            SourceKind::Random => "--random",
            SourceKind::RandomPhrase => "--random-phrase",
        }
    }
}

const SOURCES: &str = "exactly one source: --hashlock-phrase TEXT, --hashlock-phrase-stdin, --hex HEX, an ms1 string (argument, `-`, or --in FILE), --random, or --random-phrase";

/// For a phrase that was typed in: nothing tells `ms` that a generator made it, so the sentence
/// speaks of phrases people make up. A warning only; the derivation is the same.
const PHRASE_WARNING: &str = "a phrase people make up can be guessed by anyone who prepares for it. To have one generated, run `ms hashlock --random-phrase --out FILE`.";

/// The bytes stay as typed (SPEC_ms_hashlock 4.3); a space that paper does not show is named.
const SPACE_WARNING: &str = "this phrase begins or ends with a space, or holds two spaces in a row. Each space is part of the phrase: leave one out and the digest is another one, and on paper nobody sees it. If a space is a slip, run this again without it.";

/// A space at an end, or two in a row. The phrase rule leaves no other blank character.
fn has_unseen_space(phrase: &[u8]) -> bool {
    phrase.first() == Some(&b' ')
        || phrase.last() == Some(&b' ')
        || phrase.windows(2).any(|w| w == b"  ")
}

/// 11 is the most BIP-39 English words that always fit the phrase rule's 100 characters
/// (11 x 8 + 10 = 98): 121 bits.
const GENERATED_WORDS: usize = 11;

/// A new phrase from the OS random source: the first 121 bits of 128, as BIP-39 English words
/// separated by single spaces (the BIP-39 checksum is in the 12th word, which is not used).
fn new_phrase() -> Result<Zeroizing<String>> {
    let random = preimage_random()?;
    let mnemonic = bip39::Mnemonic::from_entropy(&random[..16]).map_err(CliError::Bip39)?;
    let mut phrase = Zeroizing::new(String::with_capacity(GENERATED_WORDS * 9));
    for (i, word) in mnemonic.words().take(GENERATED_WORDS).enumerate() {
        if i > 0 {
            phrase.push(' ');
        }
        phrase.push_str(word);
    }
    Ok(phrase)
}

/// Parse the `--kind` token. Fully-qualified `core::result::Result` because this
/// crate defines a ONE-parameter `Result` alias; a bare `Result<_, _>` is E0107.
fn parse_kind(s: &str) -> core::result::Result<HashKind, crate::clap_text::Reason> {
    match s {
        "sha256" => Ok(HashKind::Sha256),
        "hash256" => Ok(HashKind::Hash256),
        "ripemd160" => Ok(HashKind::Ripemd160),
        "hash160" => Ok(HashKind::Hash160),
        // MSE-W3: the reason does not quote the value, so clap's error keeps it.
        _ => Err(crate::clap_text::Reason(
            "unknown hash kind: expected sha256, hash256, ripemd160 or hash160 \
             (lowercase; case is rejected, never folded)"
                .to_string(),
        )),
    }
}

fn pick_source(args: &HashlockArgs) -> Result<SourceKind> {
    let mut chosen: Vec<SourceKind> = Vec::new();
    if args.hashlock_phrase.is_some() || crate::argv_guard::admitted("--hashlock-phrase").is_some()
    {
        chosen.push(SourceKind::Phrase { argv: true });
    }
    if args.hashlock_phrase_stdin {
        chosen.push(SourceKind::Phrase { argv: false });
    }
    if args.hex.is_some() || crate::argv_guard::admitted("--hex").is_some() {
        chosen.push(SourceKind::Hex);
    }
    if args.ms1.is_some()
        || args.in_path.is_some()
        || crate::argv_guard::admitted(crate::argv_guard::CH_POSITIONAL).is_some()
    {
        chosen.push(SourceKind::Ms1);
    }
    if args.random {
        chosen.push(SourceKind::Random);
    }
    if args.random_phrase {
        chosen.push(SourceKind::RandomPhrase);
    }
    match chosen.len() {
        1 => Ok(chosen.pop().unwrap()),
        0 => Err(CliError::Usage(format!("no source given; {SOURCES}"))),
        _ => Err(CliError::Usage(format!(
            "{} and {} were both given; {SOURCES}",
            chosen[0].name(),
            chosen[1].name()
        ))),
    }
}

/// The resolved preimage plus what the card must say about where it came from.
struct Derived {
    x: Zeroizing<[u8; 32]>,
    method: Option<Method>,
    phrase_chars: Option<usize>,
    unseen_space: bool,
    source: &'static str,
    /// The phrase itself, retained ONLY for `--emit-record` (F-495) and
    /// `Zeroizing` like every other phrase-bearing value here. Without the flag
    /// this stays `None`, so the default path drops the phrase exactly where it
    /// always did — at the end of `derive` — rather than carrying it through
    /// `run` for a caller that will not use it.
    phrase: Option<Zeroizing<Vec<u8>>>,
    /// The phrase `--random-phrase` made: it has to be shown.
    new_phrase: Option<Zeroizing<String>>,
}

fn derive(args: &HashlockArgs, source: SourceKind) -> Result<Derived> {
    match source {
        SourceKind::Phrase { argv } => {
            // `--hashlock-phrase -` (ms-3) is the stdin channel, the same reader
            // as `--hashlock-phrase-stdin`. An admitted argv value wins over the
            // `-` placeholder the guard writes in its place.
            let dash_stdin = argv
                && crate::argv_guard::admitted("--hashlock-phrase").is_none()
                && args.hashlock_phrase.as_deref() == Some("-");
            let from_stdin = !argv || dash_stdin;
            let bytes: Zeroizing<Vec<u8>> = if from_stdin {
                read_phrase_stdin()?
            } else {
                // The admitted side channel wins over the (already rewritten)
                // argv value; the guard replaced the argv token with `-`.
                match crate::argv_guard::admitted("--hashlock-phrase") {
                    Some([first, ..]) => Zeroizing::new(first.as_bytes().to_vec()),
                    _ => Zeroizing::new(
                        args.hashlock_phrase
                            .as_deref()
                            .unwrap_or("")
                            .as_bytes()
                            .to_vec(),
                    ),
                }
            };
            validate_phrase(&bytes)?;
            // Fold ASCII only for the warning. The hash still uses the exact input.
            let words = std::str::from_utf8(&bytes).expect("validated printable ASCII");
            if matches!(words.split_whitespace().count(), 12 | 15 | 18 | 21 | 24) {
                let lower = Zeroizing::new(words.to_ascii_lowercase());
                if bip39::Language::ALL
                    .iter()
                    .any(|&language| bip39::Mnemonic::parse_in_normalized(language, &lower).is_ok())
                {
                    let when = if lower.as_str() == words {
                        ""
                    } else {
                        " when read in lowercase"
                    };
                    eprintln!("warning: these words also form a valid BIP-39 seed phrase{when}. If they are the seed of a wallet, do not use them here: choose another phrase for the hash lock.");
                }
            }
            // F-539: WARN AND REQUIRE CONFIRMATION, never a blanket refusal.
            // The message names what is about to happen rather than the rule
            // it broke -- "this is a digest, not a phrase" is a claim about
            // the operator's intent, and the machine cannot know it.
            if let Some(chars) = ms_codec::hashlock::looks_like_digest(&bytes)
                .filter(|_| !args.phrase_looks_like_digest_ok)
            {
                // THE REMEDY CLAUSE USED TO SAY "pass it with --hex instead",
                // AND THAT WAS A WRONG INSTRUCTION (F-550). `--hex` takes a
                // PREIMAGE, so a digest handed to it gets hashed AGAIN: the
                // operator ends up committed to sha256(their digest), holding
                // an ms1 "secret" plate whose content is their public digest,
                // and finds out at spend time. `ms hashlock` has no
                // digest-taking surface at all, so the old remedy was
                // unreachable by construction.
                //
                // A digest is already finished. It does not belong to this
                // verb -- it goes straight to the composer and the payload, so
                // the sentence names those instead.
                //
                // NO ADVISORY CAN CATCH THIS ON `--hex` ITSELF: a 32-byte
                // preimage and a sha256 digest are both 64 hex characters and
                // are indistinguishable by shape. The message is the whole of
                // the fix, which is why it has to be right.
                // An override exists (--phrase-looks-like-digest-ok): REFUSED, 8.
                return Err(CliError::Refused(format!(
                    "that phrase is {chars} hex characters, the width of a digest. \
                     Hashing it commits the wallet to the ASCII of those characters, \
                     NOT to the digest they spell.\n\
                     \n\
                     If you already hold a DIGEST, it is finished -- do not pass it to \
                     this command at all (--hex takes a 32-byte PREIMAGE and would hash \
                     your digest a second time). Use it directly:\n\
                     \x20 md compose --spend-path '...,<kind>=<digest>'\n\
                     \x20 me sysw pack 'hash:[<kind>:]<digest>'\n\
                     \n\
                     If you really meant this as a phrase, re-run with \
                     --phrase-looks-like-digest-ok."
                )));
            }
            let method = args.method.unwrap_or(Method::Hardened);
            let x = match method {
                Method::Hardened => preimage_hardened(&bytes),
                Method::Sha256 => preimage_sha256(&bytes),
            };
            Ok(Derived {
                x,
                method: Some(method),
                phrase_chars: Some(bytes.len()),
                unseen_space: has_unseen_space(&bytes),
                source: if from_stdin {
                    "phrase (stdin)"
                } else {
                    "phrase (argv, admitted)"
                },
                phrase: args.emit_record.then(|| bytes.clone()),
                new_phrase: None,
            })
        }
        SourceKind::RandomPhrase => {
            let phrase = new_phrase()?;
            let method = args.method.unwrap_or(Method::Hardened);
            let x = match method {
                Method::Hardened => preimage_hardened(phrase.as_bytes()),
                Method::Sha256 => preimage_sha256(phrase.as_bytes()),
            };
            Ok(Derived {
                x,
                method: Some(method),
                phrase_chars: Some(phrase.len()),
                unseen_space: false,
                source: "random phrase (OS CSPRNG)",
                phrase: args
                    .emit_record
                    .then(|| Zeroizing::new(phrase.as_bytes().to_vec())),
                new_phrase: Some(phrase),
            })
        }
        SourceKind::Hex => {
            refuse_method(args)?;
            let raw = read_input(
                Source::new(args.hex.as_deref(), None)
                    .on("--hex")
                    .verb("hashlock"),
            )?;
            // Parsed HERE, not by `parse_hex_entropy`: that helper speaks for
            // `ms encode` ("expected hex of length 32/40/48/56/64 chars"), a
            // set that is wrong for this verb, and it fails before any length
            // check could name the 32 bytes (R0 r0 fidelity I-9). The predicate is the
            // `hex` crate's, the same one the phrase rule's 64-hex guard uses.
            let s = raw.trim();
            let refuse = |got: usize| {
                CliError::BadInput(format!(
                    "--hex is {got} characters; a hashlock preimage is exactly 32 bytes (64 hex characters)"
                ))
            };
            if s.len() != 64 {
                return Err(refuse(s.len()));
            }
            let bytes = hex::decode(s).map_err(|_| {
                CliError::BadInput(
                    "--hex is not hex; a hashlock preimage is exactly 32 bytes (64 hex characters)"
                        .to_string(),
                )
            })?;
            let mut x = Zeroizing::new([0u8; 32]);
            x.copy_from_slice(&bytes);
            Ok(Derived {
                x,
                method: None,
                phrase_chars: None,
                unseen_space: false,
                source: "preimage supplied (--hex)",
                phrase: None,
                new_phrase: None,
            })
        }
        SourceKind::Ms1 => {
            refuse_method(args)?;
            let s = read_input(
                Source::new(args.ms1.as_deref(), args.in_path.as_deref())
                    .on(crate::argv_guard::CH_POSITIONAL)
                    .verb("hashlock"),
            )?;
            let (_tag, payload) = crate::error::decode_card(&s).inspect_err(|_| {
                if args.ms1.as_deref().is_some_and(|a| a != "-") {
                    eprintln!("note: {BARE_ARGUMENT}");
                }
            })?;
            let bits = ms_codec::leftover_bits(&s)?;
            crate::advisory::warn_card_bits(&mut std::io::stderr().lock(), bits);
            match payload.into_preimage() {
                Some(x) => Ok(Derived { x, method: None, phrase_chars: None, unseen_space: false, source: "preimage supplied (ms1 plate)",
                    phrase: None, new_phrase: None }),
                _ => Err(CliError::BadInput(
                    "that is a seed backup, not a hashlock preimage; a preimage plate reads ms10hash... (32 bytes, 64 hex characters)".to_string(),
                )),
            }
        }
        SourceKind::Random => {
            refuse_method(args)?;
            if args.out.is_none() {
                return Err(CliError::Usage(
                    "--random needs --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)".to_string(),
                ));
            }
            let x = preimage_random()?;
            Ok(Derived {
                x,
                method: None,
                phrase_chars: None,
                unseen_space: false,
                source: "random (OS CSPRNG)",
                phrase: None,
                new_phrase: None,
            })
        }
    }
}

/// `--out` names a stream (a pipe, a terminal, a character device or a standard-stream alias).
fn is_stream(path: &std::path::Path) -> bool {
    crate::out::classify(path) == crate::out::Exists::Stream
}

fn refuse_method(args: &HashlockArgs) -> Result<()> {
    if args.method.is_some() {
        return Err(CliError::Usage(
            "--method applies to the phrase sources only; with --hex, --random or an ms1 string the preimage is already given".to_string(),
        ));
    }
    Ok(())
}

fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}

fn method_line(d: &Derived) -> String {
    match d.method {
        Some(Method::Hardened) => format!(
            "preimage = PBKDF2-HMAC-SHA256(password = phrase, salt = \"{}\", iterations = {HASHLOCK_ITERATIONS}, dkLen = {HASHLOCK_DKLEN})",
            String::from_utf8_lossy(HASHLOCK_SALT)
        ),
        Some(Method::Sha256) => "preimage = SHA-256(phrase)".to_string(),
        None => "preimage supplied".to_string(),
    }
}

/// For a bare argument that is no card: `clap_text` prints it too, for more than one.
pub(crate) const BARE_ARGUMENT: &str =
    "a bare argument of `ms hashlock` is an ms1 card. If it is a hashlock phrase, your shell's \
     history now holds it, and every user of this machine could read it while ms ran. If other \
     people have accounts here, treat it as seen. A phrase goes on stdin, with \
     --hashlock-phrase-stdin; a file goes after --in.";

pub fn run(mut args: HashlockArgs) -> Result<u8> {
    // §6j J6: `--out -` is stdout; refused with `--json` (under `--random` and `--random-phrase`
    // the source's own refusal names both). First, before any other check.
    crate::out::out_dash_means_no_out(&mut args.out, args.json, args.random || args.random_phrase)?;
    // BRIAN-1: `--replace` needs `--out FILE`, and `--random` never takes it; nor does
    // `--random-phrase`, whose preimage cannot be re-made without the phrase it has yet to show.
    if args.random_phrase && args.replace {
        return Err(CliError::Usage(
            "--random-phrase never permits --replace: a new phrase gives a new preimage, so ms never overwrites a file with it. Give --out a new name."
                .to_string(),
        ));
    }
    crate::out::check_replace_flag(args.replace, args.out.as_deref(), args.random)?;
    // R2: the source count and the `--emit-record` gates are usage (64), judged
    // from the command line alone, so they run before any refusal.
    let source = pick_source(&args)?;
    // Refused here rather than ignored: a flag that asks for a record and
    // silently produces none sends the operator looking for output that was
    // never going to come (F-495).
    // As `--random`, in text mode too: the card is on stderr, so without FILE a redirect such as
    // `2>/dev/null` would throw away the only copy of the phrase and of the preimage.
    if matches!(source, SourceKind::RandomPhrase) && args.out.is_none() {
        return Err(CliError::Usage(
            "--random-phrase needs --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)".into(),
        ));
    }
    // The phrase itself is shown on the card and nowhere else.
    if matches!(source, SourceKind::RandomPhrase) && args.no_engraving_card {
        return Err(CliError::Usage(
            "--random-phrase shows the new phrase only on the card. Drop --no-engraving-card."
                .into(),
        ));
    }
    if args.emit_record && !matches!(source, SourceKind::Phrase { .. } | SourceKind::RandomPhrase) {
        return Err(CliError::Usage(
            "--emit-record needs a phrase: the `phrase:` record carries the phrase and the \
             method that derives its preimage, and --hex, --random and an ms1 input have no \
             phrase to record. Cut a PREIMAGE plate from the ms1 string instead."
                .into(),
        ));
    }
    // bh-ms-I4 (architect T26): in text mode the record is printed only on the
    // card, so without the card it has no stream. Refused before the phrase is
    // read and before `--out` is written.
    // DP2: with `--out FILE` (text or `--json`) the record goes on the card, because FILE holds only
    // the preimage and stdout carries only public output; without the card it has nowhere to go.
    if args.emit_record && args.no_engraving_card && args.out.is_some() {
        return Err(CliError::Usage(
            "--emit-record has nowhere to print the `phrase:` record under --no-engraving-card: with --out FILE the record goes on the card, because FILE holds only the preimage and stdout carries only public output. Drop --no-engraving-card to get it on the card."
                .into(),
        ));
    }
    if args.emit_record && args.no_engraving_card && !args.json {
        return Err(CliError::Usage(
            "--emit-record has nowhere to print the `phrase:` record under --no-engraving-card: in text mode the record goes on the card, and stdout carries only the public digest. Remove --out - if present and add --json to get it in the JSON object (phrase_record), or drop --no-engraving-card to get it on the card."
                .into(),
        ));
    }
    // bh-ms-I1: hashlock always prints the record or the JSON on stdout, so stdout
    // must not be the `--out` file (`--random` included); before anything is read.
    if let Some(path) = args.out.as_deref() {
        crate::out::refuse_stdout_alias(path)?;
    }
    // §6j J8: `--out` is not the `--in` file.
    let reads_stdin = match source {
        SourceKind::Random | SourceKind::RandomPhrase => false,
        SourceKind::Phrase { argv: false } => true,
        SourceKind::Phrase { argv: true } => Source::new(args.hashlock_phrase.as_deref(), None)
            .on("--hashlock-phrase")
            .reads_stdin(),
        SourceKind::Hex => Source::new(args.hex.as_deref(), None)
            .on("--hex")
            .reads_stdin(),
        SourceKind::Ms1 => Source::new(args.ms1.as_deref(), args.in_path.as_deref())
            .on(crate::argv_guard::CH_POSITIONAL)
            .reads_stdin(),
    };
    crate::out::refuse_same_file(args.out.as_deref(), args.in_path.as_deref(), reads_stdin)?;
    // BRIAN-1: an existing FILE is refused before anything is read, unless `--replace`. `--random`
    // keeps its base check (the exclusive create at the write).
    if let (Some(path), false) = (args.out.as_deref(), args.random || args.random_phrase) {
        crate::out::refuse_existing_unless_replace(path, "hashlock", args.replace)?;
    }
    let is_random = matches!(source, SourceKind::Random);
    let never_overwrite = match source {
        SourceKind::Random => Some("a --random preimage"),
        SourceKind::RandomPhrase => Some("a --random-phrase preimage"),
        _ => None,
    };
    let d = derive(&args, source)?;
    let kind = args.kind.unwrap_or(HashKind::Sha256);
    let hb = kind.digest(&d.x);
    let h = hb.as_slice();
    // SPEC S6's producer rule: BARE for sha256, explicit for the other three.
    // A bare record MEANS sha256, so emitting one for another kind hands
    // `me sysw pack` a digest it will read as sha256 -- the scheme S6 names as
    // rejected, because it composes a wallet nobody can spend.
    let record = if kind == HashKind::Sha256 {
        format!("hash:{}", hex(h))
    } else {
        format!("hash:{}:{}", kind.token(), hex(h))
    };
    let ms1 = ms_codec::encode(Tag::HASH, &Payload::Preimage(d.x.clone()))?;

    if let Some(path) = args.out.as_deref() {
        if let Some(what) = never_overwrite {
            crate::out::write_artifact_create_new(path, &format!("{ms1}\n"), what, false)?;
        } else {
            crate::out::write_artifact_for(path, &format!("{ms1}\n"), "hashlock", args.replace)?;
        }
    }

    // F-495: the `phrase:` record `me sysw pack --pack-preimage` admits, so a
    // PHRASE-form plate can be cut without hand-encoding hex. The wire form
    // belongs to mnemonic-engrave (`sysw::composer_records::phrase_record`);
    // this composes the same two fields and `tests/hashlock_emit_record.rs`
    // pins the bytes against that repo's committed corpus rows, so the two
    // spellings cannot drift without this suite going red.
    let phrase_record: Option<Zeroizing<String>> = match (&d.phrase, d.method) {
        (Some(ph), Some(m)) => {
            let method = match m {
                Method::Hardened => "hardened",
                Method::Sha256 => "sha256",
            };
            let mut body = Zeroizing::new(String::with_capacity(
                "phrase:".len() + (method.len() + 1 + ph.len()) * 2,
            ));
            body.push_str("phrase:");
            for b in method.as_bytes().iter().chain(b",").chain(ph.iter()) {
                use std::fmt::Write as _;
                write!(&mut *body, "{b:02x}").ok();
            }
            Some(body)
        }
        _ => None,
    };

    // DP2: under `--out FILE --json` the secret is in FILE and the object carries public fields only.
    let public_only = args.json && args.out.is_some();
    // A phrase the operator brought, as against one this run made.
    let typed_phrase = d.method.is_some() && d.new_phrase.is_none();
    // Stdout is what a pipe takes (F-553), so the command named keeps the holder's `--kind`.
    let phrase_warning = match args.kind {
        Some(k) => PHRASE_WARNING.replace(
            "`ms hashlock --random-phrase",
            &format!("`ms hashlock --kind {} --random-phrase", k.token()),
        ),
        None => PHRASE_WARNING.to_string(),
    };
    let mut stdout = crate::sink::Out;
    if args.json {
        let mut o = serde_json::Map::new();
        o.insert("schema_version".into(), "1".into());
        o.insert("digest".into(), hex(h).into());
        o.insert("hash_record".into(), record.clone().into());
        o.insert(
            "hash_operand".into(),
            format!("{}={}", kind.token(), hex(h)).into(),
        );
        o.insert("kind".into(), kind.token().into());
        if args.kind.is_none() {
            // SPEC §13.4 for MACHINE consumers. Under `--json
            // --no-engraving-card` -- and ONLY that pair -- stderr is pinned to
            // exactly the advisory (§4.4, §11), so the stderr listing stands
            // down there and the notice travels in this object instead. Under
            // `--json` with the card it does BOTH, because the human is reading
            // the card. (This comment said "suppressed under --json" for one
            // round, which was the guard being one flag wider than its
            // contract -- R0 round 5, I-1.) A consumer reading `hash_operand`
            // alone would otherwise take the sha256 default for a stated
            // choice.
            o.insert("kind_specified".into(), false.into());
            let mut by = serde_json::Map::new();
            for k in [
                HashKind::Sha256,
                HashKind::Hash256,
                HashKind::Ripemd160,
                HashKind::Hash160,
            ] {
                by.insert(k.token().into(), hex(k.digest(&d.x).as_slice()).into());
            }
            o.insert("digests_by_kind".into(), by.into());
        }
        if !public_only {
            o.insert("preimage_hex".into(), hex(&d.x[..]).into());
            o.insert("preimage_ms1".into(), ms1.clone().into());
        }
        o.insert("source".into(), d.source.into());
        match d.method {
            Some(Method::Hardened) => {
                o.insert("method".into(), serde_json::json!({"kdf": "PBKDF2-HMAC-SHA256", "hash": "SHA-256", "salt": String::from_utf8_lossy(HASHLOCK_SALT), "iterations": HASHLOCK_ITERATIONS, "dklen": HASHLOCK_DKLEN}));
            }
            Some(Method::Sha256) => {
                o.insert("method".into(), serde_json::json!({"hash": "SHA-256"}));
            }
            None => {}
        }
        if let Some(n) = d.phrase_chars {
            o.insert("phrase_chars".into(), (n as u64).into());
        }
        // Only under --emit-record, and this object already announces that it
        // carries the secret; the record carries the phrase verbatim.
        if let (Some(r), false) = (phrase_record.as_deref(), public_only) {
            o.insert("phrase_record".into(), r.as_str().into());
        }
        if typed_phrase {
            let mut warnings = vec![phrase_warning.as_str()];
            if d.unseen_space {
                warnings.push(SPACE_WARNING);
            }
            o.insert("warnings".into(), serde_json::json!(warnings));
        }
        let mut object = serde_json::Value::Object(o);
        {
            let line = zeroize::Zeroizing::new(object.to_string());
            writeln!(stdout, "{}", *line).ok();
        }
        // The object holds its own copies of the secret strings.
        for key in ["preimage_hex", "preimage_ms1", "phrase_record"] {
            if let Some(serde_json::Value::String(secret)) = object.get_mut(key) {
                use zeroize::Zeroize as _;
                secret.zeroize();
            }
        }
    } else {
        writeln!(stdout, "{record}").ok();
    }

    let mut stderr = std::io::stderr().lock();
    if !args.no_engraving_card {
        let grouped = crate::format::render_grouped(&ms1, args.group_size as usize, args.separator);
        // Single-print ruling (Brian 2026-11-22; architect 2026-11-22): when
        // `--out` or `--json` carries the preimage, the card prints no form of
        // it (ms1, hex, or a phrase record the JSON holds), and this line says
        // where it is. Text mode without `--out` keeps all three: the card is
        // then the only copy.
        let out = args
            .out
            .as_deref()
            .map(|p| crate::argv_guard::bare_path("--out", p));
        // What of the phrase the card holds while the preimage is elsewhere.
        let also = if d.new_phrase.is_some() {
            Some("THE PHRASE")
        } else {
            phrase_record.as_ref().map(|_| "THE PHRASE RECORD")
        };
        // An `--out` that is one of the two streams: the card must not say that the preimage is
        // somewhere else, or that stdout carries only public output, when that is not so.
        let out_is_stdout = args
            .out
            .as_deref()
            .is_some_and(crate::out::names_stdout_stream);
        let out_is_stderr = args
            .out
            .as_deref()
            .is_some_and(crate::out::names_stderr_stream);
        let and_also = also
            .map(|a| format!(" THIS CARD CARRIES {a} -- also secret."))
            .unwrap_or_default();
        let line1 = match (out.as_deref(), args.json) {
            (Some(p), json) if out_is_stdout => format!(
                "THE PREIMAGE -- the secret -- is on standard output, not on this card: --out {p} \
                 is standard output, so stdout carries the preimage as well as the public {}.{and_also}",
                if json { "fields" } else { "record" }
            ),
            (Some(p), json) if out_is_stderr => format!(
                "THE PREIMAGE -- the secret -- is on standard error, beside this card: --out {p} \
                 is standard error. {}{and_also}",
                if json {
                    "The JSON on stdout carries only public fields."
                } else {
                    "stdout carries only the public digest."
                }
            ),
            (None, false) =>"THIS CARD CARRIES THE PREIMAGE -- the secret. \
                              stdout carries only the public digest."
                .to_string(),
            (Some(p), false) if also.is_some() => format!(
                "THE PREIMAGE -- the secret -- is in {p}. THIS CARD CARRIES {} \
                 -- also secret. stdout carries only the public digest.",
                also.unwrap_or_default()
            ),
            (Some(p), false) => format!(
                "THE PREIMAGE -- the secret -- is in {p}, not on this card. \
                 stdout carries only the public digest."
            ),
            (None, true) => {
                "THE PREIMAGE -- the secret -- is in the JSON on stdout, not on this card."
                    .to_string()
            }
            (Some(p), true) if also.is_some() => format!(
                "THE PREIMAGE -- the secret -- is in {p}. THIS CARD CARRIES {} \
                 -- also secret. The JSON on stdout carries only public fields.",
                also.unwrap_or_default()
            ),
            (Some(p), true) => format!(
                "THE PREIMAGE -- the secret -- is in {p}, not on this card. \
                 The JSON on stdout carries only public fields."
            ),
        };
        writeln!(stderr, "{line1}").ok();
        // Shown once, here.
        if let Some(p) = d.new_phrase.as_deref() {
            writeln!(stderr, "new phrase:      {}", p.as_str()).ok();
            writeln!(stderr, "                 121 bits from the system's random source, shown only here: write it down now.").ok();
            // The BIP-39 checksum word is not among them, so nothing catches a miscopy.
            let m = if d.method == Some(Method::Sha256) {
                " --method sha256"
            } else {
                ""
            };
            writeln!(stderr, "                 These words have no checksum: a wrong word gives a different digest and no error. To check your copy, run `ms hashlock --kind {}{m} --hashlock-phrase-stdin`, type the words, and compare the digest.", kind.token()).ok();
        }
        writeln!(stderr, "digest:          {}", hex(h)).ok();
        // SPEC §11: the ONLY line keeping the digest function and `md compose`'s
        // option name in agreement. It shipped once saying `sha256=` under every
        // kind, which tells the operator to build a wallet whose hashlock nobody
        // can satisfy.
        writeln!(
            stderr,
            // `<your other paths>`, not a bare `...` (F-554). Pasted whole,
            // the ellipsis reached md as an argument and produced
            // "unexpected argument 'ripemd160=09e7bb..' found" -- an error that
            // names the digest and not the placeholder, so nothing on screen
            // identifies which token was the operator's to replace.
            //
            // `--wrapper wsh ... --experimental --md-only` (F-670), measured
            // against md-cli 0.20.2: a key-less path is refused under `tr`
            // ("this build will not put a key-less path in taproot") and under
            // `sh`/`sh-wsh`; under `wsh` it needs `--experimental`, and then
            // `--md-only`, because every coordinator md knows refuses a path
            // with no key. Without all three the fragment cannot run.
            "for md compose:  --wrapper wsh --spend-path <your other paths> --spend-path keyless,{}={} --experimental --md-only",
            kind.token(),
            hex(h)
        )
        .ok();
        // `--spend-path` came with md-cli 0.23.0; the four hash kinds with 0.15.0.
        writeln!(stderr, "                 needs md 0.23.0 or newer.").ok();
        writeln!(
            stderr,
            "                 WARNING: `keyless` means that no signature is asked for: once that \
             path is open, whoever sees the preimage can take the coins, and a spend shows it to \
             everyone before it confirms. To ask for a key too, write <k>of<n>,{}=... in place of \
             keyless,{}=...",
            kind.token(),
            kind.token()
        )
        .ok();
        // Single-print ruling (Brian 2026-11-22): the preimage ms1 is printed
        // once. When the file or the JSON carries it, the card names where it
        // went instead of repeating it.
        let ms1_line = match (args.out.as_deref(), args.json) {
            (Some(p), _) => format!("written to {}", crate::argv_guard::bare_path("--out", p)),
            (None, true) => "in the JSON (preimage_ms1)".to_string(),
            (None, false) => grouped,
        };
        writeln!(stderr, "preimage (ms1):  {ms1_line}").ok();
        let hex_line = match (args.out.is_some(), args.json) {
            (false, true) => "in the JSON (preimage_hex)".to_string(),
            // A stream cannot be read back, so no command is named for it.
            (true, _) if args.out.as_deref().is_some_and(is_stream) => "not printed".to_string(),
            (true, _) => "not printed; `ms decode --in` on that file prints it".to_string(),
            (false, false) => hex(&d.x[..]),
        };
        writeln!(stderr, "preimage (hex):  {hex_line}").ok();
        writeln!(stderr, "method:          {}", method_line(&d)).ok();
        if let Some(r) = phrase_record.as_deref() {
            if args.json && !public_only {
                writeln!(stderr, "record (phrase): in the JSON (phrase_record)").ok();
            } else {
                writeln!(stderr, "record (phrase): {r}").ok();
            }
        }
        if let Some(n) = d.phrase_chars {
            writeln!(stderr, "phrase:          {n} characters -- write the method line AND the hash line ({}) next to your phrase unless the phrase is cut on a HASHLOCK PHRASE plate, which carries both; if the method line is lost, try each method that shipped with the version named on this card (ms-cli {}), and if the hash line is lost, re-run with no --kind and match the digest against your descriptor", kind.token(), env!("CARGO_PKG_VERSION")).ok();
        }
        // The OPCODE VARIES WITH THE KIND and the 32 does not (spec §3 F1:
        // `OP_SIZE <32> OP_EQUALVERIFY <hashop> <h> OP_EQUAL`). This line said
        // OP_SHA256 under every kind for one release -- a false statement about
        // the object in the operator's hand, in the line they would self-check
        // against.
        writeln!(stderr, "The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before {}.", kind.opcode()).ok();
        writeln!(stderr, "source:          {}", d.source).ok();
    }
    // The card carries the preimage in text mode without `--out FILE`; with it, a new phrase or the
    // phrase record.
    let card_carries_a_secret = !args.no_engraving_card
        && if args.out.is_some() {
            d.new_phrase.is_some() || phrase_record.is_some()
        } else {
            !args.json
        };
    if card_carries_a_secret {
        crate::advisory::warn_stderr_file_mode(
            &mut stderr,
            args.out.is_none() && phrase_record.is_none(),
        );
    }
    // ─── NOTICES THAT SURVIVE --no-engraving-card ──────────────────────────
    //
    // SIX LINES MOVED DOWN HERE BY F-536, and the boundary's own rule is what
    // moved them: "suppressing the card is not consent to lose it." Every one
    // of the six describes a hazard in what was just emitted, not a value to
    // transcribe, and `--no-engraving-card` was dropping all of them. Four are
    // about FUNDS (a published digest, the brainwallet construction, a
    // guessable phrase, a preimage that is also some other secret) and one is
    // DATA LOSS -- and that last is the sharpest, because SPEC_ms_hashlock.md
    // teaches `ms hashlock --random --json --no-engraving-card | jq -r`, an
    // invocation that silently dropped the sentence telling the operator they
    // hold the only copy of an unrecoverable secret.
    //
    // Each keeps its OWN condition and gains the second clause. Under
    // `--json --no-engraving-card` they are silent by design: that pair is the
    // machine-output purity contract, and the same facts travel in the JSON
    // object (`phrase_record`, `method`, `source`, `kind`).
    if let Some(r) = phrase_record.as_deref() {
        let _ = r;
        if !(args.json && args.no_engraving_card) {
            // Under `--json` without `--out FILE` the record is not on this card.
            let what = if args.json && args.out.is_none() {
                "THE phrase_record FIELD OF THE JSON"
            } else {
                "THIS RECORD"
            };
            writeln!(
                stderr,
                "{what} CARRIES THE PHRASE. Feed it to `me sysw pack --pack-preimage` \
                 to cut a HASHLOCK PHRASE plate; treat the file you put it in like the phrase itself."
            )
            .ok();
        }
    }
    if is_random && !(args.json && args.no_engraving_card) {
        writeln!(stderr, "One preimage per policy. Spending any path of a wsh wallet publishes this digest, and spending the hash path publishes the preimage. Never use these 32 bytes as a secret anywhere else.").ok();
    } else if !(args.json && args.no_engraving_card) {
        writeln!(stderr, "One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.").ok();
    }
    if typed_phrase && !(args.json && args.no_engraving_card) {
        writeln!(stderr, "WARNING: {phrase_warning}").ok();
        if d.unseen_space {
            writeln!(stderr, "WARNING: {SPACE_WARNING}").ok();
        }
    }
    // The two method warnings are about a chosen phrase, not one made just now.
    match d.method.filter(|_| typed_phrase) {
        Some(Method::Sha256) if !(args.json && args.no_engraving_card) => {
            writeln!(stderr, "WARNING: This is the brainwallet construction: anyone holding the digest tests 10^10 phrases per second. A phrase a person chose is not safe here; use six diceware words, --random-phrase --out FILE or --random --out FILE.").ok();
        }
        Some(Method::Hardened) if !(args.json && args.no_engraving_card) => {
            if d.phrase_chars.unwrap_or(0) < 20 {
                writeln!(stderr, "WARNING: this phrase is shorter than 20 characters. Even a 20-character phrase falls in about 72 days on one GPU, and a shorter one far sooner; choose it from a generator.").ok();
            }
        }
        _ => {}
    }
    if d.source.starts_with("preimage supplied (--hex)") && !(args.json && args.no_engraving_card) {
        writeln!(stderr, "WARNING: the first spend of this hash path publishes these 32 bytes in the clear, forever. If this value is also anything else's secret -- a seed's entropy, a key -- every use of that secret is public with it.").ok();
    }
    // F-535: THE `phrase:` RECORD CARRIES THE METHOD AND NOT THE KIND.
    //
    // `--emit-record` writes `phrase:<hex of "<method>,<phrase>">`. There is no
    // kind field in that grammar, so a record emitted under `--kind ripemd160`
    // is byte-identical to one emitted with no kind at all -- and the device,
    // deriving from it, produces a SHA256 lock (SPEC_hashlock_kinds §7.1 route
    // 4: a phrase record carries no kind, so the hashlock is sha256).
    //
    // The operator asked for one kind and the record means another. That is
    // worth saying HERE, because here is where they still have both facts in
    // front of them.
    //
    // NOT FIXED BY WIDENING THE GRAMMAR, deliberately. The record's wire form
    // belongs to mnemonic-engrave (`sysw::composer_records::phrase_record`) and
    // a field added here would be this repo leading a format it does not own --
    // the Rust-primary rule puts that in the primary first, with vectors. The
    // full fix is still F-535; this closes the silent half.
    //
    // The device is not blind to it either: its confirm screen names the kind
    // it derived, and its relation line says "no hash: record in the payload
    // has this digest" when the sha256 lock does not match a ripemd160 card.
    // This notice means the operator does not have to get that far to find out.
    if args.emit_record
        && args.kind.is_some_and(|k| k != HashKind::Sha256)
        && phrase_record.is_some()
        && !(args.json && args.no_engraving_card)
    {
        writeln!(
            stderr,
            "NOTE: the phrase: record above carries the METHOD, not the hash kind. Packed and \
             read back on the device it derives a SHA256 lock, not {}. The kind travels in the \
             hash: record and on the plate's own `hash:` line -- keep those with it.",
            kind.token()
        )
        .ok();
    }
    if is_random && !(args.json && args.no_engraving_card) {
        writeln!(stderr, "No phrase exists, so nothing can be guessed, and nothing can be remembered. The file you just wrote is the only copy until you cut the plate.").ok();
    }
    //
    // THE RULE, and it has TWO clauses. Everything above this line is THE CARD
    // -- what an operator transcribes or engraves -- and `--no-engraving-card`
    // may suppress it. Everything below is a NOTICE about a hazard in what was
    // just emitted, and suppressing the card is not consent to lose it. A new
    // line goes BELOW unless it is genuinely part of the card.
    //
    // SECOND CLAUSE, AND IT IS NOT OPTIONAL: every notice below still carries
    // `!(args.json && args.no_engraving_card)`. That PAIR is a machine-output
    // purity contract -- `hashlock_outputs.rs::json_both_variants` pins stderr
    // to exactly the PrivateKeyMaterial advisory there -- and a notice does not
    // get to break it. The machine-readable form of the same fact travels in
    // the `--json` object instead (`kind`, `kind_specified`, `digests_by_kind`).
    //
    // Reading clause one as licence to drop clause two is R0 round 8's I-1: the
    // hash256 notice shipped UNGUARDED for one round and put 485 bytes on a
    // stream pinned to one line.
    //
    // This boundary exists because the same mistake happened THREE TIMES in one
    // cycle -- R0 r4 C-1 (the §13.4 listing nested in the guard), r5 I-1 (the
    // guard one flag wider than its contract), r7 I-1 (the hash256 warning
    // nested in the guard). Three occurrences of one mistake is a wrong shape,
    // not three slips: before this line there was nothing in the code saying
    // which of the two kinds of thing a new `writeln!` was.
    //
    // NOT YET MOVED, and tracked as F-536: the three pre-existing `WARNING:`
    // lines above (brainwallet, short phrase, --hex publishes the preimage) are
    // hazard notices by this rule and are still card-scoped. Moving them is a
    // behaviour change no review found, so it is filed rather than folded here.

    // A NOTICE, not a card line: it is about the RECORD ON STDOUT, which ships
    // whether or not `--no-engraving-card` suppressed the card. Its twin above
    // is about the card's own `for md compose:` line and correctly goes with it.
    // Keeping both halves on the card would have lost this one on exactly the
    // piping path it describes (R0 round 8, M-3).
    if args.kind.is_some_and(|k| k != HashKind::Sha256) && !(args.json && args.no_engraving_card) {
        writeln!(
            stderr,
            "the record on stdout is for `me sysw pack`. An old `me` does not know `{0}` records \
             and asks for \"exactly 64 hex characters\": update `me`, and do not reshape the \
             record.",
            kind.token()
        )
        .ok();
        // THE THIRD CONSUMER, and it is the one that stays unready longest.
        //
        // The two lines above were written as conditionals so that md and me
        // shipping could not FALSIFY them -- and it worked, they are still
        // true. What it did not prevent is the list becoming INCOMPLETE: both
        // are now satisfiable, so an operator runs the list to exhaustion,
        // comes up clean, and the consumer that is NOT ready was never on it.
        // A caveat list that can be exhausted turns silence into assent
        // (P3 journey walk, J-2).
        //
        // Phrased about the FIRMWARE rather than a release, because a device
        // never flashed stays unable to read the tag forever -- "not yet"
        // would expire into a lie while the condition still holds.
        writeln!(
            stderr,
            "...and the SeedHammer II needs firmware with hashlock-kind \
             support to read a `{0}` record at all. Firmware without it counts the record \
             in the door's \"not understood\" total and builds NO hashlock path from it -- \
             it does not misread the digest, it ignores it. Do not strip the kind tag to \
             make it parse.",
            kind.token()
        )
        .ok();
    }
    // The object's `kind` field is the machine-readable form of this hazard, so
    // nothing is lost under the pinned pair -- only moved, as with §13.4 below.
    if kind == HashKind::Hash256 && !(args.json && args.no_engraving_card) {
        // Spec §13.2's operator-facing Critical, at the moment of emission:
        // hash256 and sha256 are BOTH 64 hex, so the tag is the only thing
        // distinguishing them. `me sysw pack` refuses the tagged record with
        // "hash: must be exactly 64 hex characters" -- and obeying that
        // literally means deleting `hash256:`, which leaves a record that
        // pack ACCEPTS and `me sysw show` then labels "sha256 hashlock".
        // A funded wallet whose hashlock the plate does not satisfy.
        writeln!(
                stderr,
                "WARNING: this record's `hash256:` tag is the ONLY thing distinguishing it from a \
                 sha256 record -- both digests are 64 hex. If a tool refuses it asking for \"exactly \
                 64 hex characters\", DO NOT DELETE THE TAG to satisfy it: the result is accepted as \
                 a SHA256 hashlock and the wallet it builds cannot be spent with this preimage. The \
                 tool is what needs hash256 support."
            )
            .ok();
    }

    if args.kind.is_none() && !(args.json && args.no_engraving_card) {
        // SPEC §13.4: a plate cut before --kind existed carries no kind, so
        // listing all four turns an impossible check into a lookup. What is
        // forbidden is assuming sha256 in silence -- which is what this did.
        //
        // OUTSIDE the --no-engraving-card guard ON PURPOSE. §13.4's clause is
        // unconditional, and the operator who suppresses the card is the one
        // who most needs this: the card carries the PREIMAGE, so suppressing
        // it is the safety-conscious choice, and nesting this inside it hands
        // that operator one unlabelled sha256 digest instead. It shipped that
        // way once (R0 round 4, C-1). Do not fold it back in.
        //
        // The guard is `!(json && no_engraving_card)` -- BOTH flags -- because
        // that pair, and only that pair, is what `hashlock_outputs.rs` pins to
        // exactly the PrivateKeyMaterial advisory (§4.4, §11). There the notice
        // changes channel instead, into `kind_specified` and `digests_by_kind`
        // on the object.
        //
        // It was `!args.json` alone for one round (R0 round 5, I-1), which is
        // BROADER than the contract. Under plain `--json > out.json` -- the
        // normal way to use it -- the card still prints to the terminal, its
        // `for md compose:` line still says `sha256=`, and the §13.4 notice had
        // gone into the redirected file. The human was shown one unlabelled
        // sha256 operand with nothing saying a kind was never chosen.
        writeln!(
            stderr,
            // "preimage", not "phrase": --random, --hex and the ms1-plate route have
            // no phrase at all, and on --random this line lands two lines after
            // "No phrase exists". The digest is of the PREIMAGE on every route,
            // so one word is true everywhere. (Journey walk M-1 -- the same
            // object-conflation class as R0 round 5's Critical.)
            "no --kind given; stdout carries the sha256 record. This preimage's digest under each kind:"
        )
        .ok();
        for k in [
            HashKind::Sha256,
            HashKind::Hash256,
            HashKind::Ripemd160,
            HashKind::Hash160,
        ] {
            writeln!(
                stderr,
                "  {:<10} {}",
                k.token(),
                hex(k.digest(&d.x).as_slice())
            )
            .ok();
        }
    }
    // The JSON carries the secret only without `--out FILE`; an `--out` that names stdout as a
    // stream puts the preimage on stdout in either mode (spec 1.1, DP1 and T67).
    if (args.json && args.out.is_none())
        || args
            .out
            .as_deref()
            .is_some_and(crate::out::names_stdout_stream)
    {
        emit_output_class_advisory(OutputClass::PrivateKeyMaterial, true, &mut stderr);
    }
    Ok(0)
}
