//! ms-hashlock-out-dev-stdout-card-claim: with `--out` naming a standard
//! stream the preimage is written into it (as `decode` and `encode` do), and
//! the card says which stream holds it.
#![cfg(unix)]

use std::process::Output;

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple";
const H_HARD: &str = "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12";
const ADVISORY: &str = "warning: stdout carries private key material";

fn run(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .arg("hashlock")
        .args(args)
        .write_stdin(stdin.as_bytes().to_vec())
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

/// The card's first line.
fn card_line(stderr: &str) -> &str {
    stderr
        .lines()
        .find(|l| l.contains("THE PREIMAGE"))
        .unwrap_or_else(|| panic!("no card:\n{stderr}"))
}

#[test]
fn the_card_says_the_preimage_is_on_stdout_when_out_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink("/dev/stdout", &link).unwrap();
    for out in [
        "/dev/stdout",
        "/dev/fd/1",
        "/proc/self/fd/1",
        link.to_str().unwrap(),
    ] {
        if !std::path::Path::new(out).exists() {
            continue;
        }
        for extra in [&[][..], &["--json"][..], &["--emit-record"][..]] {
            let mut args = vec!["--hashlock-phrase-stdin", "--out", out];
            args.extend_from_slice(extra);
            let o = run(&args, PHRASE);
            assert_eq!(o.status.code(), Some(0), "{args:?}: {}", text(&o.stderr));
            let (so, se) = (text(&o.stdout), text(&o.stderr));
            assert!(so.starts_with("ms10hash"), "{args:?}: {so}");
            let line = card_line(&se);
            assert!(
                line.contains("is on standard output, not on this card"),
                "{args:?}: {line}"
            );
            assert!(!se.contains("only the public digest"), "{args:?}: {se}");
            assert!(!se.contains("only public fields"), "{args:?}: {se}");
            assert!(!se.contains("on that file prints it"), "{args:?}: {se}");
            assert!(se.contains(ADVISORY), "{args:?}: {se}");
        }
    }
}

#[test]
fn the_card_says_the_preimage_is_on_stderr_when_out_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink("/dev/stderr", &link).unwrap();
    for out in ["/dev/stderr", "/dev/fd/2", link.to_str().unwrap()] {
        if !std::path::Path::new(out).exists() {
            continue;
        }
        let o = run(&["--hashlock-phrase-stdin", "--out", out], PHRASE);
        assert_eq!(o.status.code(), Some(0), "{out}: {}", text(&o.stderr));
        let se = text(&o.stderr);
        assert!(se.starts_with("ms10hash"), "{out}: {se}");
        let line = card_line(&se);
        assert!(line.contains("is on standard error"), "{out}: {line}");
        assert!(!line.contains("not on this card"), "{out}: {line}");
        assert!(!se.contains("on that file prints it"), "{out}: {se}");
        assert_eq!(text(&o.stdout), format!("{H_HARD}\n"), "{out}");
    }
}

/// A file keeps the card it had.
#[test]
fn the_card_for_a_file_is_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let p = p.to_str().unwrap();
    let o = run(&["--hashlock-phrase-stdin", "--out", p], PHRASE);
    let se = text(&o.stderr);
    assert!(
        card_line(&se).ends_with("not on this card. stdout carries only the public digest."),
        "{se}"
    );
    assert!(
        se.contains("not printed; `ms decode --in` on that file prints it"),
        "{se}"
    );
}
