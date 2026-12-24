//! An unknown BIP-39 word is named by its number counted from 1, the way a
//! holder counts the words on a plate.

use assert_cmd::Command;
use predicates::prelude::*;

/// `ms derive --phrase -` with a wrong first word: `word number 1`, exit 2.
#[test]
fn derive_names_a_wrong_first_word_as_number_1() {
    let phrase = "abandn abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    Command::cargo_bin("ms")
        .unwrap()
        .args(["derive", "--phrase", "-"])
        .write_stdin(phrase.to_string())
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "error: unknown BIP-39 word: word number 1 is not in the selected wordlist (counted from 1; did you pick the right --language?)",
        ));
}

/// `ms encode --phrase -` with a wrong last word: `word number 12`, exit 2.
/// The wrong word itself is part of a secret and is not printed.
#[test]
fn encode_names_a_wrong_twelfth_word_as_number_12() {
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abuot";
    Command::cargo_bin("ms")
        .unwrap()
        .args(["encode", "--phrase", "-"])
        .write_stdin(phrase.to_string())
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "error: unknown BIP-39 word: word number 12 is not in the selected wordlist (counted from 1; did you pick the right --language?)",
        ))
        .stderr(predicate::str::contains("abuot").not());
}
