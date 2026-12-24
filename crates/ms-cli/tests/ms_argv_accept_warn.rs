//! **An ms1 string or share on argv is accepted with a warning** (Brian
//! 2026-11-29, Batch 5 and 5b(3); `design/FIX_ms_argv_1130.md` sections 2 and 4).
//!
//! One `#[test]` per row of the FIX document's section 4 (the 24 RED rows, the
//! five control rows, and the six `--in`/`--out` note rows of "Q4 rows"), named
//! exactly as the row. `S` is the public BIP-93 card of 16 zero bytes; `A` and
//! `B` are two shares of a fresh 2-of-3 split of the same bytes, made at run time.
//! Every row runs the built `ms` with stdin at `/dev/null` (or a pipe whose write
//! tolerates a closed child), in a temp working directory.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const S: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const ZERO_HEX: &str = "00000000000000000000000000000000";
const PHRASE12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn run_in(dir: &Path, args: &[&str], stdin: Option<&str>) -> Run {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ms"));
    c.args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match stdin {
        None => c.stdin(Stdio::null()),
        Some(_) => c.stdin(Stdio::piped()),
    };
    let mut child = c.spawn().unwrap();
    if let Some(text) = stdin {
        let mut si = child.stdin.take().unwrap();
        // The child may exit (a refusal, a clap error) before it reads.
        let _ = si.write_all(text.as_bytes());
    }
    let o = child.wait_with_output().unwrap();
    Run {
        code: o.status.code().unwrap(),
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn run(args: &[&str]) -> Run {
    let d = tempfile::tempdir().unwrap();
    run_in(d.path(), args, None)
}

/// `W(n, L)`: the taken warning line.
fn w(n: usize, l: usize) -> String {
    format!(
        "warning: argument {n} ({l} characters) looks like a secret (an ms1 share); it is now \
         in your shell history. It was taken as ms1 input.\n"
    )
}

/// `Wn(n, L)`: the not-taken warning line.
fn wn(n: usize, l: usize) -> String {
    format!(
        "warning: argument {n} ({l} characters) looks like a secret (an ms1 share); it is now \
         in your shell history. It was not taken as ms1 input; the channel below names what \
         reads it.\n"
    )
}

const BROAD: &str = "            (The first word of this invocation is not one of `ms`'s own subcommands, so the pattern above is the bare `ms` and matches BROADLY -- it will remove unrelated lines that merely contain it. That is the deliberate direction to err in: over-matching costs you history lines, under-matching leaves the material on disk behind a `sed` that exited 0.)\n";

/// `CH(..)`: the header, the channel lines, an empty line, the purge block.
fn ch(surface: &str, lines: &[String], broad: bool) -> String {
    let mut s = String::from("  Use a private channel next time:\n");
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.push('\n');
    s.push_str("      ");
    s.push_str(&mnemonic_io_lib::remedy::history_purge_block(surface));
    s.push('\n');
    if broad {
        s.push_str(BROAD);
    }
    s
}

fn reader_lines(verb: &str) -> Vec<String> {
    vec![
        format!("        ms {verb} --in FILE      # read the ms1 from a file"),
        format!("        ms {verb} -              # or pipe it on stdin"),
    ]
}

fn ch_reader(verb: &str) -> String {
    ch(&format!("ms {verb}"), &reader_lines(verb), false)
}

fn ch_repair() -> String {
    ch(
        "ms repair",
        &[
            "        ms repair --in FILE      # read the ms1 from a file".to_string(),
            "        ms repair --ms1 -        # or pipe it on stdin".to_string(),
        ],
        false,
    )
}

fn ch_none(verb: &str) -> String {
    ch(
        &format!("ms {verb}"),
        &[format!(
            "        none on `ms {verb}`, which takes no ms1 card; `ms inspect -` and `ms decode -` read one from stdin"
        )],
        false,
    )
}

fn ch_no_verb() -> String {
    ch(
        "ms",
        &["        `ms inspect -` or `ms decode -` (stdin)".to_string()],
        true,
    )
}

const PRIVATE_WARN0: &str =
    "warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...')\n";
const PRIVATE_WARN: &str = "warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only\n";
const DECODE_NOTE: &str = "note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.\n";
const DECODE_STDOUT: &str = "entropy: 00000000000000000000000000000000\nphrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about\nlanguage: english (12 words, default — verify against your records)\n";

fn assert_no_value(r: &Run, values: &[&str]) {
    for v in values {
        assert!(!r.err.contains(v), "stderr echoes {v}:\n{}", r.err);
        assert!(!r.out.contains(v), "stdout echoes {v}:\n{}", r.out);
    }
}

/// Two shares of a fresh 2-of-3 split of the zero entropy (display separators removed).
fn two_shares() -> (String, String) {
    let r = run_in(
        tempfile::tempdir().unwrap().path(),
        &["split", "-k", "2", "-n", "3", "--hex", "-"],
        Some(ZERO_HEX),
    );
    assert_eq!(r.code, 0, "{}", r.err);
    let v: Vec<String> = r
        .out
        .lines()
        .map(|l| l.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .collect();
    (v[0].clone(), v[1].clone())
}

fn clap_text(args: &[&str]) -> String {
    let r = run(args);
    r.err
}

// ---------------------------------------------------------------- RED rows

#[test]
fn argv_ms1_decode_accepted_warned() {
    let r = run(&["decode", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(
        r.err,
        format!(
            "{}{}{DECODE_NOTE}{PRIVATE_WARN}",
            w(2, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_inspect_accepted_warned() {
    let r = run(&["inspect", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.starts_with("OK: would decode v0.1"), "{}", r.out);
    assert!(r.out.contains("checksum_valid: true"), "{}", r.out);
    assert_eq!(
        r.err,
        format!("{}{}{PRIVATE_WARN0}", w(2, 50), ch_reader("inspect"))
    );
    assert!(!r.err.contains(S));
}

#[test]
fn argv_ms1_verify_accepted_warned() {
    let r = run(&["verify", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, "OK: valid v0.1 entr (12 words, 50 chars)\n");
    assert_eq!(r.err, format!("{}{}", w(2, 50), ch_reader("verify")));
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_derive_accepted_warned() {
    let r = run(&["derive", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.contains("master_fingerprint:  73c5da0a"), "{}", r.out);
    assert_eq!(
        r.err,
        format!(
            "{}{}note: --language defaulted to english; the master fingerprint and xpub depend on the wordlist language (record it alongside the backup)\nnote: stdout is watch-only — public keys only, cannot spend\n",
            w(2, 50),
            ch_reader("derive")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_hashlock_taken_verb_answers() {
    let r = run(&["hashlock", S]);
    assert_eq!(r.code, 2, "{}", r.err);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        format!(
            "{}{}error: that is a seed backup, not a hashlock preimage; a preimage plate reads ms10hash... (32 bytes, 64 hex characters)\n",
            w(2, 50),
            ch_reader("hashlock")
        )
    );
}

#[test]
fn argv_ms1_combine_one_warning_per_share() {
    let (a, b) = two_shares();
    let r = run(&["combine", &a, &b]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(
        r.out
            .starts_with(&format!("entropy: {ZERO_HEX}\nphrase: {PHRASE12}\n")),
        "{}",
        r.out
    );
    assert!(r.out.contains("kind: entr\n"), "{}", r.out);
    let head = format!("{}{}{}", w(2, 50), w(3, 50), ch_reader("combine"));
    assert!(r.err.starts_with(&head), "{}", r.err);
    let tail = &r.err[head.len()..];
    assert!(tail.starts_with("note: "), "{tail}");
    assert!(tail.ends_with(PRIVATE_WARN), "{tail}");
    assert_eq!(r.err.matches("warning: argument").count(), 2);
    assert_eq!(r.err.matches("TO PURGE WHAT ALREADY LEAKED").count(), 1);
    assert_no_value(&r, &[&a, &b]);
}

#[test]
fn argv_ms1_repair_flag_space_accepted_warned() {
    let r = run(&["repair", "--ms1", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, format!("{S}\n"));
    assert_eq!(r.err, format!("{}{}{PRIVATE_WARN}", w(3, 50), ch_repair()));
    assert!(!r.err.contains(S));
}

#[test]
fn argv_ms1_repair_flag_equals_accepted_warned() {
    let tok = format!("--ms1={S}");
    let r = run(&["repair", &tok]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, format!("{S}\n"));
    assert_eq!(r.err, format!("{}{}{PRIVATE_WARN}", w(2, 56), ch_repair()));
    assert!(!r.err.contains(S));
}

#[test]
fn argv_ms1_grouped_spelling_accepted_warned() {
    let grouped = "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f";
    let r = run(&["decode", grouped]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(
        r.err,
        format!(
            "{}{}{DECODE_NOTE}{PRIVATE_WARN}",
            w(2, 59),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
    for g in grouped.split_whitespace().skip(1) {
        assert!(
            !r.err.contains(g),
            "stderr echoes the group {g}:\n{}",
            r.err
        );
        assert!(!r.out.contains(g), "stdout echoes the group {g}");
    }
}

#[test]
fn argv_ms1_uppercase_spelling_accepted_warned() {
    let upper = S.to_ascii_uppercase();
    let r = run(&["decode", &upper]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(
        r.err,
        format!(
            "{}{}{DECODE_NOTE}{PRIVATE_WARN}",
            w(2, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[&upper, S]);
}

#[test]
fn argv_ms1_after_dashdash_accepted_warned() {
    let r = run(&["decode", "--", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(
        r.err,
        format!(
            "{}{}{DECODE_NOTE}{PRIVATE_WARN}",
            w(3, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_override_now_warned() {
    let r = run(&["decode", "--allow-argv-secret", S]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(
        r.err,
        format!(
            "{}{}{DECODE_NOTE}{PRIVATE_WARN}",
            w(3, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_encode_not_taken() {
    let r = run(&["encode", S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        format!(
            "{}{}error: unexpected argument (not echoed)\n\nUsage: ms encode [OPTIONS] <--phrase <PHRASE>|--hex <HEX>|--in <FILE>>\n\nFor more information, try '--help'.\n",
            wn(2, 50),
            ch_none("encode")
        )
    );
}

#[test]
fn argv_ms1_second_positional_not_taken() {
    let r = run(&["decode", S, S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        format!(
            "{}{}{}error: unexpected argument (not echoed)\n\nUsage: ms decode [OPTIONS] [MS1]\n\nFor more information, try '--help'.\n",
            wn(2, 50),
            wn(3, 50),
            ch_reader("decode")
        )
    );
}

#[test]
fn argv_ms1_repair_positional_not_taken() {
    let r = run(&["repair", S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(
        r.err,
        format!(
            "{}{}error: unexpected argument (not echoed)\n\nUsage: ms repair [OPTIONS] <--ms1 <MS1>|--in <FILE>>\n\nFor more information, try '--help'.\n",
            wn(2, 50),
            ch_repair()
        )
    );
}

#[test]
fn argv_ms1_vectors_not_taken() {
    let r = run(&["vectors", S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(
        r.err,
        format!(
            "{}{}error: unexpected argument (not echoed)\n\nUsage: ms vectors [OPTIONS]\n\nFor more information, try '--help'.\n",
            wn(2, 50),
            ch_none("vectors")
        )
    );
}

#[test]
fn argv_ms1_flag_value_not_taken() {
    let r = run(&["derive", "--account", S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(
        r.err,
        format!(
            "{}{}error: invalid value for '--account <ACCOUNT>' (not echoed): invalid digit found in string\n\nFor more information, try '--help'.\n",
            wn(3, 50),
            ch_reader("derive")
        )
    );
}

#[test]
fn argv_ms1_help_not_taken() {
    let r = run(&["decode", S, "--help"]);
    let help = run(&["decode", "--help"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, help.out);
    assert_eq!(r.err, format!("{}{}", wn(2, 50), ch_reader("decode")));
}

#[test]
fn argv_ms1_no_verb_not_taken() {
    let r = run(&[S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(r.out, "");
    // MSE-W1: the guard substituted, so no position is given.
    let clap = "error: unrecognized subcommand (not echoed)\n\n  tip: a similar subcommand exists: 'gui-schema'\n\nUsage: ms <COMMAND>\n\nFor more information, try '--help'.\n";
    assert_eq!(r.err, format!("{}{}{clap}", wn(1, 50), ch_no_verb()));
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_mistyped_verb_not_taken() {
    let r = run(&["encoed", S]);
    assert_eq!(r.code, 64, "{}", r.err);
    assert_eq!(r.out, "");
    // MSE-W1: the guard substituted, so no position is given; the tip
    // names declared verbs only.
    let clap = clap_text(&["encoed", "-"]);
    assert!(
        clap.starts_with("error: unrecognized subcommand at position 1 (not echoed)"),
        "{clap}"
    );
    let clap = clap.replacen(" at position 1 (not echoed)", " (not echoed)", 1);
    assert_eq!(r.err, format!("{}{}{clap}", wn(2, 50), ch_no_verb()));
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_in_value_not_taken() {
    let r = run(&["decode", "--in", S]);
    assert_eq!(r.code, 32, "{}", r.err);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        format!(
            "{}{}error: failed to read the --in value (argument 3, 50 characters): No such file or directory (os error 2)\n",
            wn(3, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_in_value_override_no_echo() {
    let r = run(&["decode", "--allow-argv-secret", "--in", S]);
    assert_eq!(r.code, 32, "{}", r.err);
    assert_eq!(r.out, "");
    assert_eq!(
        r.err,
        format!(
            "{}{}error: failed to read the --in value (argument 4, 50 characters): No such file or directory (os error 2)\n",
            wn(4, 50),
            ch_reader("decode")
        )
    );
    assert_no_value(&r, &[S]);
}

#[test]
fn argv_ms1_out_value_used_as_path() {
    let d = tempfile::tempdir().unwrap();
    let r = run_in(
        d.path(),
        &["encode", "--hex", "-", "--out", S],
        Some(ZERO_HEX),
    );
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(
        r.err
            .starts_with(&format!("{}{}", wn(5, 50), ch_none("encode"))),
        "{}",
        r.err
    );
    assert!(!r.err.contains(S), "{}", r.err);
    assert!(!r.out.contains(S), "{}", r.out);
    let p = d.path().join(S);
    assert!(p.is_file(), "the --out value is used as the path");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn argv_ms1_with_refused_phrase() {
    let r = run(&["verify", S, "--phrase", PHRASE12]);
    assert_eq!(r.code, 8, "{}", r.err);
    assert_eq!(r.out, "");
    let head = format!(
        "{}  Use a private channel next time:\n        ms verify --in FILE      # read the ms1 from a file\n        ms verify -              # or pipe it on stdin\n\nms: argument 4 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.\n",
        wn(2, 50)
    );
    assert!(r.err.starts_with(&head), "{}", r.err);
    assert_eq!(r.err.matches("warning: argument").count(), 1);
    assert_eq!(r.err.matches("TO PURGE WHAT ALREADY LEAKED").count(), 1);
    assert_no_value(&r, &[S]);
}

// ------------------------------------------------------------ control rows

#[test]
fn argv_ms1_c1_phrase_flag_keeps_refusal() {
    let r = run(&["encode", "--phrase", S]);
    assert_eq!(r.code, 8);
    assert_eq!(r.out, "");
    assert!(
        r.err.starts_with(
            "ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.\n"
        ),
        "{}",
        r.err
    );
    assert!(!r.err.contains("warning: argument"));
}

#[test]
fn argv_ms1_c2_short_ms1_flag_value_keeps_refusal() {
    let r = run(&["repair", "--ms1", "ms1qqqqqqqq"]);
    assert_eq!(r.code, 8);
    assert!(
        r.err.starts_with(
            "ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is an ms1 string.\n"
        ),
        "{}",
        r.err
    );
    assert!(!r.err.contains("warning: argument"));
}

#[test]
fn argv_ms1_c3_hrp_filename_not_warned() {
    let r = run(&["decode", "ms1-2026-08-23-backup.txt"]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err,
        "error: string length 21 not in allowed lengths [50, 51, 56, 58, 62, 64, 69, 70, 75, 77]\n"
    );
}

#[test]
fn argv_ms1_c4_stdin_line_not_warned() {
    let d = tempfile::tempdir().unwrap();
    let r = run_in(d.path(), &["decode", "-"], Some(&format!("{S}\n")));
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(r.out, DECODE_STDOUT);
    assert_eq!(r.err, format!("{DECODE_NOTE}{PRIVATE_WARN}"));
}

#[test]
fn argv_ms1_c5_quoted_phrase_still_refused() {
    let r = run(&["encode", PHRASE12]);
    assert_eq!(r.code, 8);
    assert!(
        r.err.starts_with(
            "ms: argument 2 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.\n"
        ),
        "{}",
        r.err
    );
}

// ------------------------------------------------- Q4: the --in/--out note

const NOTE1: &str = "note: --in reads a PHRASE and never sniffs the file's contents. If ";

/// cwd holds files `S` and `hex.txt`, both with the zero entropy in hex.
fn q4_dir() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join(S), ZERO_HEX).unwrap();
    std::fs::write(d.path().join("hex.txt"), ZERO_HEX).unwrap();
    d
}

const WORD_COUNT_ERR: &str = "error: BIP-39 word count 1 invalid (must be 12, 15, 18, 21, or 24)\n";

fn q4_check(r: &Run, tail1: &str, line2: &str, values: &[&str]) {
    assert_eq!(r.code, 2, "{}", r.err);
    let want = format!("{NOTE1}{tail1}\n          {line2}\n");
    assert!(r.err.contains(&want), "want:\n{want}\ngot:\n{}", r.err);
    assert!(r.err.ends_with(WORD_COUNT_ERR), "{}", r.err);
    for v in values {
        assert!(!r.err.contains(v), "stderr echoes {v}:\n{}", r.err);
        assert!(!r.out.contains(v), "stdout echoes {v}");
    }
}

#[test]
fn argv_ms1_in_value_hex_note_placeholder() {
    let d = q4_dir();
    let r = run_in(d.path(), &["encode", "--in", S], None);
    q4_check(
        &r,
        "the --in value (argument 3, 50 characters) holds hex entropy, use the hex channel:",
        "ms encode --hex - < FILE",
        &[S],
    );
    assert!(
        r.err
            .starts_with(&format!("{}{}", wn(3, 50), ch_none("encode"))),
        "{}",
        r.err
    );
}

#[test]
fn argv_ms1_in_value_hex_note_override() {
    let d = q4_dir();
    let r = run_in(
        d.path(),
        &["encode", "--allow-argv-secret", "--in", S],
        None,
    );
    q4_check(
        &r,
        "the --in value (argument 4, 50 characters) holds hex entropy, use the hex channel:",
        "ms encode --hex - < FILE",
        &[S],
    );
}

#[test]
fn argv_ms1_in_equals_hex_note_placeholder() {
    let d = q4_dir();
    let tok = format!("--in={S}");
    let r = run_in(d.path(), &["encode", "--allow-argv-secret", &tok], None);
    q4_check(
        &r,
        "the --in value (argument 3, 55 characters) holds hex entropy, use the hex channel:",
        "ms encode --hex - < FILE",
        &[S],
    );
}

#[test]
fn argv_ms1_out_value_hex_note_placeholder() {
    let d = q4_dir();
    let sx = format!("{S}x");
    let r = run_in(
        d.path(),
        &[
            "encode",
            "--allow-argv-secret",
            "--in",
            "hex.txt",
            "--out",
            &sx,
        ],
        None,
    );
    q4_check(
        &r,
        "the --in file holds hex entropy, use the hex channel:",
        "ms encode --out=OUT --hex - < 'hex.txt'",
        &[&sx, S],
    );
}

#[test]
fn argv_ms1_split_in_and_out_hex_note_placeholders() {
    let d = q4_dir();
    let sx = format!("{S}x");
    let r = run_in(
        d.path(),
        &[
            "split",
            "-k",
            "2",
            "-n",
            "3",
            "--allow-argv-secret",
            "--in",
            S,
            "--out",
            &sx,
        ],
        None,
    );
    q4_check(
        &r,
        "the --in value (argument 8, 50 characters) holds hex entropy, use the hex channel:",
        "ms split -k 2 -n 3 --out=OUT --hex - < FILE",
        &[&sx, S],
    );
}

#[test]
fn ctl_plain_paths_keep_quoted_form() {
    let d = q4_dir();
    let r = run_in(
        d.path(),
        &["encode", "--in", "hex.txt", "--out", "out.card"],
        None,
    );
    q4_check(
        &r,
        "the --in file holds hex entropy, use the hex channel:",
        "ms encode --out='out.card' --hex - < 'hex.txt'",
        &[],
    );
}

/// rv-ms53-hashlock-out-echo-unpinned (architect-secret-rest-1208 Q9): an ms1-shaped
/// `--out` value on `hashlock` is used as the path and named by position on BOTH
/// card lines that mention it (hashlock.rs line1 and the `preimage (ms1):` line),
/// in every arm that has an `--out`; the value is printed nowhere.
fn hashlock_out_row(args: &[&str], stdin: Option<&str>, n: usize, line1: &str, ms1_line: &str) {
    let d = tempfile::tempdir().unwrap();
    let r = run_in(d.path(), args, stdin);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.err.starts_with(&wn(n, 50)), "{}", r.err);
    let named = format!("the --out value (argument {n}, 50 characters)");
    assert!(
        r.err
            .contains(&format!("{}\n", line1.replace("{P}", &named))),
        "{}",
        r.err
    );
    assert!(
        r.err.contains(&format!(
            "preimage (ms1):  {}\n",
            ms1_line.replace("{P}", &named)
        )),
        "{}",
        r.err
    );
    assert_no_value(&r, &[S, &S[..10]]);
    assert!(
        d.path().join(S).is_file(),
        "the --out value is used as the path"
    );
}

const H32: &str = "0000000000000000000000000000000000000000000000000000000000000000\n";

#[test]
fn argv_ms1_hashlock_out_value_named_text() {
    hashlock_out_row(
        &["hashlock", "--hex", "-", "--kind", "sha256", "--out", S],
        Some(H32),
        7,
        "THE PREIMAGE -- the secret -- is in {P}, not on this card. stdout carries only the public digest.",
        "written to {P}",
    );
}

#[test]
fn argv_ms1_hashlock_out_value_named_json() {
    hashlock_out_row(
        &[
            "hashlock", "--hex", "-", "--kind", "sha256", "--out", S, "--json",
        ],
        Some(H32),
        7,
        "THE PREIMAGE -- the secret -- is in {P}, not on this card. The JSON on stdout carries only public fields.",
        "written to {P}",
    );
}

#[test]
fn argv_ms1_hashlock_out_value_named_random() {
    hashlock_out_row(
        &["hashlock", "--random", "--kind", "sha256", "--out", S],
        None,
        6,
        "THE PREIMAGE -- the secret -- is in {P}, not on this card. stdout carries only the public digest.",
        "written to {P}",
    );
}

#[test]
fn argv_ms1_hashlock_out_value_named_phrase_record() {
    hashlock_out_row(
        &["hashlock", "--hashlock-phrase-stdin", "--kind", "sha256", "--emit-record", "--out", S],
        Some("orchid tunnel marble seven\n"),
        7,
        "THE PREIMAGE -- the secret -- is in {P}. THIS CARD CARRIES THE PHRASE RECORD -- also secret. stdout carries only the public digest.",
        "written to {P}",
    );
}

#[test]
fn argv_ms1_hashlock_out_value_named_exists() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join(S), "old\n").unwrap();
    let r = run_in(
        d.path(),
        &["hashlock", "--random", "--kind", "sha256", "--out", S],
        None,
    );
    assert_eq!(r.code, 8, "{}", r.err);
    assert!(r.err.starts_with(&wn(6, 50)), "{}", r.err);
    assert!(
        r.err.ends_with(
            "error: the --out value (argument 6, 50 characters) already exists; a --random preimage will not overwrite it (choose another file, or move the old one first)\n"
        ),
        "{}",
        r.err
    );
    assert_no_value(&r, &[S, &S[..10]]);
    assert_eq!(std::fs::read_to_string(d.path().join(S)).unwrap(), "old\n");
}

#[test]
fn argv_ms1_hashlock_out_value_named_stdout_alias() {
    let d = tempfile::tempdir().unwrap();
    let f = std::fs::File::create(d.path().join(S)).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_ms"));
    c.args(["hashlock", "--random", "--kind", "sha256", "--out", S])
        .current_dir(d.path())
        .stdin(Stdio::null())
        .stdout(f)
        .stderr(Stdio::piped());
    let o = c.output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert_eq!(o.status.code(), Some(8), "{err}");
    assert!(err.starts_with(&wn(6, 50)), "{err}");
    assert!(
        err.contains("error: the --out value (argument 6, 50 characters) and standard output are the same file"),
        "{err}"
    );
    assert!(!err.contains(&S[..10]), "stderr echoes S:\n{err}");
    assert_eq!(std::fs::read_to_string(d.path().join(S)).unwrap(), "");
}

/// This case needs an unprivileged user. Root bypasses directory permissions.
#[test]
fn argv_ms1_hashlock_out_value_named_write_failure() {
    if unsafe { libc::geteuid() } == 0 {
        // Written past the test capture, so a root run shows it.
        let _ = std::io::Write::write_all(
            &mut std::io::stderr(),
            b"skipped: root can write in a mode 0500 directory\n",
        );
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let ro = d.path().join("ro");
    std::fs::create_dir(&ro).unwrap();
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o500)).unwrap();
    let r = run_in(
        &ro,
        &["hashlock", "--hex", "-", "--kind", "sha256", "--out", S],
        Some(H32),
    );
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(r.code, 32, "{}", r.err);
    assert!(r.err.starts_with(&wn(7, 50)), "{}", r.err);
    assert!(
        r.err.ends_with(
            "ms: cannot write the output: the --out value (argument 7, 50 characters): Permission denied (os error 13). Nothing was written.\n"
        ),
        "{}",
        r.err
    );
    assert_no_value(&r, &[S, &S[..10]]);
}
