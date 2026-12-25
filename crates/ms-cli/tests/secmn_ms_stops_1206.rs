//! architect-secmn-stops-ms-1206 rows: FL (ms-argv-flaglike-passphrase-echo),
//! R8 (fixdoc-bh-ms-argv-r8-echo + review-ms-argv-r1-out-material-name), E6
//! (ms-unquoted-phrase-argv). Each runs the built `ms` in its own tempdir.

use assert_cmd::Command;
use std::path::Path;

const P12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const HEX: &str = "00000000000000000000000000000000";
const POS: &str = "on ARGV (arguments count from 0, and 0 is `ms` itself)";

struct Out {
    rc: i32,
    out: String,
    err: String,
}

fn run_in(dir: &Path, args: &[&str], stdin: &str) -> Out {
    let o = Command::cargo_bin("ms")
        .unwrap()
        .current_dir(dir)
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap();
    Out {
        rc: o.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn run(args: &[&str]) -> Out {
    let d = tempfile::tempdir().unwrap();
    run_in(d.path(), args, "")
}

fn words() -> Vec<&'static str> {
    P12.split(' ').collect()
}

// ---- FL: a flag-shaped secret value is named by position, never quoted ----

#[test]
fn fl1_flaglike_passphrase_not_echoed() {
    let o = run(&[
        "encode",
        "--allow-argv-secret",
        "--passphrase",
        "-hunter2",
        "--phrase",
        P12,
    ]);
    assert_eq!(o.rc, 64, "{}", o.err);
    assert!(o.out.is_empty(), "{}", o.out);
    assert!(!o.err.contains("hunter2"), "value echoed: {}", o.err);
    assert!(
        o.err.contains(&format!(
            "error: --passphrase was given argument 4 {POS}, which is a flag and not a value."
        )),
        "{}",
        o.err
    );
}

#[test]
fn fl2_flaglike_phrase_not_echoed() {
    let o = run(&["encode", "--allow-argv-secret", "--phrase", "-abandonx"]);
    assert_eq!(o.rc, 64, "{}", o.err);
    assert!(!o.err.contains("abandonx"), "value echoed: {}", o.err);
    assert!(
        o.err.contains(&format!(
            "--phrase was given argument 4 {POS}, which is a flag"
        )),
        "{}",
        o.err
    );
}

// ---- R8: a phrase/hex-shaped --in/--out value under the override is named ----

fn named(flag: &str, n: usize, v: &str) -> String {
    format!(
        "the {flag} value (argument {n}, {} characters)",
        v.chars().count()
    )
}

#[test]
fn r8_1_override_phrase_in_value_named() {
    let o = run(&["decode", "--allow-argv-secret", "--in", P12]);
    assert_eq!(o.rc, 32, "{}", o.err);
    assert!(!o.err.contains("abandon"), "value echoed: {}", o.err);
    assert!(
        o.err.contains(&format!(
            "error: failed to read {}: ",
            named("--in", 4, P12)
        )),
        "{}",
        o.err
    );
}

#[test]
fn r8_2_override_hex_in_equals_value_named() {
    let tok = format!("--in={HEX}");
    let o = run(&["decode", "--allow-argv-secret", &tok]);
    assert_eq!(o.rc, 32, "{}", o.err);
    assert!(!o.err.contains(HEX), "value echoed: {}", o.err);
    assert!(
        o.err.contains(&format!(
            "error: failed to read the --in value (argument 3, {} characters): ",
            tok.chars().count()
        )),
        "{}",
        o.err
    );
}

/// S3 accepted (Q1(b) rule): the file is written under the name given; no
/// stream repeats the name.
#[test]
fn r8_3_override_phrase_out_used_as_path_not_echoed() {
    let d = tempfile::tempdir().unwrap();
    let o = run_in(
        d.path(),
        &["encode", "--allow-argv-secret", "--hex", "-", "--out", P12],
        &format!("{HEX}\n"),
    );
    assert_eq!(o.rc, 0, "{}", o.err);
    assert!(d.path().join(P12).is_file());
    assert!(!o.err.contains("abandon abandon"), "{}", o.err);
    assert!(!o.out.contains("abandon abandon"), "{}", o.out);
}

#[test]
fn r8_4_override_hex_out_write_failure_named() {
    let d = tempfile::tempdir().unwrap();
    let h64 = HEX.repeat(2);
    std::fs::create_dir(d.path().join(&h64)).unwrap();
    let o = run_in(
        d.path(),
        &["encode", "--allow-argv-secret", "--hex", "-", "--out", &h64],
        &format!("{HEX}\n"),
    );
    assert_ne!(o.rc, 0, "{}", o.err);
    assert!(!o.err.contains(&h64), "value echoed: {}", o.err);
    assert!(o.err.contains(&named("--out", 6, &h64)), "{}", o.err);
}

/// Control: an ordinary path is named by its flag, never shown (MSE-W2,
/// architect tools-clap-echo-1208).
#[test]
fn r8_5_override_ordinary_in_path_named_by_flag() {
    let o = run(&["decode", "--allow-argv-secret", "--in", "nosuch.txt"]);
    assert_eq!(o.rc, 32, "{}", o.err);
    assert!(!o.err.contains("nosuch"), "{}", o.err);
    assert!(
        o.err.contains("error: failed to read the --in file: "),
        "{}",
        o.err
    );
}

// ---- E6: twelve or more consecutive BIP-39 words on argv ----

#[test]
fn e6_1_unquoted_phrase_refused_positions_only() {
    let mut a = vec!["encode"];
    a.extend(words());
    let o = run(&a);
    assert_eq!(o.rc, 8, "{}", o.err);
    assert!(o.out.is_empty(), "{}", o.out);
    assert!(!o.err.contains("abandon"), "a word was echoed: {}", o.err);
    assert!(
        o.err.contains(&format!(
            "ms: arguments 2 through 13 {POS} are a BIP-39 mnemonic.\n"
        )),
        "{}",
        o.err
    );
    assert!(o.err.contains("--phrase -"), "channel line: {}", o.err);
}

#[test]
fn e6_2_normalised_and_after_flags() {
    let up: Vec<String> = words()
        .iter()
        .map(|w| format!(" {}", w.to_uppercase()))
        .collect();
    let mut a = vec!["derive", "--account", "0"];
    a.extend(up.iter().map(String::as_str));
    let o = run(&a);
    assert_eq!(o.rc, 8, "{}", o.err);
    assert!(
        o.err.contains(&format!("arguments 4 through 15 {POS} are")),
        "{}",
        o.err
    );
}

#[test]
fn e6_3_other_list_and_no_verb() {
    // French list: `abaisser` is not an English word.
    let mut a = vec![];
    a.extend(std::iter::repeat("abaisser").take(12));
    let o = run(&a);
    assert_eq!(o.rc, 8, "{}", o.err);
    assert!(!o.err.contains("abaisser"), "{}", o.err);
    assert!(
        o.err.contains(&format!("arguments 1 through 12 {POS} are")),
        "{}",
        o.err
    );
}

/// Control: eleven words, or two runs split by a non-word, are not a phrase.
#[test]
fn e6_4_short_runs_not_refused() {
    let mut a = vec!["encode"];
    a.extend(words().into_iter().take(11));
    assert_ne!(run(&a).rc, 8);
    let mut a = vec!["encode"];
    a.extend(words().into_iter().take(6));
    a.push("--json");
    a.extend(words().into_iter().take(6));
    assert_ne!(run(&a).rc, 8);
}

/// Under the override the run is one admitted positional, as a quoted phrase
/// is: clap sees `-`, never a word.
#[test]
fn e6_5_override_run_is_one_positional() {
    for verb in ["encode", "decode"] {
        let mut a = vec![verb, "--allow-argv-secret"];
        a.extend(words());
        let un = run(&a);
        let quoted = run(&[verb, "--allow-argv-secret", P12]);
        assert!(
            !un.err.contains("abandon"),
            "{verb}: a word was echoed: {}",
            un.err
        );
        assert_eq!(
            (un.rc, &un.out, &un.err),
            (quoted.rc, &quoted.out, &quoted.err),
            "{verb}"
        );
    }
}

#[test]
fn e6_6_verb_at_argv1_not_counted() {
    for verb in ["combine", "split"] {
        let mut a = vec![verb];
        a.extend(words());
        let o = run(&a);
        assert_eq!(o.rc, 8, "{verb}: {}", o.err);
        assert!(
            o.err.contains(&format!("arguments 2 through 13 {POS} are")),
            "{verb}: {}",
            o.err
        );
        let mut b = vec![verb];
        b.extend(words().into_iter().take(11));
        assert_ne!(run(&b).rc, 8, "{verb}: verb counted toward the run");
    }
}

// ---- ms-unquoted-phrase-nfc-escapes: composed (NFC) words, as typed ----

#[test]
fn secmn_ms_unquoted_phrase_window_nfc_input() {
    use unicode_normalization::UnicodeNormalization;
    for lang in [
        bip39::Language::Korean,
        bip39::Language::Spanish,
        bip39::Language::French,
        bip39::Language::Japanese,
    ] {
        // Twelve list words whose stored (NFD) bytes differ from the NFC form
        // a holder types.
        let words: Vec<String> = lang
            .word_list()
            .iter()
            .map(|w| w.nfc().collect::<String>())
            .filter(|w| lang.find_word(w).is_none())
            .take(12)
            .collect();
        assert_eq!(words.len(), 12, "{lang:?}");
        let mut a: Vec<&str> = vec!["encode"];
        a.extend(words.iter().map(String::as_str));
        let o = run(&a);
        assert_eq!(o.rc, 8, "{lang:?} stderr: {}", o.err);
        assert!(
            o.err.contains(&format!(
                "ms: arguments 2 through 13 {POS} are a BIP-39 mnemonic.\n"
            )),
            "{lang:?} stderr: {}",
            o.err
        );
        assert!(
            words.iter().all(|w| !o.err.contains(w.as_str())),
            "{lang:?} echoed a word"
        );
    }
}

#[test]
fn secmn_ms_quoted_phrase_nfc_input() {
    use unicode_normalization::UnicodeNormalization;
    for lang in [
        bip39::Language::Korean,
        bip39::Language::Spanish,
        bip39::Language::French,
    ] {
        let phrase: String = lang
            .word_list()
            .iter()
            .map(|w| w.nfc().collect::<String>())
            .filter(|w| lang.find_word(w).is_none())
            .take(12)
            .collect::<Vec<_>>()
            .join(" ");
        let o = run(&["repair", phrase.as_str()]);
        assert_eq!(o.rc, 8, "{lang:?} stderr: {}", o.err);
        assert!(
            !o.err.contains(phrase.split(' ').next().unwrap()),
            "{lang:?} echoed"
        );
    }
}
