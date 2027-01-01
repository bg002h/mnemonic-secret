//! The text about a secret in the shell history, held word for word. No step edits the main history
//! by itself: a person takes the command out. On macOS one step deletes the copies that Terminal
//! keeps for each window. The same text is that of `remedy::history_purge_block` of mnemonic-io-lib
//! after 0.1.7, whose tests run the printed lines in bash, zsh and fish. Published test words only.

use std::process::{Command, Stdio};

mod history_text;

const TOOL: &str = "ms";
const BIN: &str = env!("CARGO_BIN_EXE_ms");

/// The seed card of the published all-`abandon` entropy.
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// The published all-`abandon` phrase.
const PHRASE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

/// Said in front of the block for an argument with a line break.
const BROKEN: &str = "A line break was typed inside that argument, so bash and zsh keep the command on more than one line: delete every one of them.";

/// The block as it is printed for the command `words`, six blanks in from the margin.
fn printed(words: &str) -> String {
    history_text::text(words, std::env::consts::OS)
        .iter()
        .fold(String::new(), |all, l| all + "      " + l + "\n")
}

fn stderr(args: &[&str], code: i32) -> String {
    let out = Command::new(BIN)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let e = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(code), "{e}");
    e
}

/// None of the old steps and sentences is printed.
fn has_no_old_text(e: &str) {
    // As a word: "Refused" holds the letters.
    assert!(
        e.split(|c: char| !c.is_ascii_alphanumeric())
            .all(|w| w != "sed"),
        "\"sed\" in:\n{e}"
    );
    for gone in [
        "clear-session",
        "history -c",
        "fc -",
        ".clean",
        "TO PURGE",
        "Then look at your history",
        "BROADLY",
        "The first word of this invocation",
    ] {
        assert!(!e.contains(gone), "{gone:?} in:\n{e}");
    }
}

/// The block follows an empty line, once.
fn holds(e: &str, words: &str) {
    assert_eq!(e.matches("If your zsh history file").count(), 1);
    let want = format!("\n\n{}", printed(words));
    assert!(e.contains(&want), "expected:\n{want}\nin:\n{e}");
    assert_eq!(
        e.matches("IN ITS HISTORY").count(),
        1,
        "the block is printed once:\n{e}"
    );
    assert!(!e.contains("A line break was typed"), "{e}");
    has_no_old_text(e);
}

#[test]
fn the_history_steps_are_the_printed_text_for_a_verb() {
    holds(&stderr(&["decode", CARD], 0), &format!("{TOOL} decode"));
}

#[test]
fn a_refused_phrase_gets_the_printed_text() {
    holds(
        &stderr(&["encode", "--phrase", PHRASE], 8),
        &format!("{TOOL} encode"),
    );
}

/// A verb that is not one of the tool's is never put into the text.
#[test]
fn the_history_steps_name_the_tool_alone_without_a_verb() {
    let warned = stderr(&[CARD], 64);
    holds(&warned, TOOL);
    assert!(
        warned.contains("        `ms inspect -` or `ms decode -` (stdin)\n\n"),
        "{warned}"
    );
    let refused = stderr(&["encoed", "--phrase", PHRASE], 8);
    holds(&refused, TOOL);
    assert!(!refused.contains("encoed"), "{refused}");
}

#[test]
fn a_refused_token_with_a_line_break_is_told_to_delete_every_line() {
    let broken = PHRASE.replacen(' ', "\n", 1);
    let joined = format!("--phrase={broken}");
    // The phrase unquoted, one word to an argument, with the break inside the second.
    let mut unquoted = vec!["encode"];
    unquoted.extend(PHRASE.split(' '));
    unquoted[2] = "abandon\n";
    for args in [
        vec!["encode", "--phrase", broken.as_str()],
        vec!["encode", joined.as_str()],
        vec!["encode", broken.as_str()],
        unquoted,
    ] {
        let e = stderr(&args, 8);
        let want = format!("\n\n      {BROKEN}\n{}", printed("ms encode"));
        assert!(e.contains(&want), "expected:\n{want}\nin:\n{e}");
        assert_eq!(e.matches(BROKEN).count(), 1, "{e}");
        has_no_old_text(&e);
    }
}

/// An ms1 card with a line break beside a refused phrase, with one or without: the sentence is
/// said once, in front of the steps.
#[test]
fn the_line_break_sentence_is_printed_once_before_the_steps() {
    let card = format!("{}\n{}", &CARD[..10], &CARD[10..]);
    let broken = PHRASE.replacen(' ', "\n", 1);
    for phrase in [broken.as_str(), PHRASE] {
        let e = stderr(&["encode", &card, "--phrase", phrase], 8);
        let want = format!("\n\n      {BROKEN}\n{}", printed("ms encode"));
        assert!(e.contains(&want), "expected:\n{want}\nin:\n{e}");
        assert_eq!(e.matches(BROKEN).count(), 1, "{e}");
        assert_eq!(e.matches("IN ITS HISTORY").count(), 1, "{e}");
    }
}
