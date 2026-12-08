//! Review probe: the MSE-W2 sites no_argv_echo.rs does not reach.
use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};

fn run(args: &[&str], stdin: &str) -> (i32, String) {
    let o = Command::cargo_bin("ms")
        .unwrap()
        .args(args)
        .write_stdin(stdin.to_string())
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn empty_in_file_is_named_by_its_flag() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("zqempty.txt");
    std::fs::write(&p, "").unwrap();
    let (rc, err) = run(&["repair", "--in", &p.display().to_string()], "");
    assert_eq!(rc, 2, "{err}");
    assert_eq!(err, "error: the input is empty (the --in file)\n");
}

#[test]
fn combine_in_file_with_no_shares_is_named_by_its_flag() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("zqblank.txt");
    std::fs::write(&p, "\n\n").unwrap();
    let (rc, err) = run(&["combine", "--in", &p.display().to_string()], "");
    assert_eq!(rc, 2, "{err}");
    assert_eq!(
        err,
        "error: the --in file held no shares (expected one share per line)\n"
    );
}

#[test]
fn repair_out_not_written_names_the_flag_not_the_path() {
    let mut data = vec![0x00u8];
    data.extend_from_slice(&[0u8; 16]);
    let good = Codex32String::from_seed("ms", 0, "zzzz", Fe::S, &data)
        .unwrap()
        .to_string();
    let mut chars: Vec<char> = good.chars().collect();
    chars[12] = if chars[12] == 'q' { 'p' } else { 'q' };
    let damaged: String = chars.into_iter().collect();
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("zqout.ms1");
    let (rc, err) = run(
        &["repair", "--ms1", "-", "--out", &out.display().to_string()],
        &damaged,
    );
    assert_eq!(rc, 22, "{err}");
    assert!(
        err.contains(
            "repair: the --out file was not written: the corrected string is not a card\n"
        ),
        "{err}"
    );
    assert!(!err.contains("zqout"), "{err}");
}
