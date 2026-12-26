//! Daybreak ms-1 P6: `ms decode --out FILE` and `ms combine --out FILE` with `--replace`
//! (spec 1.1 DP5, BRIAN-4; TRACE rows T12-T26, T50, T53-T57; plan rows P6-01 .. P6-23).
//!
//! Notation: `<C>` is the zero card, `<PH>` the twelve-word zero phrase, `<PL>` the zero preimage
//! plate. A file named `f` is the `--out` file; `c.ms1` holds `<C>`; `s.txt` holds two shares of a
//! 2-of-3 Entr split of `<PH>`.

use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output, Stdio};

const MS: &str = env!("CARGO_BIN_EXE_ms");
const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const PLATE_ZERO: &str =
    "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";
const PH: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const ZERO_HEX32: &str = "00000000000000000000000000000000";
const ZERO_HEX64: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const LANG_LINE: &str =
    "language: english (12 words, default \u{2014} verify against your records)\n";
const D6: &str = "error: the --out file and the --in file are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.\n";
const D6_STDIN: &str = "error: the --out file and standard input are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.\n";
const ALIAS: &str = "the --out file and standard output are the same file (the same path, a symlink or a hard link), so what ms prints on stdout would go into the file it writes.";
const DP2_EMIT_RECORD: &str = "error: --emit-record has nowhere to print the `phrase:` record under --no-engraving-card: with --out FILE the record goes on the card, because FILE holds only the preimage and stdout carries only public output. Drop --no-engraving-card to get it on the card.\n";
const NEED_OUT: &str = "error: --replace requires --out FILE\n";
const WARN: &str = "warning: stdout carries private key material";

fn exists_text(verb: &str) -> String {
    format!("error: the --out file already exists; ms {verb} will not overwrite it (choose another file, or add --replace to overwrite it)\n")
}

fn out_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
fn mode_of(p: &std::path::Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}
fn read(d: &std::path::Path, f: &str) -> String {
    std::fs::read_to_string(d.join(f)).unwrap()
}

/// Run `ms <args>` in `dir` with `stdin` text; stdout and stderr are pipes.
fn ms_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> Output {
    use std::io::Write;
    let mut child = Command::new(MS)
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut sin = child.stdin.take().unwrap();
    let _ = sin.write_all(stdin.as_bytes());
    drop(sin);
    child.wait_with_output().unwrap()
}

/// Run a shell `script` in `dir` with `$MS` the binary (for redirects: `< f`, `> f`).
fn sh(dir: &std::path::Path, script: &str) -> Output {
    Command::new("bash")
        .current_dir(dir)
        .args(["-c", script])
        .env("MS", MS)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// A fresh directory holding `c.ms1` (`<C>`) and `s.txt` (two shares of a 2-of-3 Entr split of `<PH>`).
fn fixture() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("c.ms1"), format!("{ZERO_CARD}\n")).unwrap();
    let o = ms_in(
        d.path(),
        &["split", "--phrase", "-", "-k", "2", "-n", "3", "--json"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let shares: Vec<&str> = v["shares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    std::fs::write(
        d.path().join("s.txt"),
        format!("{}\n{}\n", shares[0], shares[1]),
    )
    .unwrap();
    d
}

/// T12, plan row P6-01. Mutants: stdout still carries the phrase; the advisory fires.
#[test]
fn do1_text_out_writes_the_phrase_and_keeps_the_language_line() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["decode", "--out", "f"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), LANG_LINE);
    assert_eq!(read(d.path(), "f"), format!("{PH}\n"));
    assert_eq!(mode_of(&d.path().join("f")), 0o600);
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
}

/// T13, plan row P6-02. Mutant: `phrase` or `entropy_hex` left in the JSON.
#[test]
fn do2_json_out_prints_public_fields_only() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["decode", "--out", "f", "--json"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"language\":\"english\",\"word_count\":12,\"language_defaulted\":true}\n"
    );
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f"), format!("{PH}\n"));
    assert_eq!(mode_of(&d.path().join("f")), 0o600);
}

/// T14, plan row P6-03. Mutant: the file truncated before the check.
#[test]
fn do3_out_is_the_in_file() {
    let d = fixture();
    let o = ms_in(d.path(), &["decode", "--in", "c.ms1", "--out", "c.ms1"], "");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6);
    assert_eq!(read(d.path(), "c.ms1"), format!("{ZERO_CARD}\n"));
}

/// T15, plan row P6-04 and its plan leg. Mutants: the `--in` text printed for stdin; stdin not
/// compared; stdin compared on decode only.
#[test]
fn do4_out_is_stdin() {
    let d = fixture();
    let o = sh(d.path(), "$MS decode --out c.ms1 < c.ms1");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6_STDIN);
    assert_eq!(read(d.path(), "c.ms1"), format!("{ZERO_CARD}\n"));
    // Plan leg: combine, stdin and FILE one file.
    let o = sh(d.path(), "$MS combine - --out s.txt < s.txt");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6_STDIN);
    assert!(read(d.path(), "s.txt").starts_with("ms12"));
}

/// T16, plan row P6-05. Mutant: the alias refusal skipped.
#[test]
fn do5_out_is_stdout() {
    let d = fixture();
    let o = sh(d.path(), "$MS decode --out f < c.ms1 > f");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert!(err_s(&o).starts_with("error: "), "{}", err_s(&o));
    assert!(err_s(&o).contains(ALIAS), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f"), "");
}

/// T17, plan row P6-06. Mutant: A2's R3a overwrite kept.
#[test]
fn do6_existing_out_is_refused_without_replace() {
    let d = fixture();
    std::fs::write(d.path().join("f"), "old").unwrap();
    let o = ms_in(
        d.path(),
        &["decode", "--out", "f"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), exists_text("decode"));
    assert_eq!(read(d.path(), "f"), "old");

    let o = ms_in(
        d.path(),
        &["decode", "--out", "f", "--json"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused", "{v}");
    let want = exists_text("decode");
    assert_eq!(
        v["error"]["message"].as_str().unwrap(),
        want.strip_prefix("error: ").unwrap().trim_end()
    );
    assert_eq!(read(d.path(), "f"), "old");
}

/// T18, plan row P6-07. Mutant: the `preimage:` line stays on stdout.
#[test]
fn do7_preimage_card_out_holds_its_hex() {
    let d = fixture();
    let plain = ms_in(d.path(), &["decode"], &format!("{PLATE_ZERO}\n"));
    assert_eq!(plain.status.code(), Some(0), "{}", err_s(&plain));
    let mut want = String::new();
    for l in out_s(&plain)
        .lines()
        .filter(|l| !l.starts_with("preimage:"))
    {
        want.push_str(l);
        want.push('\n');
    }
    assert_eq!(want.lines().count(), 7, "{want}");
    let o = ms_in(
        d.path(),
        &["decode", "--out", "f"],
        &format!("{PLATE_ZERO}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f"), format!("{ZERO_HEX64}\n"));
    assert_eq!(out_s(&o), want);
    assert!(!out_s(&o).contains(ZERO_HEX64));
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
}

/// T19, plan row P6-08 and its plan leg. Mutant: exit 8 for a failed write (combine).
#[test]
fn do8_failed_write_is_32_and_writes_nothing() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let d = fixture();
    std::fs::create_dir(d.path().join("ro")).unwrap();
    std::fs::set_permissions(d.path().join("ro"), std::fs::Permissions::from_mode(0o500)).unwrap();
    let o = ms_in(
        d.path(),
        &["decode", "--out", "ro/f"],
        &format!("{ZERO_CARD}\n"),
    );
    let o2 = ms_in(d.path(), &["combine", "--in", "s.txt", "--out", "ro/f"], "");
    std::fs::set_permissions(d.path().join("ro"), std::fs::Permissions::from_mode(0o700)).unwrap();
    for (what, o) in [("decode", o), ("combine", o2)] {
        assert_eq!(o.status.code(), Some(32), "{what}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{what}");
        let e = err_s(&o);
        // The write is made before any note, so the failure text is first on stderr (T19 and its
        // plan leg for combine).
        assert!(
            e.starts_with("ms: cannot write the output: "),
            "{what}: {e}"
        );
        assert!(
            e.trim_end().ends_with("Nothing was written."),
            "{what}: {e}"
        );
    }
    assert!(!d.path().join("ro/f").exists());
}

/// T20, plan row P6-09. Mutant: the secret lines kept.
#[test]
fn co1_phrase_out_keeps_language_and_kind() {
    let d = fixture();
    let o = ms_in(d.path(), &["combine", "--in", "s.txt", "--out", "f"], "");
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), format!("{LANG_LINE}kind: entr\n"));
    assert_eq!(read(d.path(), "f"), format!("{PH}\n"));
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
}

/// T21, plan row P6-10. Mutant: the entropy printed.
#[test]
fn co2_entropy_out_prints_nothing() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--to", "entropy", "--out", "f"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(read(d.path(), "f"), format!("{ZERO_HEX32}\n"));
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
}

/// T22, plan row P6-11. Mutant: the ms1 printed.
#[test]
fn co3_ms1_out_prints_nothing() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--to", "ms1", "--out", "f"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(read(d.path(), "f"), format!("{ZERO_CARD}\n"));
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
}

/// T23, plan row P6-12. Mutant: `language_defaulted` on entropy and ms1.
#[test]
fn co4_json_out_prints_public_fields_only() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--out", "f1", "--json"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"kind\":\"entr\",\"language\":\"english\",\"language_defaulted\":true,\"word_count\":12}\n"
    );
    assert!(!err_s(&o).contains(WARN), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f1"), format!("{PH}\n"));
    for (to, f, body) in [
        ("entropy", "f2", format!("{ZERO_HEX32}\n")),
        ("ms1", "f3", format!("{ZERO_CARD}\n")),
    ] {
        let o = ms_in(
            d.path(),
            &["combine", "--in", "s.txt", "--to", to, "--out", f, "--json"],
            "",
        );
        assert_eq!(o.status.code(), Some(0), "{to}: {}", err_s(&o));
        assert_eq!(
            out_s(&o),
            "{\"schema_version\":\"1\",\"kind\":\"entr\"}\n",
            "{to}"
        );
        assert!(!err_s(&o).contains(WARN), "{to}: {}", err_s(&o));
        assert_eq!(read(d.path(), f), body, "{to}");
    }
}

/// T24, plan row P6-13. Mutant: combine reads before the check.
#[test]
fn co5_out_is_an_input() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--out", "s.txt"],
        "",
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6);
    assert!(read(d.path(), "s.txt").starts_with("ms12"));
}

/// T25, plan row P6-14. Mutant: the alias refusal for `--to ms1` text.
#[test]
fn co6_stdout_alias_only_when_stdout_prints() {
    let d = fixture();
    let o = sh(
        d.path(),
        "$MS combine --in s.txt --to phrase --replace --out f > f",
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert!(err_s(&o).contains(ALIAS), "{}", err_s(&o));

    let d = fixture();
    let o = sh(
        d.path(),
        "$MS combine --in s.txt --to ms1 --replace --out f > f",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f"), format!("{ZERO_CARD}\n"));
    assert!(
        err_s(&o).lines().any(|l| l == "ms: replaced f"),
        "{}",
        err_s(&o)
    );

    let d = fixture();
    let o = sh(d.path(), "$MS combine --in s.txt --to ms1 --out f > f");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), exists_text("combine"));
    assert_eq!(read(d.path(), "f"), "");
}

/// T26, plan row P6-15 and its plan leg. Mutant: `--out -` writes a file named `-`.
#[test]
fn co7_out_dash_with_json_is_usage() {
    let d = fixture();
    let envelope = "{\"schema_version\":\"1\",\"error\":{\"kind\":\"Usage\",\"message\":\"--out - and --json both write to stdout; give --out FILE, or leave out --out.\",\"exit_code\":64,\"details\":null}}\n";
    let o = ms_in(
        d.path(),
        &["decode", "--out", "-", "--json"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(out_s(&o), envelope);
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--out", "-", "--json"],
        "",
    );
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(out_s(&o), envelope);
    // `--out -` in text mode is no `--out`.
    let plain = ms_in(d.path(), &["decode"], &format!("{ZERO_CARD}\n"));
    let o = ms_in(
        d.path(),
        &["decode", "--out", "-"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), out_s(&plain));
    assert!(out_s(&o).contains(PH), "{}", out_s(&o));
    assert!(!d.path().join("-").exists());
}

/// T50, plan row P6-16. Mutant: `preimage_hex` kept.
#[test]
fn do9_preimage_json_out_omits_the_hex() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["decode", "--out", "f", "--json"],
        &format!("{PLATE_ZERO}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"digest\":\"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925\",\"digest_kind\":\"sha256\",\"digests_by_kind\":{\"hash160\":\"b8bcb07f6344b42ab04250c86a6e8b75d3fdbbc6\",\"hash256\":\"2b32db6c2c0a6235fb1397e8225ea85e0f0e6e8c7b126d0016ccbde0e667151e\",\"ripemd160\":\"d1a70126ff7a149ca6f9b638db084480440ff842\",\"sha256\":\"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925\"},\"kind\":\"preimage\",\"schema_version\":\"1\"}\n"
    );
    assert!(!out_s(&o).contains(ZERO_HEX64));
    assert!(!err_s(&o).contains(ZERO_HEX64), "{}", err_s(&o));
    assert_eq!(read(d.path(), "f"), format!("{ZERO_HEX64}\n"));
}

/// T53, plan row P6-17. Mutant: `--replace` writes without 0600.
#[test]
fn do10_replace_overwrites_with_the_replaced_line() {
    let d = fixture();
    std::fs::write(d.path().join("f"), "old").unwrap();
    std::fs::set_permissions(d.path().join("f"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let o = ms_in(
        d.path(),
        &["decode", "--replace", "--out", "f"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).lines().next(),
        Some("ms: replaced f"),
        "{}",
        err_s(&o)
    );
    assert_eq!(read(d.path(), "f"), format!("{PH}\n"));
    assert_eq!(mode_of(&d.path().join("f")), 0o600);
    assert_eq!(out_s(&o), LANG_LINE);
}

/// T54, plan row P6-18. Mutant: the refusal names `decode`.
#[test]
fn co8_existing_out_is_refused_without_replace() {
    let d = fixture();
    std::fs::write(d.path().join("f"), "old").unwrap();
    let o = ms_in(d.path(), &["combine", "--in", "s.txt", "--out", "f"], "");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), exists_text("combine"));
    assert_eq!(read(d.path(), "f"), "old");
}

/// T55, plan row P6-19. Mutant: `ms: replaced f` twice.
#[test]
fn co9_replace_overwrites_with_the_replaced_line() {
    let d = fixture();
    std::fs::write(d.path().join("f"), "old").unwrap();
    std::fs::set_permissions(d.path().join("f"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--replace", "--out", "f"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).lines().filter(|l| *l == "ms: replaced f").count(),
        1,
        "{}",
        err_s(&o)
    );
    assert_eq!(read(d.path(), "f"), format!("{PH}\n"));
    assert_eq!(mode_of(&d.path().join("f")), 0o600);
}

/// T56, plan row P6-20. Mutant: `--replace` without `--out` ignored.
#[test]
fn do11_replace_requires_out_file() {
    let d = fixture();
    let o = ms_in(
        d.path(),
        &["decode", "--replace"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), NEED_OUT);
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--out", "-", "--replace"],
        "",
    );
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), NEED_OUT);
}

/// T57, plan row P6-21. Mutant: `--replace` lifts D6.
#[test]
fn do12_replace_never_lifts_a_same_file_refusal() {
    let d = fixture();
    let o = sh(d.path(), "$MS decode --replace --out c.ms1 < c.ms1");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6_STDIN);
    assert_eq!(read(d.path(), "c.ms1"), format!("{ZERO_CARD}\n"));
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--replace", "--out", "s.txt"],
        "",
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), D6);
    assert!(read(d.path(), "s.txt").starts_with("ms12"));
    let o = sh(d.path(), "$MS decode --replace --out f < c.ms1 > f");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert!(err_s(&o).contains(ALIAS), "{}", err_s(&o));
}

/// Plan row P6-22 (spec section 5). Mutants: an input read before an existing-FILE refusal; usage
/// after the alias refusal.
#[test]
fn checks_run_in_the_documented_order() {
    let d = fixture();
    // (a) usage before the alias refusal: stdout is FILE, so the other order gives 8.
    std::fs::write(d.path().join("pp.txt"), "correct horse battery staple\n").unwrap();
    let o = sh(
        d.path(),
        "$MS hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card \
         --kind sha256 --out f < pp.txt > f",
    );
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(err_s(&o), DP2_EMIT_RECORD);
    // (b) the alias refusal before the same-file refusal: stdin, stdout and FILE one file.
    std::fs::write(d.path().join("g"), format!("{ZERO_CARD}\n")).unwrap();
    let o = sh(d.path(), "$MS decode --out g < g > g");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert!(err_s(&o).contains(ALIAS), "{}", err_s(&o));
    // (c) nothing is read before a refusal.
    let d = fixture();
    std::fs::write(d.path().join("f"), "old").unwrap();
    let o = ms_in(d.path(), &["decode", "--out", "f"], "garbage\n");
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), exists_text("decode"));
    let o = ms_in(
        d.path(),
        &["combine", "--in", "missing.txt", "--out", "f"],
        "",
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    assert_eq!(err_s(&o), exists_text("combine"));
    assert_eq!(read(d.path(), "f"), "old");
}

fn help_of(verb: &str) -> String {
    let o = Command::new(MS).args([verb, "--help"]).output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    out_s(&o).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Plan row P6-23 (spec 1.1 DP5 help texts). Mutants: the decode text on combine; the `--replace`
/// text not byte for byte.
#[test]
fn decode_and_combine_out_and_replace_help_texts_are_exact() {
    let replace = "--replace Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has.";
    let h = help_of("decode");
    assert!(h.contains("--out <FILE> Write the recovered phrase (a preimage card: its 64 hex) to a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. Stdout then carries no secret: text mode keeps only the public lines and --json prints only public fields. FILE may not be the input or a file that stdout is redirected to (refused, exit 8, even with --replace). `-` means stdout and cannot be used with --json."), "{h}");
    assert!(h.contains(replace), "{h}");
    let h = help_of("combine");
    assert!(h.contains("--out <FILE> Write the recovered secret in the --to form (a preimage under --to phrase: its 64 hex) to a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. Stdout then carries no secret: text mode keeps only the public lines and --json prints only public fields. FILE may not be an input or, when ms prints on stdout, a file that stdout is redirected to (refused, exit 8, even with --replace). `-` means stdout and cannot be used with --json."), "{h}");
    assert!(h.contains(replace), "{h}");
}

// ---- ms77-r1-s1-m6-file-safety-rows -----------------------------------------------------------

const K32: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The three `--out` verbs that had no such row: arguments before `--out`, and their stdin.
fn out_verbs(d: &std::path::Path) -> [(&'static str, Vec<&'static str>, String); 3] {
    [
        ("decode", vec!["decode"], read(d, "c.ms1")),
        ("combine", vec!["combine", "-"], read(d, "s.txt")),
        (
            "hashlock",
            vec!["hashlock", "--kind", "sha256", "--hex", "-"],
            format!("{K32}\n"),
        ),
    ]
}

#[cfg(unix)]
#[test]
fn ms77_out_dangling_symlink_is_refused() {
    let d = fixture();
    std::os::unix::fs::symlink("nowhere", d.path().join("dl")).unwrap();
    for (verb, mut args, input) in out_verbs(d.path()) {
        args.extend(["--out", "dl"]);
        let o = ms_in(d.path(), &args, &input);
        assert_eq!(o.status.code(), Some(8), "{verb}: {}", err_s(&o));
        assert_eq!(err_s(&o), exists_text(verb));
        assert!(!d.path().join("nowhere").exists(), "{verb}");
        assert!(d.path().join("dl").is_symlink(), "{verb}");
    }
}

/// `--replace` writes through a symlink: the link stays, its target gets the new contents.
/// The `hashlock` leg is also the `hashlock --replace` success row.
#[cfg(unix)]
#[test]
fn ms77_replace_through_a_symlink_writes_the_target() {
    let d = fixture();
    for (verb, mut args, input) in out_verbs(d.path()) {
        std::fs::write(d.path().join("t"), "old").unwrap();
        let _ = std::fs::remove_file(d.path().join("l"));
        std::os::unix::fs::symlink("t", d.path().join("l")).unwrap();
        args.extend(["--out", "l", "--replace"]);
        let o = ms_in(d.path(), &args, &input);
        assert_eq!(o.status.code(), Some(0), "{verb}: {}", err_s(&o));
        assert!(
            err_s(&o).starts_with("ms: replaced l\n"),
            "{verb}: {}",
            err_s(&o)
        );
        assert!(d.path().join("l").is_symlink(), "{verb}");
        let want = match verb {
            "hashlock" => format!("{PLATE_ZERO}\n"),
            _ => format!("{PH}\n"),
        };
        assert_eq!(read(d.path(), "t"), want, "{verb}");
    }
}

/// A file that appears after the pre-input check is refused by the create-new write. The
/// input is larger than a pipe buffer, so its first write returns only once `ms` is reading.
#[test]
fn ms77_late_create_new_refusal_on_decode_and_combine() {
    use std::io::Write;
    let d = fixture();
    for (verb, args, input) in out_verbs(d.path()).into_iter().take(2) {
        let _ = std::fs::remove_file(d.path().join("f"));
        let mut args = args;
        args.extend(["--out", "f"]);
        let mut child = Command::new(MS)
            .current_dir(d.path())
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all("\n".repeat(200_000).as_bytes()).unwrap();
        std::fs::write(d.path().join("f"), "old").unwrap();
        stdin.write_all(input.as_bytes()).unwrap();
        drop(stdin);
        let o = child.wait_with_output().unwrap();
        assert_eq!(o.status.code(), Some(8), "{verb}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{verb}");
        assert!(
            err_s(&o).ends_with(&exists_text(verb)),
            "{verb}: {}",
            err_s(&o)
        );
        assert_eq!(read(d.path(), "f"), "old", "{verb}");
    }
}
