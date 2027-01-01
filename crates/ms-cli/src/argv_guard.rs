//! **THE PRE-PARSER argv GUARD — the first `std::env::args()` site `ms` has
//! ever had.**
//!
//! Before P2, `ms encode --phrase "<a real seed>"` exited **0 in silence**.
//! `ms` never read its own argv, never fstat'ed its stdout, and never created a
//! file with a mode: measured, `git grep -n 'env::args'` and
//! `git grep -n 'fs::write\|OpenOptions\|set_permissions\|0o600\|0o077\|0o044\|st_mode'`
//! both scoped to `crates/` returned **zero hits**. So this is not a port of a
//! mechanism onto a tool that had a worse version of it. It is the first
//! installation, on the tool that holds the material the whole cycle is about.
//!
//! ## An ms1 string on argv is ACCEPTED, with a warning (Brian 2026-11-29)
//!
//! Everything below describes the guard as it refuses. One kind of token no
//! longer is refused: a token that holds an ms1 string or share (`holds_ms1`). It is replaced by `-` for clap, its bytes go to the
//! admitted side channel, and once clap has said whether a verb's ms1 argument
//! took it, [`announce`] prints one warning per token on stderr -- its position
//! and length, never its value -- then the private channel and the history
//! block (`design/FIX_ms_argv_1130.md` W1-W4). The value of `--in`/`--out` is a
//! path and is used as given, named by position and length in every message. A
//! phrase, hex, a passphrase or a hashlock phrase is refused unless
//! explicitly admitted by `--allow-argv-secret`; the value of `--phrase`, `--hex`,
//! `--passphrase` and `--hashlock-phrase` keeps its flag-keyed verdict even when
//! it is ms1-shaped.
//!
//! ## It runs BEFORE `Cli::try_parse()`, and that ordering is the fix
//!
//! A guard downstream of the parser has already lost. `mt`'s source records the
//! lesson from the other side: when its check lived inside the `encode`
//! subcommand, clap rejected the unexpected positional first **and clap's error
//! echoed the entire bearer transaction to stderr**. `ms` maps every clap error
//! to 64 (`main.rs`, the `Cli::try_parse()` arm) and clap names the offending
//! VALUE for any shape with no declared flag to blame, so a guard placed one
//! line lower would put the material in a second public place while refusing it.
//!
//! ## Two layers, and each covers what the other cannot
//!
//! - **Flag-keyed**, matched as strings with no parse: nine of `ms`'s fourteen
//!   secret-bearing channels are behind a flag, and behind a flag the VALUE does
//!   not have to be recognised at all. This is what makes an UPPERCASE phrase
//!   refuse with THIS message rather than with clap's wordlist error — measured
//!   before any code: eight of the ninety-two cross-product rows already exited
//!   1 silently, so *"exit non-zero and no leak"* could never have failed there.
//! - **Value-shape**, for the five channels where material arrives positionally:
//!   an `ms1` by HRP and charset (warned about, not refused), a BIP-39 phrase by
//!   wordlist, hex by charset and length.
//!
//! An UNQUOTED phrase is N separate tokens, each a single word, so the shape layer
//! does not reach it; a window does: twelve or more consecutive BIP-39 words (any
//! shipped list) are refused by position (E6), and under the override they are one
//! admitted positional. A single word never refuses, so `combine` stays a subcommand.
//!
//! ## Every token is normalised FOUR ways
//!
//! Trim, ASCII-lowercase, the token whole, **and every `=`-split half of it**.
//! The fourth is the one a first draft dropped: `--phrase=<seed>` is ONE argv
//! token whose left half is not the flag string and whose right half is the
//! secret, so neither layer is even scoped to look at it. Splitting on every `=`
//! rather than the first costs nothing and cannot miss a shape. F-302 records
//! that the `=`-joined spelling leaks today and that a guard whose gate is built
//! from the space-joined spellings alone would pass its own gate while leaking.
//!
//! ## It honours no `--`
//!
//! `ms decode -- <ms1>` is a real shape (measured rc **0** today) and a scan of
//! raw argv reaches it precisely because it does not implement end-of-options.

/// `ms`'s twelve command words, from `ms --help`. **An ALLOWLIST, and that is
/// the whole safety argument for the words in the history block.**
///
/// The guard runs before clap has resolved anything, so the verb is whatever
/// token sits after the binary name — and it is interpolated straight into a
/// `fish` command the operator is told to type. Deriving the words instead
/// ("leading tokens that do not look like material") would admit a TRUNCATED or
/// otherwise unparseable secret into that command, since not-recognised is
/// exactly what a near-miss returns. An allowlist of the tool's own subcommand
/// words cannot carry material at all.
///
/// `ms` nests no subcommands, so exactly one word is ever appended.
const SUBCOMMANDS: [&str; 13] = [
    "hashlock",
    "derive",
    "encode",
    "decode",
    "inspect",
    "verify",
    "vectors",
    "gui-schema",
    "gen-man",
    "repair",
    "split",
    "combine",
    "help",
];

/// The five flag-keyed secret channels, as strings. No parse, no clap.
///
/// `--passphrase-stdin` is deliberately NOT here and cannot be caught by
/// accident: the match is EQUALITY, not a prefix test.
const SECRET_FLAGS: [&str; 5] = [
    "--phrase",
    "--hex",
    "--ms1",
    "--passphrase",
    "--hashlock-phrase",
];

/// Is `raw` (the value EXACTLY as clap will see it) a private channel rather
/// than material, for secret flag `flag`?
///
/// On `--hashlock-phrase` exactly `-` is stdin (ms-3), byte equality with no
/// trim, as on `--passphrase`: ` -` is material, refused without
/// `--allow-argv-secret`.
///
/// On `--passphrase` this is `passphrase_input::is_channel_value` -- the SAME
/// predicate the resolver classifies with, so the guard and the resolver
/// cannot disagree (F-687 fold 1, review M2: the guard used to trim, so
/// `--passphrase " -"` passed the guard as the stdin channel and then derived
/// with the literal passphrase " -"). Exactly `-` is stdin, `@env:VAR` the
/// environment; ` -`, `- `, `-\n` are material, as in mnemonic-toolkit.
/// On every other secret flag `-` keeps its trimmed stdin meaning.
fn is_channel(flag: &str, raw: &str) -> bool {
    if flag == "--passphrase" {
        crate::passphrase_input::is_channel_value(raw)
    } else if flag == "--hashlock-phrase" {
        raw == "-"
    } else {
        raw.trim() == "-"
    }
}

/// Is `raw`, the value of a secret flag other than `--passphrase`, `@env:` with the name of a
/// variable after it? No such flag reads one. Any other text after `@env:` may be the secret.
fn names_a_variable(flag: &str, raw: &str) -> bool {
    let name = raw.strip_prefix(crate::passphrase_input::ENV_PREFIX);
    flag != "--passphrase"
        && name.is_some_and(|n| {
            !n.starts_with(|c: char| c.is_ascii_digit())
                && !n.is_empty()
                && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// The first secret flag other than `--passphrase` whose value begins with `@env:`, as the usage
/// error to print (exit 64): no variable is read, and the text is not taken as the secret.
/// Asked only where no secret stands on the command line, or where `--allow-argv-secret` admits it.
fn env_on_a_flag_that_reads_none(argv: &[String]) -> Option<String> {
    argv.iter().enumerate().skip(1).find_map(|(i, token)| {
        let (name, at, value) = match token.split_once('=') {
            Some((name, value)) => (name, i, value),
            None => (token.as_str(), i + 1, argv.get(i + 1)?.as_str()),
        };
        let name = name.trim().to_ascii_lowercase();
        let flag = SECRET_FLAGS
            .iter()
            .find(|f| **f == name && **f != "--passphrase")?;
        if !value.starts_with(crate::passphrase_input::ENV_PREFIX) {
            return None;
        }
        let (surface, _) = argv_surface(argv);
        let verb = surface.strip_prefix("ms ").unwrap_or("encode");
        let channels = channels_and_left_out(argv, verb, flag_class(flag), false);
        Some(format!(
            "{flag} reads no environment variable; only --passphrase does. Argument {at} on ARGV \
             (arguments count from 0, and 0 is `ms` itself) begins with `@env:`, and it was not \
             used. Nothing was read and nothing was written.\n      \
             Use a private channel instead:\n      \
             {channels}"
        ))
    })
}

/// Every string a token could plausibly BE, normalised for classification.
///
/// **Neither trimming nor case-folding is optional.** ` ms1…`, `ms1…` and an
/// uppercase `MS1…` are the same material; a classifier that saw only the
/// literal token would let two of the four spellings through, which is measured
/// in the cross-product gate rather than assumed.
fn argv_candidates(token: &str) -> Vec<String> {
    let norm = |s: &str| s.trim().to_ascii_lowercase();
    let mut v = vec![norm(token)];
    if token.contains('=') {
        v.extend(token.split('=').map(norm));
    }
    v
}

/// The shortest run of consecutive argv tokens taken as an unquoted phrase
/// (architect-secret-mn-decisions-1124 E6).
const PHRASE_RUN: usize = 12;

/// Is this token, under the guard's trim, NFKD and lowercase, a word of any
/// shipped BIP-39 list? The Korean, Spanish and French lists hold NFKD bytes,
/// and a typed phrase is usually NFC, so a lookup without NFKD would let a
/// composed phrase escape the window (as mnemonic-toolkit's argv guard does).
fn is_bip39_word(token: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let w = token.trim().nfkd().collect::<String>().to_lowercase();
    !w.is_empty()
        && bip39::Language::ALL
            .iter()
            .any(|l| l.find_word(&w).is_some())
}

/// How many tokens from `i` on are BIP-39 words, in a row.
fn word_run_len(argv: &[String], i: usize) -> usize {
    argv[i..].iter().take_while(|t| is_bip39_word(t)).count()
}

/// E6: the first run of [`PHRASE_RUN`] or more consecutive BIP-39 words, as
/// `(first, last)` argv positions. The subcommand word at argv[1] is never
/// part of a run (`split` is a BIP-39 word); a single word never refuses.
fn first_word_run(argv: &[String]) -> Option<(usize, usize)> {
    let start = match argv.get(1).map(|t| t.trim().to_ascii_lowercase()) {
        Some(w) if SUBCOMMANDS.contains(&w.as_str()) => 2,
        _ => 1,
    };
    let mut i = start;
    while i < argv.len() {
        let n = word_run_len(argv, i);
        if n >= PHRASE_RUN {
            return Some((i, i + n - 1));
        }
        i += n.max(1);
    }
    None
}

/// What a token looks like, or `None`. The returned string NAMES A CLASS and
/// never reproduces any of the value.
fn material_class(candidate: &str) -> Option<&'static str> {
    // The separate mixed-phrase check runs before admitting an ms1 token.
    if holds_ms1(candidate) {
        return Some("an ms1 string (or one share of an ms1 share-set)");
    }
    if is_phrase_shaped(candidate) {
        return Some("a BIP-39 mnemonic");
    }
    if is_hex_entropy_shaped(candidate) {
        return Some("raw hex entropy");
    }
    None
}

/// Does `raw` hold an ms1 string anywhere: alone, several in one argument joined by anything, or
/// among other text? `ms1`, then data-alphabet characters, 48 or more in all, with display
/// separators dropped (`ms` strips them on intake) and in either case. So a grouped or an
/// upper-case string off a plate counts, and a filename such as `ms1-2026-08-23-backup.txt` does
/// not. It streams and copies nothing: the argument is secret.
///
/// A superset of `ms_codec::hashlock::looks_like_ms1`, which asks whether a value IS one string
/// and stays the phrase rule's test.
fn holds_ms1(raw: &str) -> bool {
    const DATA: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    // The two characters before this one, and the length of the run an `ms1` opened (0: none).
    let (mut back2, mut back1, mut run) = ('\0', '\0', 0usize);
    for c in raw
        .chars()
        .filter(|&c| !crate::format::is_display_separator(c))
    {
        let c = c.to_ascii_lowercase();
        if (back2, back1, c) == ('m', 's', '1') {
            run = 3;
        } else if run > 0 {
            run = if DATA.contains(c) { run + 1 } else { 0 };
        }
        if run >= 48 {
            return true;
        }
        (back2, back1) = (back1, c);
    }
    false
}

/// A quoted BIP-39 mnemonic: a legal word count, every word in some supported
/// wordlist.
///
/// Membership rather than `Mnemonic::parse_in`, deliberately: `parse_in` also
/// validates the CHECKSUM, so a mistyped or truncated phrase would come back
/// "not a mnemonic" — and a phrase one character wrong is still the operator's
/// seed sitting in `/proc` and in their shell history.
fn is_phrase_shaped(s: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let words: Vec<String> = s
        .split_whitespace()
        .map(|w| w.nfkd().collect::<String>().to_lowercase())
        .collect();
    if !matches!(words.len(), 12 | 15 | 18 | 21 | 24) {
        return false;
    }
    bip39::Language::ALL
        .iter()
        .any(|lang| words.iter().all(|w| lang.find_word(w).is_some()))
}

/// On a token already identified as carrying a card, the quoted-phrase
/// rule still applies on either side, or across an intervening card.
/// Use word membership, not checksum validity, just as for a phrase alone.
fn phrase_beside_card(token: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let value = token
        .strip_prefix("--ms1=")
        .or_else(|| token.strip_prefix("--in="))
        .or_else(|| token.strip_prefix("--out="))
        .unwrap_or(token);
    if value.split_whitespace().count() < PHRASE_RUN {
        return false;
    }
    let legal = |n| matches!(n, 12 | 15 | 18 | 21 | 24);
    let mut counts = vec![0usize; bip39::Language::ALL.len()];
    for word in value.split_whitespace() {
        if holds_ms1(word) {
            continue;
        }
        let normalized =
            zeroize::Zeroizing::new(word.nfkd().flat_map(char::to_lowercase).collect::<String>());
        for (count, lang) in counts.iter_mut().zip(bip39::Language::ALL) {
            if lang.find_word(&normalized).is_some() {
                *count += 1;
            } else {
                if legal(*count) {
                    return true;
                }
                *count = 0;
            }
        }
    }
    counts.into_iter().any(legal)
}

/// Raw entropy as hex, at one of the five legal lengths.
fn is_hex_entropy_shaped(s: &str) -> bool {
    matches!(s.len(), 32 | 40 | 48 | 56 | 64) && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// The words the history block names, plus whether the verb allowlist matched.
///
/// **They are VERB-QUALIFIED**: a two-character command name alone also finds
/// lines of other commands. When the token is not in the allowlist they fall
/// back to bare `ms`, so that no token of the command line is ever printed.
fn argv_surface(argv: &[String]) -> (String, bool) {
    match argv.get(1).map(|t| t.trim().to_ascii_lowercase()) {
        Some(word) if SUBCOMMANDS.contains(&word.as_str()) => (format!("ms {word}"), true),
        _ => ("ms".to_string(), false),
    }
}

/// The override flag. **It is a CHANNEL, not a flag** (§6d): its own parse
/// happens here, on raw argv, because it cannot be honoured by a layer that has
/// already handed the material to clap.
pub const ALLOW_FLAG: &str = "--allow-argv-secret";

/// The channel key for material that arrived positionally. `combine`'s variadic
/// shares share it, in argv order.
pub const CH_POSITIONAL: &str = "<positional>";

/// The material the override ADMITTED, keyed by channel.
///
/// **The admitted token is substituted, never removed, and never re-presented
/// to clap.** Removing it strands `encode` and `split`, whose required
/// `ArgGroup` then has no member -- measured: `ms encode` exits 64 with
/// `error: the following required arguments were not provided:` and the group's
/// own usage line, and removing only the value gives `error: a value is required
/// for '--phrase <PHRASE>'`. So the value becomes `-`, the stdin sentinel `ms`
/// already parses on every one of the fourteen channels, and the material comes
/// through here instead. `-` is not the material, so nothing §6d forbids is
/// re-presented: §6d rules only that admitted material is *"never re-presented
/// to clap as a positional"*, and `--phrase -` satisfies the group while
/// carrying nothing.
static ADMITTED: std::sync::OnceLock<std::collections::HashMap<String, Vec<String>>> =
    std::sync::OnceLock::new();

/// The material admitted on `channel`, in argv order, or `None`.
///
/// Consulted by `read_input` / `read_phrase_input` / `read_shares` **before**
/// stdin, which is what makes the substituted `-` a placeholder rather than a
/// real stdin read. The gate for that distinction is the same invocation run
/// with stdin at `/dev/null`: material that truly came from stdin cannot
/// survive it.
pub fn admitted(channel: &str) -> Option<&'static [String]> {
    ADMITTED.get()?.get(channel).map(|v| v.as_slice())
}

/// What the guard decided.
pub enum Decision {
    /// Refuse, with this message. Exit 8 (REFUSED).
    Refuse(String),
    /// A USAGE error the guard itself detects on raw argv, with this message.
    /// Exit 64, the same code clap gives for its own. Distinct from `Refuse`
    /// because nothing secret was supplied: the operator wrote a malformed
    /// command line, not a leaky one (post-impl review I-3).
    Usage(String),
    /// Proceed, parsing THIS argv -- the original, or the substituted one.
    Proceed(Vec<String>),
}

/// What an ms1 token on argv is, for the verbs.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ms1Kind {
    /// A value an ms1 reader may take: a positional, or the value of `--ms1`.
    Value,
    /// The value of `--in` / `--out` (the flag is carried): a PATH, never an
    /// ms1 input, used as given.
    Path(&'static str),
}

/// One ms1-shaped token on argv (FIX_ms_argv_1130 W1).
#[derive(Clone, Debug)]
struct Ms1Tok {
    /// Index in the original argv (0 is `ms`).
    orig: usize,
    /// `chars().count()` of the whole argv token.
    len: usize,
    /// The token holds a line break, so shell history keeps it on more than one line.
    broken: bool,
    kind: Ms1Kind,
    /// Index of its placeholder in the argv clap parses, for a `Value`.
    sub: Option<usize>,
    /// The path as clap hands it to the verb, for a `Path`.
    value: String,
}

/// The ms1 tokens of this call, kept for the warning (printed once clap has
/// said whether each was taken) and for naming a warned `--in`/`--out` value.
struct Plan {
    toks: Vec<Ms1Tok>,
    surface: String,
    allowlisted: bool,
    /// Index of the first literal `--` in the argv clap parses (clap does not
    /// count it in `indices_of`).
    dashdash: Option<usize>,
    /// A phrase- or hex-shaped `--in`/`--out` value (only reachable under
    /// `--allow-argv-secret`): a path used as given, never warned about, but
    /// named like a warned one in every message (fixdoc-bh-ms-argv-r8-echo).
    named: Vec<Ms1Tok>,
}

/// The `--in`/`--out` values (before any `--`) that carry phrase or hex
/// material and are not ms1-shaped (those are [`ms1_tokens`]' `Path`s).
///
/// A material-shaped --out is used as the name given (S3 superseded by Q1(b)); only the messages withhold it.
fn material_paths(argv: &[String]) -> Vec<Ms1Tok> {
    let is_material = |t: &str| {
        !token_is_ms1(t)
            && argv_candidates(t)
                .iter()
                .any(|c| material_class(c).is_some())
    };
    let mut v = Vec::new();
    let mut i = 1;
    while i < argv.len() {
        let token = &argv[i];
        if token == "--" {
            break;
        }
        for flag in ["--in", "--out"] {
            if token == flag {
                if let Some(next) = argv.get(i + 1).filter(|n| *n != ALLOW_FLAG) {
                    if is_material(next) {
                        v.push(Ms1Tok {
                            orig: i + 1,
                            len: next.chars().count(),
                            broken: false,
                            kind: Ms1Kind::Path(flag),
                            sub: None,
                            value: next.clone(),
                        });
                    }
                    i += 1;
                }
            } else if let Some(rest) = token.strip_prefix(&format!("{flag}=")) {
                if is_material(token) {
                    v.push(Ms1Tok {
                        orig: i,
                        len: token.chars().count(),
                        broken: false,
                        kind: Ms1Kind::Path(flag),
                        sub: None,
                        value: rest.to_string(),
                    });
                }
            }
        }
        i += 1;
    }
    v
}

static PLAN: std::sync::OnceLock<Plan> = std::sync::OnceLock::new();

/// Does this token hold an ms1 string?
fn token_is_ms1(token: &str) -> bool {
    holds_ms1(token)
}

/// W1: the ms1 tokens of `argv`, in argv order. Never the value of `--phrase`,
/// `--hex`, `--passphrase` or `--hashlock-phrase` (those keep the flag-keyed
/// verdict), never `--allow-argv-secret`.
fn ms1_tokens(argv: &[String]) -> Vec<Ms1Tok> {
    const KEEP_VERDICT: [&str; 4] = ["--phrase", "--hex", "--passphrase", "--hashlock-phrase"];
    let mut toks = Vec::new();
    let mut after_dashdash = false;
    let mut i = 1;
    'scan: while i < argv.len() {
        let token = &argv[i];
        if token == ALLOW_FLAG {
            i += 1;
            continue;
        }
        if token == "--" {
            after_dashdash = true;
            i += 1;
            continue;
        }
        if !after_dashdash {
            // bh-ms-C1: exact flag bytes; the value is a path.
            for flag in ["--in", "--out"] {
                if token == flag {
                    match argv.get(i + 1) {
                        Some(next) if next != ALLOW_FLAG => {
                            if token_is_ms1(next) {
                                toks.push(Ms1Tok {
                                    orig: i + 1,
                                    len: next.chars().count(),
                                    broken: next.contains('\n'),
                                    kind: Ms1Kind::Path(flag),
                                    sub: None,
                                    value: next.clone(),
                                });
                            }
                            i += 2;
                        }
                        _ => i += 1,
                    }
                    continue 'scan;
                }
                if let Some(rest) = token.strip_prefix(&format!("{flag}=")) {
                    if token_is_ms1(token) {
                        toks.push(Ms1Tok {
                            orig: i,
                            len: token.chars().count(),
                            broken: token.contains('\n'),
                            kind: Ms1Kind::Path(flag),
                            sub: None,
                            value: rest.to_string(),
                        });
                    }
                    i += 1;
                    continue 'scan;
                }
            }
        }
        let whole = token.trim().to_ascii_lowercase();
        if KEEP_VERDICT.contains(&whole.as_str()) {
            i += 2;
            continue;
        }
        if let Some((lhs, _)) = whole.split_once('=') {
            if KEEP_VERDICT.contains(&lhs) {
                i += 1;
                continue;
            }
        }
        if whole == "--ms1" {
            if let Some(next) = argv.get(i + 1) {
                if token_is_ms1(next) {
                    toks.push(Ms1Tok {
                        orig: i + 1,
                        len: next.chars().count(),
                        broken: next.contains('\n'),
                        kind: Ms1Kind::Value,
                        sub: None,
                        value: String::new(),
                    });
                    i += 2;
                    continue;
                }
            }
            i += 1;
            continue;
        }
        if token_is_ms1(token) {
            toks.push(Ms1Tok {
                orig: i,
                len: token.chars().count(),
                broken: token.contains('\n'),
                kind: Ms1Kind::Value,
                sub: None,
                value: String::new(),
            });
        }
        i += 1;
    }
    toks
}

/// Keep the plan for the warning and for naming a warned path.
fn record_plan(
    argv: &[String],
    parsed: &[String],
    mut toks: Vec<Ms1Tok>,
    sub_of: &std::collections::HashMap<usize, usize>,
) {
    for t in toks.iter_mut() {
        if t.kind == Ms1Kind::Value {
            t.sub = sub_of.get(&t.orig).copied();
        }
    }
    let (surface, allowlisted) = argv_surface(argv);
    let _ = PLAN.set(Plan {
        toks,
        surface,
        allowlisted,
        dashdash: parsed.iter().skip(2).position(|t| t == "--").map(|p| p + 2),
        named: material_paths(argv),
    });
}

/// **THE GUARD.** Scan raw argv, and either refuse or hand back the argv clap
/// should parse.
///
/// An ms1 token is accepted on every verb, with or without the override (Brian
/// 2026-11-29): it becomes `-` for clap and its bytes go to the admitted side
/// channel; `announce` then warns about it once clap has said whether a reader
/// took it. A phrase, hex, a passphrase or a hashlock phrase is refused as ever.
pub fn decide(argv: &[String]) -> Decision {
    let toks = ms1_tokens(argv);
    if override_applies(argv) {
        if let Some(msg) = env_on_a_flag_that_reads_none(argv) {
            return Decision::Usage(msg);
        }
        return match substitute_with(argv, false) {
            Ok((v, sub_of)) => {
                record_plan(argv, &v, toks, &sub_of);
                Decision::Proceed(v)
            }
            Err(msg) => Decision::Usage(msg),
        };
    }
    let skip: std::collections::HashSet<usize> = toks.iter().map(|t| t.orig).collect();
    match find_argv_material(argv, &skip) {
        Some((i, class)) => Decision::Refuse(refusal(argv, i, class)),
        None if first_word_run(argv).is_some() => {
            let (a, b) = first_word_run(argv).unwrap_or_default();
            Decision::Refuse(refusal_run(argv, a, b))
        }
        None if env_on_a_flag_that_reads_none(argv).is_some() => {
            Decision::Usage(env_on_a_flag_that_reads_none(argv).unwrap_or_default())
        }
        None if toks.is_empty() => Decision::Proceed(argv.to_vec()),
        None => match substitute_with(argv, true) {
            Ok((v, sub_of)) => {
                record_plan(argv, &v, toks, &sub_of);
                Decision::Proceed(v)
            }
            Err(msg) => Decision::Usage(msg),
        },
    }
}

const WARN_HEAD: &str = "warning: argument";
const WARN_TAIL_TAKEN: &str = "It was taken as ms1 input.";
const WARN_TAIL_NOT_TAKEN: &str =
    "It was not taken as ms1 input; the channel below names what reads it.";

fn warning_line(t: &Ms1Tok, taken: bool) -> String {
    format!(
        "{WARN_HEAD} {} ({} characters) looks like a secret (an ms1 card or share); it is now in your \
         shell history. {}\n",
        t.orig,
        t.len,
        if taken {
            WARN_TAIL_TAKEN
        } else {
            WARN_TAIL_NOT_TAKEN
        }
    )
}

/// Said before the history block for an argument with a line break (bash and zsh keep the command
/// on several lines of `$HISTFILE`).
const BROKEN_ENTRY: &str = "A line break was typed inside that argument, so bash and zsh keep the command on more than one line: delete every one of them.";

/// What a person is told about a secret in the shell history, as it is printed on `system` (a
/// value of `std::env::consts::OS`). It does not promise that the secret is gone. The text is that
/// of the history block of mnemonic-io-lib, word for word; `tests/history_text` holds
/// it.
fn history_block(words: &str, system: &str) -> Vec<String> {
    let mut lines = vec![
        "YOUR SHELL MAY HAVE KEPT THIS COMMAND, WITH THE SECRET, IN ITS HISTORY. If the secret guards real money, the safe way is a new one: copies can stay behind that nobody finds.".to_string(),
        "To take the command out, close every other terminal (tmux and screen sessions too), and in this one type:".to_string(),
        r#"  bash or zsh:  f=$HISTFILE; unset HISTFILE; nano "$f""#.to_string(),
        "                then delete every line of the command, and save.".to_string(),
        "                If your zsh history file is or ever was a symbolic link: zsh can replace the link with a separate file, and the old file keeps the line. Open the file that the link pointed to as well, and delete the line there. If you cannot find it, assume a copy remains.".to_string(),
        "  fish:         history merge".to_string(),
        format!(r#"                history delete --contains "{words}""#),
        "                then answer with the number of every line that shows the command, each typed twice with two dots, as in 1..1 or 1..1 2..2".to_string(),
    ];
    if system == "macos" {
        lines.extend([
            "  macOS, also:  nano ~/.zsh_history".to_string(),
            "                then delete every line of the command there too, and save. Then type:".to_string(),
            "                (cd ~/.zsh_sessions && rm ./*.history*)".to_string(),
            "                This deletes the copies that Terminal keeps for each window (if you typed it exactly so, with the parentheses, an error means that there are none). For bash, type bash in the place of zsh in both lines. In Terminal the bash or zsh line above can open an empty file: these two are needed all the same. If you typed the command in fish, leave both lines out.".to_string(),
        ]);
    }
    lines.extend([
        "Look for the command, never for the secret: typing the secret would put it there again.".to_string(),
        "This does not prove that the secret is gone: your editor, your shell or a backup can hold a copy.".to_string(),
        "Then delete any file you pasted the secret from.".to_string(),
        "Last, close this terminal too: until then the up arrow can bring the command back.".to_string(),
    ]);
    lines
}

/// The channel lines of the warning, at eight spaces (W4).
fn warning_channel_lines(surface: &str, allowlisted: bool) -> Vec<String> {
    if !allowlisted {
        return vec!["        `ms inspect -` or `ms decode -` (stdin)".to_string()];
    }
    let verb = surface.strip_prefix("ms ").unwrap_or("encode");
    match verb {
        "decode" | "inspect" | "verify" | "derive" | "combine" | "hashlock" | "repair" => {
            private_channel_lines(verb, "an ms1 string", true, false)
                .into_iter()
                .map(|l| format!("    {l}"))
                .collect()
        }
        v => vec![format!(
            "        none on `ms {v}`, which takes no ms1 card; `ms inspect -` and `ms decode -` read one from stdin"
        )],
    }
}

/// The warning block: one line per token, then (once) the header, the channel
/// lines, an empty line and, unless `purge` is false, the history block.
fn render_block(
    toks: &[Ms1Tok],
    taken: &dyn Fn(&Ms1Tok) -> bool,
    surface: &str,
    allowlisted: bool,
    purge: bool,
) -> String {
    if toks.is_empty() {
        return String::new();
    }
    let mut s = String::new();
    for t in toks {
        s.push_str(&warning_line(t, taken(t)));
    }
    s.push_str("  Use a private channel next time:\n");
    for l in warning_channel_lines(surface, allowlisted) {
        s.push_str(&l);
        s.push('\n');
    }
    s.push('\n');
    // Only in front of the steps: a call without them here has the sentence in its refusal.
    if purge && toks.iter().any(|t| t.broken) {
        s.push_str("      ");
        s.push_str(BROKEN_ENTRY);
        s.push('\n');
    }
    if purge {
        s.push_str("      ");
        s.push_str(&history_block(surface, std::env::consts::OS).join("\n      "));
        s.push('\n');
    }
    s
}

/// The not-taken block for a call the guard itself ends (a refusal for another
/// token, `purge` false: that refusal carries the call's one history block; or the
/// flag-shaped-value usage error, `purge` true). Empty when no ms1 token.
pub fn ended_block(argv: &[String], purge: bool) -> String {
    let toks = ms1_tokens(argv);
    let (surface, allowlisted) = argv_surface(argv);
    render_block(&toks, &|_| false, &surface, allowlisted, purge)
}

/// Print the warning block of a call that went on to clap. `matches` is `None`
/// when clap returned an error (including `--help` and `--version`): then no
/// token was taken. Before anything else the call prints.
pub fn announce(matches: Option<&clap::ArgMatches>) {
    let Some(plan) = PLAN.get() else { return };
    let bound: Vec<usize> = matches
        .and_then(|m| m.subcommand())
        .map(|(name, sm)| {
            let id = match name {
                "decode" | "inspect" | "verify" | "derive" | "hashlock" | "repair" => "ms1",
                "combine" => "shares",
                _ => "",
            };
            if id.is_empty() {
                Vec::new()
            } else {
                sm.indices_of(id).map(|i| i.collect()).unwrap_or_default()
            }
        })
        .unwrap_or_default();
    let taken = |t: &Ms1Tok| {
        t.kind == Ms1Kind::Value
            && t.sub
                // A subcommand's `indices_of` counts from the token after the
                // subcommand word (argv[1]; the root takes no options), measured:
                // `ms verify -` binds `ms1` at 1, with `-` at argv index 2.
                // clap does not count a literal `--` either.
                .map(|s| {
                    let past_dashdash = plan.dashdash.map_or(0, |d| usize::from(d < s));
                    bound.contains(&(s - 1 - past_dashdash))
                })
                .unwrap_or(false)
    };
    let block = render_block(&plan.toks, &taken, &plan.surface, plan.allowlisted, true);
    eprint!("{block}");
}

/// If `p` is the value of a warned `--in`/`--out` (`flag`), its name:
/// `the --in value (argument N, L characters)`. The name carries nothing secret.
pub(crate) fn warned_name(flag: &str, p: &std::path::Path) -> Option<String> {
    let plan = PLAN.get()?;
    let p = p.to_str()?;
    plan.toks
        .iter()
        .chain(plan.named.iter())
        .find_map(|t| match t.kind {
            Ms1Kind::Path(f) if f == flag && t.value == p => Some(format!(
                "the {flag} value (argument {}, {} characters)",
                t.orig, t.len
            )),
            _ => None,
        })
}

/// How an error names a path flag's value (MSE-W2): the name of a warned value,
/// else `the --in file`. A path is argument text, so an error never prints it
/// (architect tools-clap-echo-1208); a success line naming a file `ms` wrote
/// ([`bare_path`]) and a command that must run as printed keep it.
pub(crate) fn flag_path(flag: &str, p: &std::path::Path) -> String {
    warned_name(flag, p).unwrap_or_else(|| format!("the {flag} file"))
}

/// `P` (or the name of a warned value), where the message already names the flag.
pub(crate) fn bare_path(flag: &str, p: &std::path::Path) -> String {
    warned_name(flag, p).unwrap_or_else(|| p.display().to_string())
}

/// Is this argv asking for the override, **on a surface that declares it**?
///
/// The flag is declared on the eight material verbs. On `vectors`,
/// `gui-schema` and `gen-man` it is not, and there is nothing to opt into --
/// those carry no material, so the guard has nothing to buy past. The surface
/// is the LITERAL token at `argv[1]`, not "the leading run of non-flag tokens":
/// the latter reading lets a FLAG VALUE spoof the surface, because filtering out
/// `-`-prefixed tokens keeps the value that follows one.
fn override_applies(argv: &[String]) -> bool {
    argv.iter().any(|t| t == ALLOW_FLAG)
        && matches!(
            argv.get(1).map(|t| t.trim()),
            Some("hashlock")
                | Some("encode")
                | Some("decode")
                | Some("inspect")
                | Some("verify")
                | Some("repair")
                | Some("split")
                | Some("combine")
                | Some("derive")
        )
}

/// Drop the override token, replace each material token with `-` (except the
/// value of `--in`/`--out`, which is a path, bh-ms-C1), and seed the material
/// into [`ADMITTED`].
///
/// `Err` is a USAGE error (exit 64), not a secret refusal: see the flag-shaped
/// value check below.
#[cfg(test)]
fn substitute(argv: &[String]) -> std::result::Result<Vec<String>, String> {
    substitute_with(argv, false).map(|(v, _)| v)
}

/// `keep_override`: leave a `--allow-argv-secret` token in the argv (the call
/// is not an override call: the flag is not declared on this verb). The map
/// returned says where each replaced token's `-` sits in the argv clap parses.
fn substitute_with(
    argv: &[String],
    keep_override: bool,
) -> std::result::Result<(Vec<String>, std::collections::HashMap<usize, usize>), String> {
    let mut sub_of: std::collections::HashMap<usize, usize> = Default::default();
    let mut map: std::collections::HashMap<String, Vec<String>> = Default::default();
    let mut out: Vec<String> = Vec::with_capacity(argv.len());
    let mut i = 0;
    // bh-ms-C1: set once a literal `--` is reached; clap reads everything after
    // it as a positional, so `--in`/`--out` are no longer flags there.
    let mut after_dashdash = false;
    while i < argv.len() {
        let token = argv[i].clone();
        if token == ALLOW_FLAG {
            if keep_override {
                out.push(token);
            }
            i += 1;
            continue;
        }
        if i > 0 && token == "--" {
            after_dashdash = true;
        }
        if i > 0 && !after_dashdash {
            // bh-ms-C1: the value of `--in`/`--out` is a path, never material.
            // Exact flag bytes only; nothing goes into the admitted map.
            if token == "--in" || token == "--out" {
                out.push(token);
                match argv.get(i + 1) {
                    Some(next) if next != ALLOW_FLAG => {
                        out.push(next.clone());
                        i += 2;
                    }
                    // §6j J1/J6: `--in -` is stdin and `--out -` is stdout, so a material placeholder `-`
                    // must never become the value of `--in` or `--out`. Keep the override token after
                    // it; clap refuses the missing value (exit 64).
                    Some(next) if argv[i] == "--in" || argv[i] == "--out" => {
                        out.push(next.clone());
                        i += 2;
                    }
                    _ => i += 1,
                }
                continue;
            }
            if token.starts_with("--in=") || token.starts_with("--out=") {
                out.push(token);
                i += 1;
                continue;
            }
        }
        let whole = token.trim().to_ascii_lowercase();
        if i > 0 && SECRET_FLAGS.contains(&whole.as_str()) {
            if let Some(value) = argv.get(i + 1) {
                let v = value.trim();
                // A FLAG IS NOT A VALUE. Without this, an omitted value made the
                // guard swallow the next flag and admit its NAME as the secret:
                // `ms hashlock --allow-argv-secret --hashlock-phrase --json
                // --no-engraving-card` derived a preimage from the six-byte
                // string `--json` and exited 0 (post-impl review I-3). `ms
                // hashlock` is where that first became a SUCCESS, because the
                // phrase rule admits every printable-ASCII string, so nothing
                // downstream could reject it. A usage error, not a secret
                // refusal: nothing secret was given, so there is nothing to
                // protect and nothing to redact.
                //
                // A bare `-` is exempt -- it is the stdin sentinel, not a flag --
                // and `--flag=-value` is the escape hatch for a value that
                // really begins with `-` (handled by the `=` branch below).
                // F-691: on `--passphrase` the flag-shape test reads the value
                // EXACTLY as clap would (untrimmed), so `"- "` is refused here
                // (exit 64) as mnemonic-toolkit's clap refuses it, instead of
                // being admitted as the literal passphrase `"- "`. Exact `-`
                // only is the stdin channel (`passphrase_input::is_channel_value`).
                // `--hashlock-phrase` reads the value the same way (ms-3).
                let exact = whole == "--passphrase" || whole == "--hashlock-phrase";
                let flag_shaped = if exact {
                    value != "-" && value.starts_with('-')
                } else {
                    v != "-" && v.starts_with('-')
                };
                if flag_shaped {
                    // ms-argv-flaglike-passphrase-echo: the value is named by
                    // its position, never shown (passphrase convention rule 9).
                    let n = i + 1;
                    return Err(format!(
                        "{whole} was given argument {n} on ARGV (arguments count from 0, \
                         and 0 is `ms` itself), which is a flag and not a value. \
                         Refusing rather than taking a flag's own name as the secret. \
                         If the value really begins with `-`, spell it {whole}=<value>; \
                         otherwise pass the secret on a private channel."
                    ));
                }
                if !is_channel(&whole, value) {
                    map.entry(whole.clone()).or_default().push(value.clone());
                    out.push(token);
                    out.push("-".to_string());
                    sub_of.insert(i + 1, out.len() - 1);
                    i += 2;
                    continue;
                }
            }
            // No next token at all, `-`, or an `@env:` channel: leave the
            // flag for clap (a valueless flag gets `a value is required for
            // '<flag>'` at exit 64); a channel value follows untouched.
            out.push(token);
            i += 1;
            continue;
        }
        if i > 0 {
            if let Some((lhs, _)) = whole.split_once('=') {
                if SECRET_FLAGS.contains(&lhs) {
                    // The value exactly as clap sees it (no trim): what the
                    // resolver will classify, and what the space spelling admits
                    // (bh-ms-C2: the exact value is admitted for every flag).
                    let exact = token.split_once('=').map(|(_, r)| r).unwrap_or("");
                    if !is_channel(lhs, exact) {
                        map.entry(lhs.to_string())
                            .or_default()
                            .push(exact.to_string());
                        out.push(format!("{lhs} -"));
                        // Two tokens, not one: `--phrase=-` also parses, but
                        // emitting the split form keeps the substituted argv in
                        // the same shape as the space-joined case.
                        out.pop();
                        out.push(lhs.to_string());
                        out.push("-".to_string());
                        sub_of.insert(i, out.len() - 1);
                        i += 1;
                        continue;
                    }
                }
            }
            // E6: under the override an unquoted phrase is ONE admitted
            // positional, as the quoted phrase is; clap sees `-`, never a word.
            let run = if i >= 2 { word_run_len(argv, i) } else { 0 };
            if run >= PHRASE_RUN {
                map.entry(CH_POSITIONAL.to_string())
                    .or_default()
                    .push(argv[i..i + run].join(" "));
                out.push("-".to_string());
                sub_of.insert(i, out.len() - 1);
                i += run;
                continue;
            }
            let is_material = argv_candidates(&token)
                .iter()
                .any(|c| material_class(c).is_some());
            if is_material {
                map.entry(CH_POSITIONAL.to_string())
                    .or_default()
                    .push(token);
                out.push("-".to_string());
                sub_of.insert(i, out.len() - 1);
                i += 1;
                continue;
            }
        }
        out.push(token);
        i += 1;
    }
    // `set` rather than `get_or_init`: one process, one substitution.
    let _ = ADMITTED.set(map);
    Ok((out, sub_of))
}

/// `(index, class)` of the first argv token carrying material, or `None`.
fn find_argv_material(
    argv: &[String],
    skip: &std::collections::HashSet<usize>,
) -> Option<(usize, &'static str)> {
    for (i, token) in argv.iter().enumerate().skip(1) {
        // A card does not make a phrase in the same argument public.
        if skip.contains(&i) {
            if phrase_beside_card(token) {
                return Some((i, "a BIP-39 mnemonic"));
            }
            continue;
        }
        // Layer 1 -- flag-keyed. The VALUE is not examined at all: behind a
        // secret flag, anything that is not the stdin sentinel is material by
        // declaration.
        let whole = token.trim().to_ascii_lowercase();
        if SECRET_FLAGS.contains(&whole.as_str()) {
            if let Some(value) = argv.get(i + 1) {
                if !skip.contains(&(i + 1))
                    && !is_channel(&whole, value)
                    && !names_a_variable(&whole, value)
                {
                    return Some((i + 1, declared_class(&whole, value)));
                }
            }
            continue;
        }
        if let Some((lhs, _)) = whole.split_once('=') {
            if SECRET_FLAGS.contains(&lhs) {
                // The value is everything after the FIRST `=`; a value that
                // itself contains `=` is still one value.
                let exact = token.split_once('=').map(|(_, r)| r).unwrap_or("");
                if !is_channel(lhs, exact) && !names_a_variable(lhs, exact) {
                    return Some((i, declared_class(lhs, exact)));
                }
                continue;
            }
        }

        // Layer 2 -- value-shape, over all four normalisations.
        for cand in argv_candidates(token) {
            if let Some(class) = material_class(&cand) {
                return Some((i, class));
            }
        }
    }
    None
}

/// What a flag-keyed channel carries. Named from the FLAG, because layer 1
/// never looks at the value.
/// The private channel that actually works for THIS verb and THIS material
/// (F-581).
///
/// The guard used to print one block for every verb -- `ms {verb} --in FILE`
/// and `ms {verb} -` -- plus a paragraph about `derive` whatever the verb was.
/// For `derive` BOTH suggested channels are wrong, measured:
///
/// ```text
/// ms derive --in seed.txt  -> error: string length 164 not in v0.1 set […]
/// ms derive - < seed.txt   -> error: string length 164 not in v0.1 set […]
/// ```
///
/// because `--in` and bare `-` stdin on `derive` read an ms1, not a phrase; the
/// phrase's one-liner is `ms derive --phrase - < seed.txt`. The guard
/// identified the verb and the material precisely and then prescribed a remedy
/// that fails for them -- and an operator who runs it, sees an error, and
/// retries on the command line has been taught to defeat the guard.
///
/// **Every line below was RUN before it was written here**, which is the whole
/// point of the finding: a prescribed remedy nobody executed is how this
/// happened.
fn private_channels(verb: &str, class: &str, value_is_ms1: bool, passphrase_named: bool) -> String {
    // Lines are joined explicitly rather than with `\`-continuations: the
    // continuation form put the caller's source indentation into the message.
    const PAD: &str = "\n      ";
    private_channel_lines(verb, class, value_is_ms1, passphrase_named).join(PAD)
}

/// The passphrase channel that works beside every printed line (stdin holds the seed there).
const PASSPHRASE_CHANNEL: &str = "--passphrase @env:VAR";

/// The options a way out leaves out although they decide the result or where it goes, each with
/// what is printed for it. Only text from this list is printed, never a token of the command line.
const LEFT_OUT_OPTIONS: [(&str, &str); 19] = [
    ("--replace", "--replace"),
    ("--separator", "--separator"),
    ("--no-engraving-card", "--no-engraving-card"),
    (
        "--phrase-looks-like-digest-ok",
        "--phrase-looks-like-digest-ok",
    ),
    ("--kind", "--kind"),
    ("--method", "--method"),
    ("--language", "--language"),
    ("--origin-path", "--origin-path"),
    // The hidden earlier name of the same option.
    ("--template", "--origin-path"),
    ("--account", "--account"),
    ("--network", "--network"),
    ("--passphrase", PASSPHRASE_CHANNEL),
    ("--passphrase-stdin", PASSPHRASE_CHANNEL),
    ("--passphrase-exact", "--passphrase-exact"),
    ("--to", "--to"),
    ("--group-size", "--group-size"),
    ("--emit-record", "--emit-record"),
    ("--out", "--out"),
    ("--json", "--json"),
];

/// How to fill the variable of [`PASSPHRASE_CHANNEL`] on `system` (a value of
/// `std::env::consts::OS`): a passphrase typed after `export VAR=` would be in the shell's history.
/// `IFS=` keeps the spaces at its ends. Windows gets no line for bash: Git Bash rewrites a variable
/// that looks like a path when it starts a Windows program.
fn fill_the_variable(system: &str) -> String {
    let (lines, shown, unset) = if system == "windows" {
        (
            "\n        PowerShell:   $env:VAR = [Net.NetworkCredential]::new('', (Read-Host -AsSecureString)).Password",
            "there is a star for each character",
            "Remove-Item Env:VAR",
        )
    } else {
        (
            "\n        bash or zsh:  IFS= read -rs VAR && export VAR\
             \n        fish:         read -s -x VAR",
            "fish shows a dot for each character",
            "unset VAR (fish: set -e VAR)",
        )
    };
    format!(
        "\n      VAR is an environment variable. Fill it like this, in the terminal where you run `ms`, \
         and the passphrase does not get into the shell's history:{lines}\
         \n      Enter that line alone, then type the passphrase and press Enter. It is not shown \
         ({shown}), so compare the fingerprint with your record: a slip gives another wallet. \
         When done: {unset}"
    )
}

/// The line that names them: `ms hashlock --kind hash256 --hashlock-phrase P`, run again as the
/// way out prints it, gives the sha256 record with exit 0. Empty when nothing is left out.
fn left_out_line(argv: &[String]) -> String {
    let mut names: Vec<&str> = Vec::new();
    for token in argv.iter().skip(1).take_while(|t| *t != "--") {
        let name = token.split_once('=').map_or(token.as_str(), |(n, _)| n);
        if let Some((_, printed)) = LEFT_OUT_OPTIONS.iter().find(|(k, _)| *k == name) {
            if !names.contains(printed) {
                names.push(printed);
            }
        }
    }
    if names.is_empty() {
        return String::new();
    }
    let fill = if names.contains(&PASSPHRASE_CHANNEL) {
        fill_the_variable(std::env::consts::OS)
    } else {
        String::new()
    };
    format!(
        "\n      These lines leave out options of your command. Give them again: {}{fill}",
        names.join(" ")
    )
}

/// The lines of [`private_channels`], each with its four leading spaces.
fn private_channel_lines(
    verb: &str,
    class: &str,
    value_is_ms1: bool,
    passphrase_named: bool,
) -> Vec<String> {
    let hexish = class.contains("hex");
    // THE MATERIAL DECIDES, not the flag it arrived behind: a preimage PLATE
    // passed to `--hashlock-phrase` is classed "a hashlock phrase" by
    // `flag_class`, and the route that reads it is still `--in` -- verified,
    // `ms hashlock --in <plate>` prints the digest (`hashlock_phrase_rule`).
    let ms1 = value_is_ms1 || class.contains("ms1");
    // `split` cannot run without its threshold and share count.
    let kn = if verb == "split" { " -k K -n N" } else { "" };
    // No channel of this verb reads this material: name none.
    let none = |what: &str| {
        vec![format!(
            "    ms {verb} --help      # `ms {verb}` has no channel for {what}"
        )]
    };
    let lines: Vec<String> = match verb {
        // `repair` takes no positional: its stdin channel is `--ms1 -`.
        "repair" if ms1 => vec![
            "    ms repair --in FILE      # read the ms1 from a file".to_string(),
            "    ms repair --ms1 -        # or pipe it on stdin".to_string(),
        ],
        "verify" | "derive" | "combine" | "decode" | "inspect" | "hashlock" if ms1 => vec![
            format!("    ms {verb} --in FILE      # read the ms1 from a file"),
            format!("    ms {verb} -              # or pipe it on stdin"),
        ],
        _ if ms1 => none("an ms1 string"),
        // `--in`/stdin on `derive` read an ms1. Hex has its own channel.
        "derive" if hexish => {
            vec!["    ms derive --hex - < entropy.hex   # hex on stdin".to_string()]
        }
        // `--phrase -` reads the phrase on stdin (measured: ms 0.20.4 derive
        // --phrase - < seed.txt exits 0); the two-command route stays as the
        // alternative.
        "derive" => {
            let mut lines = vec![
                "    ms derive --phrase - < seed.txt   # phrase on stdin".to_string(),
                "    ms encode --in seed.txt --out card.ms1   # phrase -> card, once".to_string(),
                "    ms derive --in card.ms1                   # then derive from the card".to_string(),
            ];
            if !passphrase_named {
                lines.push("A passphrase goes on its own channel:".to_string());
                lines.push("    ms derive --in card.ms1 --passphrase-stdin < pass.txt".to_string());
            }
            lines
        }
        // `hashlock` takes a preimage or a phrase, each on its own flag.
        "hashlock" if hexish => {
            vec!["    ms hashlock --hex - < preimage.hex   # 64 hex on stdin".to_string()]
        }
        "hashlock" => vec!["    ms hashlock --hashlock-phrase-stdin < phrase.txt".to_string()],
        "encode" | "split" if hexish => vec![format!(
            "    ms {verb}{kn} --hex - < entropy.hex   # hex on stdin"
        )],
        // `--in` on encode/split reads a phrase; stdin is `--phrase -`.
        "encode" | "split" if class == "a BIP-39 mnemonic" => vec![
            format!("    ms {verb}{kn} --in FILE      # read it from a file"),
            format!("    ms {verb}{kn} --phrase -     # or pipe it on stdin"),
        ],
        // `--in` on verify is the CARD; the phrase rides `--phrase -`.
        "verify" if class == "a BIP-39 mnemonic" => vec![
            "    ms verify --in card.ms1 --phrase - < seed.txt   # the card, and the phrase on stdin".to_string(),
        ],
        _ => none(class),
    };
    lines
}

// Refusal is already decided. Only refine the name of the material.
fn declared_class(flag: &str, value: &str) -> &'static str {
    if flag == "--ms1" {
        if let Some(label @ ("a BIP-39 mnemonic" | "raw hex entropy")) = material_class(value) {
            return label;
        }
    }
    flag_class(flag)
}

fn flag_class(flag: &str) -> &'static str {
    match flag {
        "--phrase" => "a BIP-39 mnemonic",
        "--hex" => "raw hex entropy",
        "--ms1" => "an ms1 string",
        "--hashlock-phrase" => "a hashlock phrase",
        _ => "a BIP-39 passphrase",
    }
}

/// The refusal. **It names the CLASS and the position, never the value or its
/// length (passphrase convention rule 9)** —
/// printing the value back would put the material in a SECOND public place,
/// which is the defect this message exists to name.
///
/// `prctl(PR_SET_DUMPABLE, 0)` (`process_hardening::set_non_dumpable`) does not
/// close `/proc/$PID/cmdline`: the file stays mode 0444, so every user of the
/// machine can read it while `ms` runs, and the text says so
/// (tests/argv_open_to_every_user.rs).
fn refusal(argv: &[String], index: usize, class: &str) -> String {
    refusal_with(
        argv,
        index,
        &format!(
            "argument {index} on ARGV (arguments count from 0, and 0 is `ms` itself) is {class}"
        ),
        class,
        argv.get(index).is_some_and(|t| t.contains('\n')),
    )
}

/// E6: an unquoted phrase, named by its first and last positions.
fn refusal_run(argv: &[String], first: usize, last: usize) -> String {
    let class = "a BIP-39 mnemonic";
    refusal_with(
        argv,
        first,
        &format!(
            "arguments {first} through {last} on ARGV (arguments count from 0, and 0 is \
             `ms` itself) are {class}"
        ),
        class,
        argv[first..=last].iter().any(|t| t.contains('\n')),
    )
}

/// The lines of [`private_channels`], then the options they leave out.
fn channels_and_left_out(argv: &[String], verb: &str, class: &str, value_is_ms1: bool) -> String {
    // A refused passphrase says nothing about how the seed was supplied.
    let class = if verb == "derive"
        && class == "a BIP-39 passphrase"
        && argv
            .iter()
            .take_while(|t| *t != "--")
            .any(|t| t == "--hex" || t.starts_with("--hex="))
    {
        flag_class("--hex")
    } else {
        class
    };
    let left_out = left_out_line(argv);
    let channels = private_channels(
        verb,
        class,
        value_is_ms1,
        left_out.contains(PASSPHRASE_CHANNEL),
    );
    // Nothing is left out where the verb has no channel for this material.
    if channels.contains("has no channel for") {
        channels
    } else {
        channels + &left_out
    }
}

fn refusal_with(argv: &[String], index: usize, subject: &str, class: &str, broken: bool) -> String {
    let (surface, _) = argv_surface(argv);
    let verb = surface.strip_prefix("ms ").unwrap_or("encode").to_string();
    let history = history_block(&surface, std::env::consts::OS).join("\n      ");
    // For the refused token, or for an ms1 token warned about ahead of this refusal.
    let broken = if broken || ms1_tokens(argv).iter().any(|t| t.broken) {
        format!("{BROKEN_ENTRY}\n      ")
    } else {
        String::new()
    };
    // The refused token, with any `--flag=` prefix stripped: `flag_class` names
    // the FLAG's kind, which is not always the value's.
    // A card with a phrase beside it is refused for the phrase.
    let value_is_ms1 = argv
        .get(index)
        .map(|s| {
            let v = s.split_once('=').map(|(_, v)| v).unwrap_or(s);
            holds_ms1(v) && !phrase_beside_card(v)
        })
        .unwrap_or(false);
    let channels = channels_and_left_out(argv, &verb, class, value_is_ms1);
    format!(
        "{subject}.\n      \
         Refused BEFORE the command line was parsed; nothing was read and nothing \
         was written.\n      \
         While a command runs, every user of this machine can read its arguments \
         (`ps`, /proc/$PID/cmdline), and `ms` cannot prevent that. Your shell has \
         ALREADY written the line to its history. If other people have accounts \
         here, treat the secret as seen.\n      \
         Use a private channel instead:\n      \
         {channels}\n\n      \
         {broken}\
         {history}\n      \
         If argv is safe where you are -- a single-user air-gapped box, an \
         amnesic Tails session -- `--allow-argv-secret` proceeds."
    )
}

#[cfg(test)]
#[path = "../tests/history_text/mod.rs"]
mod history_text;

#[cfg(test)]
mod history_text_tests {
    use super::{fill_the_variable, history_block, history_text};

    #[test]
    fn the_history_text_is_word_for_word_on_every_system() {
        for system in ["linux", "macos", "windows"] {
            assert_eq!(
                history_block("tool verb", system),
                history_text::text("tool verb", system),
                "{system}"
            );
        }
    }

    #[test]
    fn the_fill_lines_are_word_for_word_on_every_system() {
        let unix = concat!(
            "\n      VAR is an environment variable. Fill it like this, in the terminal where you run `ms`, and the passphrase does not get into the shell's history:",
            "\n        bash or zsh:  IFS= read -rs VAR && export VAR",
            "\n        fish:         read -s -x VAR",
            "\n      Enter that line alone, then type the passphrase and press Enter. It is not shown (fish shows a dot for each character), so compare the fingerprint with your record: a slip gives another wallet. When done: unset VAR (fish: set -e VAR)",
        );
        let windows = concat!(
            "\n      VAR is an environment variable. Fill it like this, in the terminal where you run `ms`, and the passphrase does not get into the shell's history:",
            "\n        PowerShell:   $env:VAR = [Net.NetworkCredential]::new('', (Read-Host -AsSecureString)).Password",
            "\n      Enter that line alone, then type the passphrase and press Enter. It is not shown (there is a star for each character), so compare the fingerprint with your record: a slip gives another wallet. When done: Remove-Item Env:VAR",
        );
        assert_eq!(fill_the_variable("linux"), unix);
        assert_eq!(fill_the_variable("macos"), unix);
        assert_eq!(fill_the_variable("windows"), windows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        std::iter::once("ms".to_string())
            .chain(words.iter().map(|s| s.to_string()))
            .collect()
    }

    const PN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const PN64: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn substitute_keeps_path_values() {
        let got = substitute(&argv(&["encode", ALLOW_FLAG, "--in", PN, "--out", PN64])).unwrap();
        assert_eq!(got, argv(&["encode", "--in", PN, "--out", PN64]));
    }

    #[test]
    fn substitute_keeps_path_values_equals() {
        let in_eq = format!("--in={PN}");
        let out_eq = format!("--out={PN64}");
        let got = substitute(&argv(&["encode", ALLOW_FLAG, &in_eq, &out_eq])).unwrap();
        assert_eq!(got, argv(&["encode", &in_eq, &out_eq]));
    }

    #[test]
    fn substitute_path_rule_stops_at_dashdash() {
        let got = substitute(&argv(&["decode", ALLOW_FLAG, "--", "--in", PN])).unwrap();
        assert_eq!(got, argv(&["decode", "--", "--in", "-"]));
    }

    #[test]
    fn substitute_path_rule_is_exact_bytes() {
        for flag in ["--IN", "--In", "--OUT", " --in", "--in ", "--input"] {
            let got = substitute(&argv(&["decode", ALLOW_FLAG, flag, PN])).unwrap();
            assert_eq!(got, argv(&["decode", flag, "-"]), "{flag:?}");
        }
        for flag in ["--IN=", "--In=", " --in="] {
            let tok = format!("{flag}{PN}");
            let got = substitute(&argv(&["decode", ALLOW_FLAG, &tok])).unwrap();
            assert_eq!(got, argv(&["decode", "-"]), "{flag:?}");
        }
    }

    #[test]
    fn substitute_in_before_allow_flag_takes_no_value() {
        let got = substitute(&argv(&["encode", "--in", ALLOW_FLAG])).unwrap();
        assert_eq!(got, argv(&["encode", "--in", ALLOW_FLAG]));
    }

    #[test]
    fn substitute_out_before_allow_flag_takes_no_value() {
        let got = substitute(&argv(&["encode", "--out", ALLOW_FLAG])).unwrap();
        assert_eq!(got, argv(&["encode", "--out", ALLOW_FLAG]));
    }

    /// Driven through `holds_ms1`, the predicate the guard calls.
    #[test]
    fn a_filename_that_merely_starts_with_the_hrp_is_not_material() {
        // The near-miss control, as a unit test so the reason is next to the
        // rule: `.` ends the run long before 48 characters.
        assert!(!holds_ms1("ms1-2026-08-23-backup.txt"));
        // ...and the grouped spelling of a real card IS material, because that
        // is what `ms` itself ingests.
        assert!(holds_ms1(
            "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f"
        ));
        assert!(holds_ms1(
            "ms10e,ntrsq,qqqqq,qqqqq,qqqqq,qqqqq,qqqqq,qqcj9,sxraq,34v7f"
        ));
        assert!(holds_ms1(
            "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"
        ));
        // The BIP-173/QR spelling of a plate.
        assert!(holds_ms1(
            "MS10ENTRSQQQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F"
        ));
        // 48 is the floor: one character less is no string.
        let card = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
        assert!(holds_ms1(&card[..48]));
        assert!(!holds_ms1(&card[..47]));
    }

    #[test]
    fn a_single_bip39_word_is_not_a_phrase() {
        // `combine` is a BIP-39 word. If a single word counted, the guard would
        // refuse `ms combine` as its own subcommand.
        assert!(!is_phrase_shaped("combine"));
        assert!(is_phrase_shaped(
            "legal winner thank year wave sausage worth useful legal winner thank yellow"
        ));
    }

    #[test]
    fn a_phrase_with_a_broken_checksum_is_still_material() {
        // Membership, not `parse_in`. This phrase has 12 wordlist words and a
        // checksum that does not validate; it is still the operator's seed,
        // one character wrong, sitting in /proc.
        let broken = "legal winner thank year wave sausage worth useful legal winner thank zoo";
        assert!(
            bip39::Mnemonic::parse(broken).is_err(),
            "control: it really does not parse"
        );
        assert!(is_phrase_shaped(broken));
    }

    #[test]
    fn the_surface_falls_back_to_bare_ms_for_a_mistyped_verb() {
        assert_eq!(argv_surface(&argv(&["encode"])), ("ms encode".into(), true));
        assert_eq!(argv_surface(&argv(&["encoed"])), ("ms".into(), false));
        assert_eq!(argv_surface(&argv(&[])), ("ms".into(), false));
    }

    #[test]
    fn the_equals_joined_spelling_is_reached() {
        // F-302. Neither layer is scoped to look at `--phrase=<seed>` without
        // the `=`-split, because the whole token is not the flag string.
        let seed = "legal winner thank year wave sausage worth useful legal winner thank yellow";
        assert!(find_argv_material(
            &argv(&["encode", &format!("--phrase={seed}")]),
            &Default::default()
        )
        .is_some());
        assert!(
            find_argv_material(&argv(&["encode", "--phrase", seed]), &Default::default()).is_some()
        );
        assert!(
            find_argv_material(&argv(&["encode", "--phrase=-"]), &Default::default()).is_none()
        );
        assert!(
            find_argv_material(&argv(&["encode", "--phrase", "-"]), &Default::default()).is_none()
        );
    }

    #[test]
    fn passphrase_stdin_is_not_the_passphrase_flag() {
        // Equality, not a prefix test.
        assert!(find_argv_material(
            &argv(&["derive", "-", "--passphrase-stdin"]),
            &Default::default()
        )
        .is_none());
    }

    #[test]
    fn pp_s2_2_ms_refusal_gives_position_not_count() {
        let seed = "legal winner thank year wave sausage worth useful legal winner thank yellow";
        let Decision::Refuse(msg) = decide(&argv(&["encode", "--phrase", seed])) else {
            panic!("a seed on argv must be refused");
        };
        assert!(msg.contains("argument 3 on ARGV"), "{msg}");
        assert!(!msg.contains("characters long"), "{msg}");
        assert!(!msg.contains(&seed.chars().count().to_string()), "{msg}");
    }

    #[test]
    fn the_refusal_never_reproduces_the_value() {
        let seed = "legal winner thank year wave sausage worth useful legal winner thank yellow";
        let msg = match decide(&argv(&["encode", "--phrase", seed])) {
            Decision::Refuse(m) => m,
            Decision::Proceed(_) => panic!("a seed on argv must be refused"),
            Decision::Usage(m) => panic!("a seed on argv is a REFUSAL, not a usage error: {m}"),
        };
        for word in seed.split_whitespace() {
            assert!(
                !msg.to_lowercase().contains(word),
                "the refusal reproduced `{word}` -- it must name the CLASS and the \
                 CLASS and nothing else:\n{msg}"
            );
        }
        // pp-s2-2 (ruling T4): a refusal gives the position, not the count.
        assert!(
            !msg.contains("characters long"),
            "the refusal still states the length:\n{msg}"
        );
    }
}

#[test]
fn omitted_output_options_are_named_without_values() {
    for flag in [
        "--separator",
        "--replace",
        "--no-engraving-card",
        "--phrase-looks-like-digest-ok",
    ] {
        let line = left_out_line(&["ms".into(), "encode".into(), flag.into(), "VALUE".into()]);
        assert!(line.contains(flag) && !line.contains("VALUE"));
    }
}
