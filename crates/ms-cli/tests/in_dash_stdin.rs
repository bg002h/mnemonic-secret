//! FIX_in_dash_stdin (§6j J1): `--in -` is the verb's own stdin channel.
//!
//! One test per row of `design/FIX_in_dash_stdin.rows.tsv`. Each R test runs
//! its O form (today's positional or `--ms1 -` / `--phrase -` / file form) in
//! the same test and asserts equal stdout, stderr and exit.

use assert_cmd::Command;
use std::process::Output;

const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

fn run_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .current_dir(dir)
        .args(args)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap()
}

fn run(args: &[&str], stdin: &str) -> Output {
    let d = tempfile::tempdir().unwrap();
    run_in(d.path(), args, stdin)
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn assert_same(r: &Output, o: &Output) {
    assert_eq!(code(r), code(o), "exit: R stderr {}", err(r));
    assert_eq!(r.stdout, o.stdout, "stdout");
    assert_eq!(err(r), err(o), "stderr");
}

fn line(s: &str) -> String {
    format!("{s}\n")
}

#[test]
fn in_dash_r1_decode_reads_stdin() {
    let r = run(&["decode", "--in", "-"], &line(MS1));
    let o = run(&["decode", "-"], &line(MS1));
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r2_inspect_reads_stdin() {
    let r = run(&["inspect", "--in", "-"], &line(MS1));
    let o = run(&["inspect", "-"], &line(MS1));
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r3_verify_reads_stdin() {
    let r = run(&["verify", "--in", "-"], &line(MS1));
    let o = run(&["verify", "-"], &line(MS1));
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r4_repair_reads_stdin() {
    let r = run(&["repair", "--in", "-"], &line(MS1));
    let o = run(&["repair", "--ms1", "-"], &line(MS1));
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r5_derive_reads_stdin() {
    let r = run(&["derive", "--in", "-", "--network", "testnet"], &line(MS1));
    let o = run(&["derive", "-", "--network", "testnet"], &line(MS1));
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r6_hashlock_reads_stdin() {
    let r = run(&["hashlock", "--in", "-"], &line(MS1));
    let o = run(&["hashlock", "-"], &line(MS1));
    assert_eq!(code(&o), 2);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r7_encode_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("p.txt"), line(PHRASE)).unwrap();
    let r = run_in(d.path(), &["encode", "--in", "-"], &line(PHRASE));
    let o = run_in(d.path(), &["encode", "--in", "p.txt"], "");
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

#[test]
fn in_dash_r8_split_reads_stdin() {
    let r = run(&["split", "--in", "-", "-k", "2", "-n", "3"], &line(PHRASE));
    assert_eq!(code(&r), 0, "{}", err(&r));
    let out = String::from_utf8_lossy(&r.stdout);
    assert_eq!(out.lines().count(), 3, "{out}");
}

fn two_shares() -> String {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("p.txt"), line(PHRASE)).unwrap();
    let s = run_in(
        d.path(),
        &["split", "--in", "p.txt", "-k", "2", "-n", "3"],
        "",
    );
    assert_eq!(code(&s), 0, "{}", err(&s));
    let out = String::from_utf8_lossy(&s.stdout).into_owned();
    out.lines().take(2).map(line).collect()
}

#[test]
fn in_dash_r9_combine_reads_stdin() {
    let shares = two_shares();
    let r = run(&["combine", "--in", "-"], &shares);
    let o = run(&["combine", "-"], &shares);
    assert_eq!(code(&o), 0);
    assert_same(&r, &o);
}

const DERIVE_TWO_STDIN: &str =
    "error: cannot read both the entropy source and --passphrase from stdin (one stdin per invocation)";

#[test]
fn in_dash_r10_derive_passphrase_stdin_refused() {
    let r = run(
        &[
            "derive",
            "--in",
            "-",
            "--passphrase-stdin",
            "--network",
            "testnet",
        ],
        &line(MS1),
    );
    let o = run(
        &["derive", "-", "--passphrase-stdin", "--network", "testnet"],
        &line(MS1),
    );
    assert_eq!(code(&o), 64);
    assert!(err(&o).contains(DERIVE_TWO_STDIN), "{}", err(&o));
    assert_same(&r, &o);
}

#[test]
fn in_dash_r11_derive_passphrase_dash_refused() {
    let r = run(
        &[
            "derive",
            "--in",
            "-",
            "--passphrase",
            "-",
            "--network",
            "testnet",
        ],
        &line(MS1),
    );
    assert_eq!(code(&r), 64, "{}", err(&r));
    assert!(err(&r).contains(DERIVE_TWO_STDIN), "{}", err(&r));
    assert!(r.stdout.is_empty());
}

#[test]
fn in_dash_r12_verify_phrase_dash_refused() {
    let r = run(&["verify", "--in", "-", "--phrase", "-"], &line(MS1));
    let o = run(&["verify", "-", "--phrase", "-"], &line(MS1));
    assert_eq!(code(&o), 64);
    assert!(err(&o).contains("cannot read both ms1 and --phrase from stdin"));
    assert_same(&r, &o);
}

#[test]
fn in_dash_r13_empty_stdin_text() {
    let r = run(&["decode", "--in", "-"], "");
    let o = run(&["decode", "-"], "");
    assert_eq!(code(&o), 2);
    assert!(err(&o).contains("error: the input is empty (stdin)"));
    assert_same(&r, &o);
}

#[test]
fn in_dash_r14_dot_slash_dash_is_a_file() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("-"), line(MS1)).unwrap();
    let r = run_in(d.path(), &["decode", "--in", "./-"], "");
    assert_eq!(code(&r), 0, "{}", err(&r));
    assert!(
        String::from_utf8_lossy(&r.stdout).contains("entropy: 00000000000000000000000000000000")
    );
}

#[test]
fn in_dash_r15_combine_empty_stdin_text() {
    let r = run(&["combine", "--in", "-"], "");
    let o = run(&["combine", "-"], "");
    assert_eq!(code(&o), 2);
    assert!(err(&o).contains(
        "error: the input is empty: expected at least one share (positional or via stdin with '-')"
    ));
    assert_same(&r, &o);
}

#[test]
fn in_dash_r16_encode_bad_phrase_no_note() {
    let bad = "0000000000000000000000000000000000";
    let r = run(&["encode", "--in", "-"], &line(bad));
    let o = run(&["encode", "--phrase", "-"], &line(bad));
    assert_eq!(code(&o), 2);
    assert!(
        !err(&r).contains("note: --in reads a PHRASE"),
        "{}",
        err(&r)
    );
    assert_same(&r, &o);
}

const NO_VALUE: &str = "a value is required for '--in <FILE>'";

#[test]
fn in_dash_r17_override_placeholder_never_binds_to_in() {
    let r = run(
        &["encode", "--in", "--allow-argv-secret", PHRASE],
        &line("legal winner thank year wave sausage worth useful legal winner thank yellow"),
    );
    assert_eq!(code(&r), 64, "{}", err(&r));
    assert!(err(&r).contains(NO_VALUE), "{}", err(&r));
    assert!(r.stdout.is_empty());
}

#[test]
fn in_dash_r18_decode_override_placeholder_refused() {
    let r = run(&["decode", "--in", "--allow-argv-secret", MS1], "");
    assert_eq!(code(&r), 64, "{}", err(&r));
    assert!(err(&r).contains(NO_VALUE), "{}", err(&r));
    assert!(r.stdout.is_empty());
}
