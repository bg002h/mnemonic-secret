//! `ms-two-strings-argv-unwarned`: an argument that holds one or more ms1 strings, joined by
//! anything, gets the argv guard's ms1 treatment: the warning, the private channel and the history
//! block, as the same strings in arguments of their own do. Published test words only.

use std::process::{Command, Output, Stdio};

mod history_text;

/// A 2-of-3 set of the published all-`abandon` entropy, and its seed card.
const S1: &str = "ms12u5fsqxke7qh7zw008cgxpyl9ysgz0qjut9cyj6jqc92lgy";
const S2: &str = "ms12u5fspfc6yq0y84zz7dufhwnew3u8zqkrvth2fmjtumqf2x";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

const JOINERS: [&str; 8] = [" ", ",", "\n", "", ";", " and ", "|", "/"];

/// The extra line of an argument with a line break.
const BROKEN: &str = "A line break was typed inside that argument, so bash and zsh keep the command on more than one line: delete every one of them.";

fn ms(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ms"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn err(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

fn warning(position: usize, token: &str, taken: bool) -> String {
    format!(
        "warning: argument {position} ({} characters) looks like a secret (an ms1 card or share); it is now \
         in your shell history. It was {}taken as ms1 input",
        token.chars().count(),
        if taken { "" } else { "not " }
    )
}

fn assert_no_piece(e: &str, what: &str) {
    for s in [S1, S2, CARD] {
        for w in s.as_bytes().windows(8).skip(4) {
            let w = std::str::from_utf8(w).unwrap();
            assert!(!e.contains(w), "{what}: a piece of a string is shown");
        }
    }
}

/// `args` with `token` at `position` (counting `ms` as 0) is warned about and gets the history block.
fn warned(args: &[&str], position: usize, token: &str, surface: &str, taken: bool) -> Output {
    let o = ms(args);
    let e = err(&o);
    let what = format!("{surface} {:?}", token.replace(|c: char| c != '\n', "."));
    assert!(e.contains(&warning(position, token, taken)), "{what}: {e}");
    let block = history_text::text(&format!("ms {surface}"), std::env::consts::OS).join("\n      ");
    assert!(e.contains(&format!("      {block}\n")), "{what}: {e}");
    assert_eq!(e.contains(BROKEN), token.contains('\n'), "{what}: {e}");
    assert_no_piece(&e, &what);
    o
}

#[test]
fn two_strings_in_one_argument_are_warned_by_every_reader() {
    for join in JOINERS {
        for (a, b) in [(S1, S2), (CARD, CARD), (S1, CARD)] {
            let t = format!("{a}{join}{b}");
            for verb in [
                "combine", "decode", "inspect", "verify", "derive", "hashlock",
            ] {
                let o = warned(&[verb, &t], 2, &t, verb, true);
                assert_eq!(o.status.code(), Some(2), "{verb}: {}", err(&o));
                assert!(
                    err(&o).contains("holds 2 ms1 strings"),
                    "{verb}: {}",
                    err(&o)
                );
                assert!(
                    err(&o).contains("error: one argument "),
                    "{verb}: {}",
                    err(&o)
                );
            }
        }
    }
}

#[test]
fn the_override_is_taken_as_for_a_single_string() {
    let t = format!("{S1} {S2}");
    for verb in ["combine", "decode"] {
        let o = warned(&[verb, "--allow-argv-secret", &t], 3, &t, verb, true);
        assert_eq!(o.status.code(), Some(2), "{}", err(&o));
        assert!(err(&o).contains("holds 2 ms1 strings"), "{}", err(&o));
    }
}

/// `repair --ms1` with one string is accepted and warned; two in one argument were refused (exit 8).
#[test]
fn repair_ms1_flag_is_the_same_as_for_a_single_string() {
    let t = format!("{CARD} {CARD}");
    let o = warned(&["repair", "--ms1", &t], 3, &t, "repair", true);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));
    let eq = format!("--ms1={t}");
    let o = warned(&["repair", &eq], 2, &eq, "repair", true);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));
}

/// A string with other text around it is warned too.
#[test]
fn one_string_among_other_text_is_warned() {
    for t in [
        format!("share 1: {S1}"),
        format!("'{S1}'"),
        format!("{S1};"),
        format!("x/{}", S1.to_uppercase()),
        format!("card ms10e ntrsq {}", &CARD[10..]),
        format!("{S1} {}", &S2[..20]),
    ] {
        warned(&["decode", &t], 2, &t, "decode", true);
    }
}

/// A verb that takes no ms1 card warns as it does for one string, and does not take it.
#[test]
fn a_verb_without_an_ms1_reader_warns_the_same() {
    let t = format!("{CARD} {CARD}");
    for (verb, args) in [
        ("encode", vec!["encode", t.as_str()]),
        ("split", vec!["split", t.as_str()]),
        ("vectors", vec!["vectors", t.as_str()]),
    ] {
        let o = warned(&args, 2, &t, verb, false);
        assert_eq!(o.status.code(), Some(64), "{verb}: {}", err(&o));
    }
}

/// A short piece of a string is not a string.
#[test]
fn a_fragment_is_not_warned() {
    for t in [&S1[..47], "ms1-2026-08-23-backup.txt", "ms1 and ms1"] {
        let o = ms(&["decode", t]);
        assert!(!err(&o).contains("warning: argument"), "{}", err(&o));
    }
}
