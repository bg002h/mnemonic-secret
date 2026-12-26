//! Where a secret ends up although nobody asked for it: the shell history, an error line, a file in an
//! open folder. Published test data only.

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple rides again";
const SEED: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

fn ms(args: &[&str], stdin: &str) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("ms")
        .unwrap()
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap();
    let s = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (o.status.code(), s(&o.stdout), s(&o.stderr))
}

/// prerelease-ms-b-phrase-bare-argument: quoted, and as single words.
#[test]
fn a_hashlock_phrase_as_a_bare_argument_is_said_to_be_in_the_history() {
    let words: Vec<&str> = PHRASE.split(' ').collect();
    for (tail, code) in [(&[PHRASE][..], 2), (&words[..], 64)] {
        for json in [false, true] {
            let mut args = vec!["hashlock", "--kind", "sha256"];
            if json {
                args.push("--json");
            }
            args.extend(tail);
            let (got, out, err) = ms(&args, "");
            assert_eq!(got, Some(code), "{err}");
            assert_eq!(
                err.matches("If it is a hashlock phrase, your shell's history now holds it, and every user of this machine could read it while ms ran.").count(),
                1,
                "{err}"
            );
            assert!(err.contains("--hashlock-phrase-stdin"), "{err}");
            for w in &words {
                assert!(!err.contains(w) && !out.contains(w), "{w}: {out}{err}");
            }
        }
    }
    // A card from a file or from stdin is on no command line.
    let (_, _, err) = ms(&["hashlock", "--kind", "sha256", "-"], PHRASE);
    assert!(!err.contains("history"), "{err}");
}

/// prerelease-ms-b-repair-shows-four-letters: a string without a `1` has no prefix to show.
#[test]
fn a_seed_phrase_given_as_a_card_shows_no_letter_of_it() {
    const TEXT: &str = "the string does not begin with \"ms1\"";
    for args in [
        &["repair", "--ms1", "-"][..],
        &["repair", "--ms1", "-", "--json"],
        &["decode", "-"],
        &["inspect", "-"],
        &["combine", "-"],
    ] {
        let (code, out, err) = ms(args, SEED);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(
            !out.contains("lega") && !err.contains("lega"),
            "{args:?}: {out}{err}"
        );
        if args[0] == "repair" {
            let all = format!("{out}{err}").replace("\\\"", "\"");
            assert!(all.contains(TEXT), "{args:?}: {all}");
        }
    }
    // A prefix that is there is still named.
    let (_, _, err) = ms(&["repair", "--ms1", "-"], "mk1qqqqqqqqqqqqqqqqqqqqqq");
    assert_eq!(err, "error: wrong HRP: got \"mk\", expected \"ms\"\n");
}

/// prerelease-ms-b-windows-out-rights.
#[test]
fn the_help_of_out_says_what_windows_does() {
    for verb in ["encode", "decode", "split", "combine", "repair", "hashlock"] {
        let (code, out, _) = ms(&[verb, "--help"], "");
        assert_eq!(code, Some(0));
        let text = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            text.contains("On Windows the file gets the rights of its folder instead."),
            "{verb}: {out}"
        );
    }
}
