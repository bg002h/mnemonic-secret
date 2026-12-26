//! A secret on standard output that is a regular file other accounts have rights to: `ms` warns with
//! the mode it finds and goes on. Published test data only.
#![cfg(unix)]

use assert_cmd::Command;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const HASH_CARD: &str =
    "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";
const SHARES: &str = "ms12wrlrq376kccjhm76fwn45fvtdqcnkwuzsct7fzx4xcwnar\nms12wrlrpxphg4ulgqlhmdspckf34cuglgc6s9756ggz8g0069";

fn warning(mode: u32, out: bool) -> String {
    format!(
        "WARNING: stdout is a file of mode {mode:04o} — its permissions grant access to group or others, and this output is the secret itself. Take the rights away (chmod 600 FILE){}.",
        if out { " or use --out" } else { "" }
    )
}

/// Run with stdout on the file `out` as it stands (`>>`); the code and stderr.
fn into(out: &Path, args: &[&str], stdin: &str) -> (Option<i32>, String) {
    let input = out.with_extension("in");
    std::fs::write(&input, format!("{stdin}\n")).unwrap();
    let file = std::fs::OpenOptions::new().append(true).open(out).unwrap();
    let o = std::process::Command::new(assert_cmd::cargo::cargo_bin("ms"))
        .args(args)
        .stdin(std::fs::File::open(&input).unwrap())
        .stdout(file)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn set_mode(p: &Path, mode: u32) {
    std::fs::set_permissions(p, Permissions::from_mode(mode)).unwrap();
}

/// args, stdin, exit code, does the verb take `--out`
type Row = (&'static [&'static str], &'static str, i32, bool);

const SECRET: &[Row] = &[
    (&["encode", "--phrase", "-"], SEED, 0, true),
    (&["encode", "--phrase", "-", "--json"], SEED, 0, true),
    (&["decode", "-"], CARD, 0, true),
    (&["decode", "-", "--json"], CARD, 0, true),
    (&["decode", "-"], HASH_CARD, 0, true),
    (&["inspect", "-"], CARD, 0, false),
    (&["inspect", "-", "--json"], CARD, 0, false),
    (&["combine", "-"], SHARES, 0, true),
    (&["combine", "-", "--to", "entropy"], SHARES, 0, true),
    (&["combine", "-", "--to", "ms1", "--json"], SHARES, 0, true),
    (
        &["split", "--phrase", "-", "-k", "2", "-n", "3"],
        SEED,
        0,
        true,
    ),
    (&["repair", "--ms1", "-"], CARD, 0, true),
    (
        &["hashlock", "--hashlock-phrase-stdin", "--json"],
        "correct horse battery staple again",
        0,
        true,
    ),
];

const PUBLIC: &[Row] = &[
    (&["derive", "-", "--origin-path", "bip84"], CARD, 0, false),
    (&["verify", "-"], CARD, 0, false),
    (&["vectors"], "", 0, false),
    (&["hashlock", "-"], HASH_CARD, 0, true),
    (
        &["inspect", "-"],
        "ms12wrlrq376kccjhm76fwn45fvtdqcnkwuzsct7fzx4xcwnar",
        0,
        false,
    ),
    (&["decode", "-"], "ms10entrsqqqq", 2, true),
];

#[test]
fn a_secret_into_a_file_open_to_others_is_warned_about_and_written() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("backup.txt");
    for (args, stdin, code, has_out) in SECRET {
        for mode in [0o644, 0o640, 0o620, 0o601, 0o666, 0o777] {
            std::fs::write(&out, "").unwrap();
            set_mode(&out, mode);
            let (got, err) = into(&out, args, stdin);
            assert_eq!(got, Some(*code), "{args:?}: {err}");
            let want = warning(mode, *has_out);
            let seen = err.lines().filter(|l| *l == want).count();
            assert_eq!(seen, 1, "{args:?} {mode:o}: {err}");
            assert!(!std::fs::read_to_string(&out).unwrap().is_empty());
            let now = std::fs::metadata(&out).unwrap().permissions().mode() & 0o777;
            assert_eq!(now, mode, "ms leaves the mode of stdout alone");
        }
    }
}

#[test]
fn no_warning_where_nobody_else_has_rights_or_no_secret_is_printed() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("backup.txt");
    let rows = SECRET
        .iter()
        .flat_map(|r| [(r, 0o600), (r, 0o700)])
        .chain(PUBLIC.iter().map(|r| (r, 0o644)));
    for ((args, stdin, code, _), mode) in rows {
        std::fs::write(&out, "").unwrap();
        set_mode(&out, mode);
        let (got, err) = into(&out, args, stdin);
        assert_eq!(got, Some(*code), "{args:?}: {err}");
        assert!(!err.contains("stdout is a file"), "{args:?}: {err}");
    }
    // A pipe is no file, whatever its mode.
    let o = Command::cargo_bin("ms")
        .unwrap()
        .args(["decode", "-"])
        .write_stdin(CARD)
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("stdout is a file"));
    let o = std::process::Command::new(assert_cmd::cargo::cargo_bin("ms"))
        .args(["decode", "--in"])
        .arg(out.with_extension("in"))
        .stdout(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("stdout is a file"));
}

/// Both ways out that the warning prints are run: `chmod 600 FILE`, and `--out`.
#[test]
fn the_ways_out_of_the_stdout_mode_warning_work() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("backup.txt");
    std::fs::write(&out, "").unwrap();
    set_mode(&out, 0o644);
    let args = ["encode", "--phrase", "-"];
    let (_, err) = into(&out, &args, SEED);
    assert!(err.contains("(chmod 600 FILE) or use --out."), "{err}");
    let done = std::process::Command::new("chmod")
        .arg("600")
        .arg(&out)
        .status()
        .unwrap();
    assert!(done.success());
    let (_, err) = into(&out, &args, SEED);
    assert!(!err.contains("stdout is a file"), "{err}");
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        format!("{CARD}\n{CARD}\n")
    );

    let new = dir.path().join("card.ms1");
    set_mode(&out, 0o644);
    let mut args = args.to_vec();
    args.extend(["--out", new.to_str().unwrap()]);
    let (code, err) = into(&out, &args, SEED);
    assert_eq!(code, Some(0));
    assert!(!err.contains("stdout is a file"), "{err}");
    assert_eq!(std::fs::read_to_string(&new).unwrap(), format!("{CARD}\n"));
    let mode = std::fs::metadata(&new).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}
