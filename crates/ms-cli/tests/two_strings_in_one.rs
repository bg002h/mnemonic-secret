//! `ms-combine-note-two-strings-in-one`: one argument or one line that holds two
//! ms1 strings is refused as that, not as one damaged string. Published test
//! words only (abandon ... about).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// A 2-of-3 set of the published all-`abandon` entropy.
const S1: &str = "ms12u5fsqxke7qh7zw008cgxpyl9ysgz0qjut9cyj6jqc92lgy";
const S2: &str = "ms12u5fspfc6yq0y84zz7dufhwnew3u8zqkrvth2fmjtumqf2x";
const S3: &str = "ms12u5fszc2lrqwrg344umfcys85sjfg4q6t9excdcjkss76vq";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

const JOINERS: [&str; 4] = [" ", ",", "\n", ""];

fn ms(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ms"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A refusal before the read closes the pipe; that is not the test's subject.
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

fn err(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

/// The refusal: exit 2, nothing on stdout, this error line, no share text and no
/// per-share note.
fn refused(o: &Output, line: &str, what: &str) {
    let e = err(o);
    assert_eq!(o.status.code(), Some(2), "{what}: {e}");
    assert!(o.stdout.is_empty(), "{what}");
    assert!(e.ends_with(&format!("error: {line}\n")), "{what}: {e}");
    assert!(!e.contains("note: share"), "{what}: {e}");
    for s in [S1, S2, S3, CARD] {
        for w in s.as_bytes().windows(8).skip(4) {
            let w = std::str::from_utf8(w).unwrap();
            assert!(!e.contains(w), "{what}: a piece of a string is shown");
        }
    }
}

fn arg_line(n: usize) -> String {
    format!(
        "one argument holds {n} ms1 strings; give each in its own argument: \
         `ms combine <share> <share>`"
    )
}

fn stdin_line(n: usize) -> String {
    format!("one line of stdin holds {n} ms1 strings; put each on its own line: `ms combine -`")
}

fn file_line(n: usize) -> String {
    format!(
        "one line of the --in file holds {n} ms1 strings; put each on its own line: \
         `ms combine --in FILE`"
    )
}

fn sets() -> [(&'static str, Vec<&'static str>); 4] {
    [
        ("two", vec![S1, S2]),
        ("three", vec![S1, S2, S3]),
        ("share and card", vec![S1, CARD]),
        ("twice", vec![S1, S1]),
    ]
}

fn write(dir: &Path, name: &str, body: &str) -> String {
    let p = dir.join(name);
    std::fs::write(&p, body).unwrap();
    p.to_str().unwrap().to_string()
}

#[test]
fn combine_two_in_one_argument() {
    for (name, set) in sets() {
        for j in JOINERS {
            let one = set.join(j);
            let o = ms(&["combine", "--allow-argv-secret", &one], "");
            refused(&o, &arg_line(set.len()), &format!("{name} {j:?}"));
        }
    }
    // Upper case, and a joined pair beside a sound share.
    let up = format!("{S1} {S2}").to_ascii_uppercase();
    refused(&ms(&["combine", &up], ""), &arg_line(2), "upper");
    let pair = format!("{S2}{S3}");
    let o = ms(&["combine", "--allow-argv-secret", S1, &pair], "");
    refused(&o, &arg_line(2), "beside a sound share");
}

#[test]
fn combine_two_in_one_stdin_line() {
    // A line break separates lines here, so it is not one of these joiners.
    for (name, set) in sets() {
        for j in [" ", ",", ""] {
            let body = format!("{}\n", set.join(j));
            let what = format!("{name} {j:?}");
            refused(&ms(&["combine", "-"], &body), &stdin_line(set.len()), &what);
            let o = ms(&["combine", "--in", "-"], &body);
            refused(&o, &stdin_line(set.len()), &what);
        }
    }
}

#[test]
fn combine_two_in_one_file_line() {
    let dir = tempfile::tempdir().unwrap();
    for (name, set) in sets() {
        for j in [" ", ",", ""] {
            let f = write(dir.path(), "in.txt", &format!("{}\n", set.join(j)));
            let o = ms(&["combine", "--in", &f], "");
            refused(&o, &file_line(set.len()), &format!("{name} {j:?}"));
        }
    }
}

#[test]
fn combine_two_in_one_json_and_out() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("secret.txt");
    let body = format!("{S1} {S2}\n");
    let o = ms(&["combine", "--out", out.to_str().unwrap(), "-"], &body);
    refused(&o, &stdin_line(2), "--out");
    assert!(!out.exists());
    let o = ms(&["combine", "--json", "-"], &body);
    assert_eq!(o.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "BadInput", "{v}");
    assert_eq!(v["error"]["message"], stdin_line(2), "{v}");
}

/// The one backticked command of the message that starts with `start`, as words.
fn printed(o: &Output, start: &str) -> Vec<String> {
    let e = err(o);
    let cmd = e
        .split('`')
        .skip(1)
        .step_by(2)
        .find(|c| c.starts_with(start))
        .unwrap_or_else(|| panic!("no `{start}...` in {e}"))
        .to_string();
    cmd.split(' ').skip(1).map(str::to_string).collect()
}

fn run_words(words: &[String], stdin: &str) -> Output {
    let w: Vec<&str> = words.iter().map(String::as_str).collect();
    ms(&w, stdin)
}

#[test]
fn combine_printed_forms_run() {
    let dir = tempfile::tempdir().unwrap();
    let lines = format!("{S1}\n{S2}\n");
    let f = write(dir.path(), "shares.txt", &lines);
    let pair = format!("{S1} {S2}");

    let o = ms(&["combine", "--allow-argv-secret", &pair], "");
    let mut w = printed(&o, "ms combine");
    let mut shares = [S1, S2].into_iter();
    for x in w.iter_mut().filter(|x| *x == "<share>") {
        *x = shares.next().unwrap().to_string();
    }
    let o = run_words(&w, "");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));

    let o = ms(&["combine", "-"], &pair);
    let o = run_words(&printed(&o, "ms combine"), &lines);
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));

    let bad = write(dir.path(), "bad.txt", &pair);
    let o = ms(&["combine", "--in", &bad], "");
    let mut w = printed(&o, "ms combine");
    w.iter_mut()
        .filter(|x| *x == "FILE")
        .for_each(|x| *x = f.clone());
    let o = run_words(&w, "");
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
}

/// A string with a stray `ms1` in it is one damaged string unless each side of
/// the second `ms1` is 48 characters, the shortest ms1 string.
#[test]
fn combine_stray_ms1_keeps_present_text() {
    let mut stray = S1.to_string();
    stray.replace_range(20..23, "ms1");
    let short_tail = format!("{S1}{}", &S2[..47]);
    let short_head = format!("{}{S2}", &S1[..47]);
    for s in [&stray, &short_tail, &short_head] {
        let o = ms(&["combine", "-"], &format!("{s}\n{S2}\n"));
        let e = err(&o);
        assert_eq!(o.status.code(), Some(2), "{e}");
        assert!(!e.contains("ms1 strings"), "{e}");
        assert!(e.contains("note: share 1 of 2 "), "{e}");
    }
    let long_tail = format!("{S1}{}", &S2[..48]);
    refused(&ms(&["combine", "-"], &long_tail), &stdin_line(2), "48");
}

const VERBS: [&str; 6] = [
    "decode", "inspect", "verify", "derive", "hashlock", "repair",
];

fn one_line(source: &str, n: usize, verb: &str) -> String {
    format!(
        "{source} holds {n} ms1 strings; `ms {verb}` reads one at a time: put one alone in a \
         file and run `ms {verb} --in FILE` (shares of one set are recombined with \
         `ms combine --in FILE`, one per line)"
    )
}

#[test]
fn single_verbs_two_in_one() {
    let dir = tempfile::tempdir().unwrap();
    for verb in VERBS {
        for (name, set) in sets() {
            for j in JOINERS {
                let body = set.join(j);
                let what = format!("{verb} {name} {j:?}");
                // `repair` takes its argument as `--ms1`.
                let o = if verb == "repair" {
                    ms(&[verb, "--allow-argv-secret", "--ms1", &body], "")
                } else {
                    ms(&[verb, "--allow-argv-secret", &body], "")
                };
                refused(&o, &one_line("one argument", set.len(), verb), &what);
                let o = if verb == "repair" {
                    ms(&[verb, "--ms1", "-"], &body)
                } else {
                    ms(&[verb, "-"], &body)
                };
                refused(&o, &one_line("stdin", set.len(), verb), &what);
                let f = write(dir.path(), "in.txt", &body);
                let o = ms(&[verb, "--in", &f], "");
                refused(&o, &one_line("the --in file", set.len(), verb), &what);
            }
        }
    }
}

#[test]
fn single_verbs_printed_forms_run() {
    let dir = tempfile::tempdir().unwrap();
    let card = write(dir.path(), "card.txt", CARD);
    let shares = write(dir.path(), "shares.txt", &format!("{S1}\n{S2}\n"));
    // A preimage plate, for `hashlock`.
    let o = ms(
        &["hashlock", "--hex", "-", "--kind", "sha256", "--json"],
        &"11".repeat(32),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let plate = write(dir.path(), "plate.txt", v["preimage_ms1"].as_str().unwrap());
    for verb in VERBS {
        let o = ms(&[verb, "-"], &format!("{S1} {S2}"));
        let o = if verb == "repair" {
            ms(&[verb, "--ms1", "-"], &format!("{S1} {S2}"))
        } else {
            o
        };
        for (start, file) in [
            (
                format!("ms {verb} --in"),
                if verb == "hashlock" { &plate } else { &card },
            ),
            ("ms combine --in".to_string(), &shares),
        ] {
            let mut w = printed(&o, &start);
            w.iter_mut()
                .filter(|x| *x == "FILE")
                .for_each(|x| *x = file.clone());
            let r = run_words(&w, "");
            assert_eq!(r.status.code(), Some(0), "{verb} {w:?}: {}", err(&r));
        }
    }
}
