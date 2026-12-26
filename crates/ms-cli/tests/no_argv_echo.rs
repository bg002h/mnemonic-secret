//! **`ms` never prints back the text of an argument it could not use**
//! (architect tools-clap-echo-1208; secret row ms-clap-error-argv-echo-class).
//!
//! The pre-parser guard (`argv_guard`) refuses the secrets it can classify;
//! whatever it does not classify reached clap, which printed it back in its
//! error, or a reader or writer, which printed it as a path. These rows close
//! the CLASS at its source: a parse error names an argument by its position
//! and the flag by its declared name (MSE-W1), a file `ms` cannot read or
//! write is named by its flag (MSE-W2), and a value parser's reason is kept
//! only when it does not quote the value (MSE-W3).
//!
//! Out of these rows by ruling: a file `ms` has just written is named as typed
//! (hashlock's `written to <FILE>`), and the `--in` hex note's printed command
//! keeps the path `ms` just read, so it runs as printed.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn ms() -> PathBuf {
    assert_cmd::cargo::cargo_bin("ms")
}

struct Run {
    rc: Option<i32>,
    text: String,
    stderr: String,
}

fn run_in(dir: &Path, args: &[String]) -> Run {
    let o = Command::new(ms())
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .expect("ms should run");
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    Run {
        rc: o.status.code(),
        text: format!("{}{stderr}", String::from_utf8_lossy(&o.stdout)),
        stderr,
    }
}

/// Whether `text` holds `t`, or (for 12 or more characters) any 12 characters
/// of it in a row, ignoring case.
fn echoes(text: &str, t: &str) -> bool {
    let text = text.to_lowercase();
    let t: Vec<char> = t.to_lowercase().chars().collect();
    if t.len() < 12 {
        return text.contains(&t.iter().collect::<String>());
    }
    t.windows(12)
        .any(|w| text.contains(&w.iter().collect::<String>()))
}

/// Every argv slot a rejected argument can sit in, with `{T}` the argument.
/// Each one fails: clap rejects it, a reader cannot open it, a writer cannot
/// create it, or a value check refuses it.
const SLOTS: &[&str] = &[
    "{T}",
    "help {T}",
    "--{T}",
    "encode --{T}",
    "encode --hex - --separator {T}",
    "encode --hex - --language {T}",
    "encode --hex - --group-size {T}",
    "derive --network {T}",
    "derive --account {T}",
    "derive --origin-path {T}",
    "derive --json={T}",
    "split --hex - --threshold {T} --shares 3",
    "hashlock --random --kind {T}",
    "hashlock --random --no-engraving-card --out nodir/{T}",
    "decode --in {T}",
    "decode --in nodir/{T} --json",
    "inspect --in {T}",
    "verify --in {T}",
    "combine --in {T}",
    "repair --in {T}",
    "derive --in {T} --json",
];

/// Run every slot with `t`; return the rows that echoed it, or that exited 0
/// or wrote a file (each slot fails, and fails closed).
fn bad_rows(t: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for slot in SLOTS {
        let dir = tempfile::tempdir().unwrap();
        let args: Vec<String> = slot.split(' ').map(|w| w.replace("{T}", t)).collect();
        let r = run_in(dir.path(), &args);
        let wrote: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        if echoes(&r.text, t) || r.rc == Some(0) || !wrote.is_empty() {
            bad.push(format!(
                "ms {slot} with T = {t:?}: rc {:?}, echoed {}, wrote {wrote:?}: {}",
                r.rc,
                echoes(&r.text, t),
                r.stderr.lines().next().unwrap_or("")
            ));
        }
    }
    bad
}

/// Phrase-shaped forms the guard does not classify as a phrase: two words off
/// the list, glued words in two cases, words cut below four letters, and
/// hyphen-joined words with two off (me's residue forms, public BIP-39 words).
fn phrase_forms() -> [&'static str; 5] {
    [
        "abnadon abandon abandon abandon abandon abandn abandon abandon abandon abandon abandon about",
        "abandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabout",
        "AbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbout",
        "aba aba aba aba aba aba aba aba aba aba aba abo",
        "abandon-abandon-abandon-abandon-abandon-abandn-abandon-abandon-abandon-abandon-abndon-about",
    ]
}

#[test]
fn phrase_shaped_arguments_are_never_printed_back_in_any_slot() {
    let mut bad = Vec::new();
    let mut rows = 0;
    for t in phrase_forms() {
        bad.extend(bad_rows(t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 5 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The property, over tokens nothing classifies: letters, digits, spaces and
/// punctuation from a fixed xorshift stream (seed printed on failure), every
/// one of them in every slot.
#[test]
fn no_argument_ms_rejects_is_printed_back() {
    const SEED: u64 = 0x1208_c1a9_ec41;
    const ALPHABET: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789     .,_+:@%^";
    let mut x = SEED;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut bad = Vec::new();
    let mut rows = 0;
    for _ in 0..24 {
        let n = 12 + (next() % 40) as usize;
        let body: String = (0..n)
            .map(|_| ALPHABET[(next() % ALPHABET.len() as u64) as usize] as char)
            .collect();
        // `zq` first and `q` last: never a flag's dash, never edge whitespace.
        let t = format!("zq{}q", body.trim());
        bad.extend(bad_rows(&t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 24 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "seed {SEED:#x}: {} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|a| (*a).to_string()).collect()
}

const FOOTER: &str = "\nFor more information, try '--help'.\n";

/// MSE-W1..W3, exact: the kind, the position (`ms` is 0), the declared names,
/// clap's usage line and footer; a file named by its flag; a fixed reason kept.
/// A missing argument keeps clap's own text: it names only the grammar.
#[test]
fn an_error_names_the_position_or_the_flag_and_never_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let phrase = "aba aba aba aba aba aba aba aba aba aba aba abo";
    let rows: Vec<(Vec<String>, i32, String)> = vec![
        (
            args(&["zqhunter2abandon"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: ms <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&[phrase]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: ms <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["decod"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\n  tip: some similar subcommands exist: 'encode', 'decode'\n\nUsage: ms <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["derive", "--network", "zqhunter2"]),
            64,
            format!("error: invalid value for '--network <NETWORK>' at position 3 (not echoed)\n  [possible values: mainnet, testnet]\n\n  tip: a signet or regtest wallet uses testnet: its keys have the same form and paths\n{FOOTER}"),
        ),
        (
            args(&["encode", "--separator", phrase, "--hex", "-"]),
            64,
            format!("error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; expected `space` (or the literal \" \")\n{FOOTER}"),
        ),
        (
            args(&["hashlock", "--random", "--kind", "zqhunter2"]),
            64,
            format!("error: invalid value for '--kind <KIND>' at position 4 (not echoed): unknown hash kind: expected sha256, hash256, ripemd160 or hash160 (lowercase; case is rejected, never folded)\n{FOOTER}"),
        ),
        (
            args(&["decode", "--in", "zqhunter2.txt"]),
            32,
            "error: failed to read the --in file: No such file or directory (os error 2)\n".to_string(),
        ),
        (
            args(&["hashlock", "--random", "--no-engraving-card", "--out", "nodir/zqhunter2"]),
            32,
            "ms: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n".to_string(),
        ),
        (
            args(&["encode"]),
            64,
            format!("error: the following required arguments were not provided:\n  <--phrase <PHRASE>|--hex <HEX>|--in <FILE>>\n\nUsage: ms encode <--phrase <PHRASE>|--hex <HEX>|--in <FILE>>\n{FOOTER}"),
        ),
    ];
    for (a, rc, want) in rows {
        let r = run_in(dir.path(), &a);
        assert_eq!(r.rc, Some(rc), "ms {a:?}: {}", r.stderr);
        assert_eq!(r.stderr, want, "ms {a:?}");
    }
}

/// A position names the token clap rejected, not an earlier copy of its text
/// (reviewer fixdoc-ms-clapecho I1): `ms <verb> X X`, a repeated value.
#[test]
fn a_repeated_token_is_named_at_its_own_position() {
    let dir = tempfile::tempdir().unwrap();
    for (a, want) in [
        (&["vectors", "vectors"][..], "error: unexpected argument at position 2 (not echoed)\n"),
        (&["split", "--threshold", "2", "2"][..], "error: unexpected argument at position 4 (not echoed)\n"),
        (&["encode", "--separator", "space", "--hex", "-", "space"][..], "error: unexpected argument at position 6 (not echoed)\n"),
        (&["derive", "--network", "mainnet", "--account", "zz", "derive"][..], "error: invalid value for '--account <ACCOUNT>' at position 5 (not echoed): invalid digit found in string\n"),
        (&["help", "help", "help"][..], "error: unrecognized subcommand at position 3 (not echoed)\n"),
    ] {
        let r = run_in(dir.path(), &args(a));
        assert_eq!(r.rc, Some(64), "ms {a:?}: {}", r.stderr);
        let first = r.stderr.lines().next().unwrap_or("").to_string() + "\n";
        assert_eq!(first, want, "ms {a:?}");
    }
}
