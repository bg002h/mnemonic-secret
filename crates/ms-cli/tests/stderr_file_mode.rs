//! The card of `ms hashlock` on a stderr that is a regular file other accounts have rights to: `ms`
//! warns with the mode it finds and goes on. Published test data only.
#![cfg(unix)]

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const PHRASE: &str = "correct horse battery staple again";
const HEX32: &str = "c3e97525442520da4cffd5f57aae3f6273990017f2e0fa30c056e32172e22016";
const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const HASH_CARD: &str =
    "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";

fn warning(mode: u32, out: bool) -> String {
    format!(
        "WARNING: stderr is a file of mode {mode:04o} — its permissions grant access to group or others, and this output carries the secret. Take the rights away (chmod 600 FILE){}.",
        if out { " or use --out" } else { "" }
    )
}

/// `args` with `NEW` as `new.txt` beside `err`, which is removed first.
fn filled(err: &Path, args: &[&str]) -> Vec<String> {
    let new = err.with_file_name("new.txt");
    let _ = std::fs::remove_file(&new);
    args.iter()
        .map(|a| match *a {
            "NEW" => new.to_str().unwrap().to_string(),
            a => a.to_string(),
        })
        .collect()
}

/// `ms` with its stdin from a file beside `err`, not yet run.
fn ms(err: &Path, args: &[&str], stdin: &str) -> std::process::Command {
    let input = err.with_extension("in");
    std::fs::write(&input, format!("{stdin}\n")).unwrap();
    let mut c = std::process::Command::new(assert_cmd::cargo::cargo_bin("ms"));
    c.args(filled(err, args))
        .stdin(std::fs::File::open(&input).unwrap());
    c
}

/// Run with stderr on the file `err` as it stands (`2>>`); the code, stdout and the file.
fn into(err: &Path, args: &[&str], stdin: &str) -> (Option<i32>, String, String) {
    let file = std::fs::OpenOptions::new().append(true).open(err).unwrap();
    let o = ms(err, args, stdin).stderr(file).output().unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        std::fs::read_to_string(err).unwrap(),
    )
}

fn set_mode(p: &Path, mode: u32) {
    std::fs::set_permissions(p, Permissions::from_mode(mode)).unwrap();
}

fn mode_of(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

/// args, stdin, does the warning end with `or use --out`
type Row = (&'static [&'static str], &'static str, bool);

const SECRET: &[Row] = &[
    (&["hashlock", "--hashlock-phrase-stdin"], PHRASE, true),
    (
        &["hashlock", "--hashlock-phrase-stdin", "--out", "-"],
        PHRASE,
        true,
    ),
    (&["hashlock", "--hex", "-"], HEX32, true),
    (&["hashlock", "-"], HASH_CARD, true),
    (
        &["hashlock", "--hashlock-phrase-stdin", "--emit-record"],
        PHRASE,
        false,
    ),
    (
        &[
            "hashlock",
            "--hashlock-phrase-stdin",
            "--emit-record",
            "--out",
            "NEW",
        ],
        PHRASE,
        false,
    ),
    (
        &[
            "hashlock",
            "--hashlock-phrase-stdin",
            "--emit-record",
            "--json",
            "--out",
            "NEW",
        ],
        PHRASE,
        false,
    ),
    (&["hashlock", "--random-phrase", "--out", "NEW"], "", false),
];

/// args, stdin: stderr carries no secret
const NO_SECRET: &[(&[&str], &str)] = &[
    (
        &["hashlock", "--hashlock-phrase-stdin", "--out", "NEW"],
        PHRASE,
    ),
    (&["hashlock", "--hashlock-phrase-stdin", "--json"], PHRASE),
    (
        &[
            "hashlock",
            "--hashlock-phrase-stdin",
            "--emit-record",
            "--json",
        ],
        PHRASE,
    ),
    (
        &["hashlock", "--hashlock-phrase-stdin", "--no-engraving-card"],
        PHRASE,
    ),
    (&["hashlock", "--random", "--out", "NEW"], ""),
    (&["encode", "--phrase", "-"], SEED),
];

#[test]
fn a_card_with_the_secret_in_a_file_open_to_others_is_warned_about() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    for (args, stdin, has_out) in SECRET {
        for mode in [0o644, 0o640, 0o620, 0o601, 0o666, 0o777] {
            std::fs::write(&file, "").unwrap();
            set_mode(&file, mode);
            let (got, out, err) = into(&file, args, stdin);
            assert_eq!(got, Some(0), "{args:?}: {err}");
            let want = warning(mode, *has_out);
            let seen = err.lines().filter(|l| *l == want).count();
            assert_eq!(seen, 1, "{args:?} {mode:o}: {err}");
            let all = err
                .lines()
                .filter(|l| l.starts_with("WARNING: stderr is a file"))
                .count();
            assert_eq!(all, 1, "{args:?} {mode:o}: {err}");
            assert_eq!(mode_of(&file), mode, "ms leaves the mode of stderr alone");
            assert!(!out.contains("stderr is a file"), "{args:?}: {out}");
        }
    }
}

#[test]
fn no_warning_where_stderr_carries_no_secret_or_nobody_else_has_rights() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    let rows = SECRET
        .iter()
        .flat_map(|&(a, s, _)| [(a, s, 0o600), (a, s, 0o700)])
        .chain(NO_SECRET.iter().map(|&(a, s)| (a, s, 0o644)));
    for (args, stdin, mode) in rows {
        std::fs::write(&file, "").unwrap();
        set_mode(&file, mode);
        let (got, _, err) = into(&file, args, stdin);
        assert_eq!(got, Some(0), "{args:?}: {err}");
        assert!(!err.contains("stderr is a file"), "{args:?}: {err}");
    }
    // A pipe is no file, whatever its mode.
    let (args, stdin, _) = SECRET[0];
    let o = ms(&file, args, stdin).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(!err.contains("stderr is a file"), "{err}");
}

/// Both ways out that the warning prints are run: `chmod 600 FILE`, and `--out`.
#[test]
fn the_ways_out_of_the_stderr_mode_warning_work() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    std::fs::write(&file, "").unwrap();
    set_mode(&file, 0o644);
    let args = ["hashlock", "--hashlock-phrase-stdin"];
    let (_, _, err) = into(&file, &args, PHRASE);
    assert!(err.contains(&warning(0o644, true)), "{err}");
    let done = std::process::Command::new("chmod")
        .arg("600")
        .arg(&file)
        .status()
        .unwrap();
    assert!(done.success());
    std::fs::write(&file, "").unwrap();
    let (_, _, err) = into(&file, &args, PHRASE);
    assert!(!err.contains("stderr is a file"), "{err}");

    set_mode(&file, 0o644);
    std::fs::write(&file, "").unwrap();
    let mut args = args.to_vec();
    args.extend(["--out", "NEW"]);
    let (code, _, err) = into(&file, &args, PHRASE);
    assert_eq!(code, Some(0), "{err}");
    assert!(!err.contains("stderr is a file"), "{err}");
    assert!(!err.contains("ms10hash"), "{err}");
    assert_eq!(mode_of(&file.with_file_name("new.txt")), 0o600);
}

#[test]
#[cfg(target_os = "linux")]
fn an_out_that_names_stderr_leaves_the_file_to_its_owner() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    std::fs::write(&file, "").unwrap();
    set_mode(&file, 0o644);
    let args = [
        "hashlock",
        "--hashlock-phrase-stdin",
        "--out",
        "/dev/stderr",
    ];
    let (code, _, err) = into(&file, &args, PHRASE);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains("ms10hash"), "{err}");
    assert!(!err.contains("stderr is a file"), "{err}");
    assert_eq!(mode_of(&file), 0o600);
}
