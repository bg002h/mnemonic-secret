//! The mends of the `ms` deep read of 2026-12-25. Published test patterns only.

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};
use ms_codec::{encode_shares, Payload, Tag, Threshold};
use std::process::Output;

/// The all-zero 128-bit entropy card (50 characters).
const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// Run `ms <args>` with `stdin` on the private channel.
fn ms(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .args(args)
        .write_stdin(format!("{stdin}\n"))
        .output()
        .unwrap()
}

fn out_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// `s` with the characters of each `(from, to)` run (`to` excluded) replaced by `?`.
fn unreadable(s: &str, at: &[(usize, usize)]) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| {
            if at.iter().any(|&(from, to)| (from..to).contains(&i)) {
                '?'
            } else {
                c
            }
        })
        .collect()
}

/// A fresh `k`-of-`n` set over 16 zero bytes.
fn share_set(k: u8, n: usize) -> Vec<String> {
    encode_shares(
        Tag::ENTR,
        Threshold::new(k).unwrap(),
        n,
        &Payload::Entr(vec![0; 16]),
    )
    .unwrap()
}

/// `share` with one data character changed.
fn damaged(share: &str) -> String {
    let at = 20;
    let new = if &share[at..=at] == "q" { "p" } else { "q" };
    format!("{}{new}{}", &share[..at], &share[at + 1..])
}

fn notes(o: &Output) -> Vec<String> {
    err_s(o)
        .lines()
        .filter(|l| l.starts_with("note: "))
        .map(str::to_string)
        .collect()
}

fn bad_checksum_note(i: usize, n: usize) -> String {
    format!(
        "note: share {i} of {n} does not pass its checksum; `ms repair --in FILE` (that share \
         alone, in FILE) can propose a correction, as an unverified candidate"
    )
}

fn combine(shares: &[String], extra: &[&str]) -> Output {
    let mut args = vec!["combine", "-"];
    args.extend_from_slice(extra);
    ms(&args, &shares.join("\n"))
}

// --- ms-encode-capital-word-language-hint ---

fn capital_line(word: usize) -> String {
    format!(
        "error: unknown BIP-39 word: word number {word} has a capital letter (counted from 1; type \
         the words in lower case)\n"
    )
}

#[test]
fn encode_names_the_capital_in_a_word() {
    let good = format!("{}about", "abandon ".repeat(11));
    let split = &["split", "--phrase", "-", "-k", "2", "-n", "3"][..];
    let encode = &["encode", "--phrase", "-"][..];
    for (args, phrase, word) in [
        (encode, good.replacen("abandon", "Abandon", 1), 1),
        (encode, good.to_uppercase(), 1),
        (encode, good.replacen("about", "About", 1), 12),
        (split, good.replacen("abandon", "Abandon", 1), 1),
    ] {
        let o = ms(args, &phrase);
        assert_eq!(o.status.code(), Some(2), "{phrase}: {}", err_s(&o));
        assert_eq!(err_s(&o), capital_line(word), "{phrase}");
        assert_eq!(out_s(&o), "", "{phrase}");
    }
    let o = ms(
        &["encode", "--phrase", "-", "--json"],
        &good.replacen("abandon", "Abandon", 1),
    );
    assert_eq!(o.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Bip39", "{v}");
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn encode_keeps_the_language_hint_when_the_capital_is_not_the_fault() {
    let good = format!("{}about", "abandon ".repeat(11));
    let old =
        "is not in the selected wordlist (counted from 1; did you pick the right --language?)";
    for (args, phrase) in [
        (
            &["encode", "--phrase", "-"][..],
            good.replacen("abandon", "Abandn", 1),
        ),
        (
            &["encode", "--phrase", "-", "--language", "japanese"][..],
            good.replacen("abandon", "Abandon", 1),
        ),
        (
            &["encode", "--phrase", "-"][..],
            good.replacen("abandon", "abandn", 1)
                .replacen("about", "About", 1),
        ),
    ] {
        let o = ms(args, &phrase);
        assert_eq!(o.status.code(), Some(2), "{phrase}: {}", err_s(&o));
        assert!(err_s(&o).contains(old), "{phrase}: {}", err_s(&o));
    }
}

// --- ms-env-name-echoed ---

#[test]
fn env_name_rejected_is_not_printed() {
    let phrase = format!("{}about", "abandon ".repeat(11));
    for name in ["my_pp", "correct horse", "Tr3zor!", "1ABC", ""] {
        let value = format!("@env:{name}");
        let o = Command::cargo_bin("ms")
            .unwrap()
            .args(["derive", "-", "--passphrase", &value])
            .env("my_pp", "x")
            .write_stdin(phrase.clone())
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(64), "{name:?}: {}", err_s(&o));
        assert_eq!(
            err_s(&o),
            "error: --passphrase: invalid env-var name after @env: (it must be capitals, digits \
             and `_`, not beginning with a digit; it is not repeated here)\n",
            "{name:?}"
        );
        assert_eq!(out_s(&o), "", "{name:?}");
    }
}

// --- ms-combine-damaged-share-not-told-to-omit ---

#[test]
fn combine_damaged_share_is_named_to_leave_out() {
    let set = share_set(2, 3);
    let given = [set[0].clone(), damaged(&set[1]), set[2].clone()];
    let expected = [
        bad_checksum_note(2, 3),
        "note: the other shares are enough without share 2: leave share 2 out and run \
         `ms combine` again"
            .to_string(),
    ];
    for extra in [&[][..], &["--json"][..]] {
        let o = combine(&given, extra);
        assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
        assert_eq!(notes(&o), expected, "{extra:?}");
        // Nothing is dropped by ms itself: no secret comes out.
        assert!(!out_s(&o).contains("abandon"), "{extra:?}");
        assert!(!out_s(&o).contains("\"phrase\""), "{extra:?}");
    }
    let o = combine(&[set[0].clone(), set[2].clone()], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
}

#[test]
fn combine_every_damaged_share_is_named_to_leave_out() {
    let set = share_set(2, 5);
    for (bad, which) in [
        (&[0, 2][..], "shares 1 and 3"),
        (&[0, 2, 3][..], "shares 1, 3 and 4"),
    ] {
        let mut given = set.clone();
        for &i in bad {
            given[i] = damaged(&set[i]);
        }
        let o = combine(&given, &[]);
        assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
        assert_eq!(
            notes(&o).last().unwrap(),
            &format!(
                "note: the other shares are enough without {which}: leave {which} out and run \
                 `ms combine` again"
            )
        );
    }
}

#[test]
fn combine_share_of_a_wrong_length_is_named_to_leave_out() {
    let set = share_set(2, 3);
    let short = set[0][..set[0].len() - 1].to_string();
    let o = combine(&[short, set[1].clone(), set[2].clone()], &[]);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(
        notes(&o).last().unwrap(),
        "note: the other shares are enough without share 1: leave share 1 out and run \
         `ms combine` again"
    );
}

#[test]
fn combine_says_nothing_to_leave_out_when_the_others_are_not_enough() {
    let set = share_set(2, 3);
    let three = share_set(3, 4);
    let other = share_set(2, 3);
    for (name, given) in [
        ("one good of k=2", vec![set[0].clone(), damaged(&set[1])]),
        (
            "two good of k=3",
            vec![three[0].clone(), damaged(&three[1]), three[2].clone()],
        ),
        (
            "the good shares are of two sets",
            vec![set[0].clone(), damaged(&set[1]), other[2].clone()],
        ),
        (
            "the same good share twice",
            vec![set[0].clone(), damaged(&set[1]), set[0].clone()],
        ),
    ] {
        let o = combine(&given, &[]);
        assert_eq!(o.status.code(), Some(2), "{name}: {}", err_s(&o));
        assert!(!err_s(&o).contains("leave"), "{name}: {}", err_s(&o));
    }
}

/// Share `index` of the 2-of-N set "tst7" with first payload byte 0 (an entropy secret) and `fill`
/// for the other 16. Two shares fix a set, so a third of another fill is of another set.
fn share_at(index: char, fill: u8) -> String {
    let mut data = vec![fill; 17];
    data[0] = 0;
    Codex32String::from_seed("ms", 2, "tst7", Fe::from_char(index).unwrap(), &data)
        .unwrap()
        .to_string()
}

/// Two shares of one set and one of another with the same id: the first share and the foreign one
/// combine, to a secret of neither set. The damaged share shows it, so nothing is to be left out.
#[test]
fn combine_names_no_share_that_contradicts_the_others() {
    let (a, b, foreign) = (share_at('p', 0), share_at('z', 0x11), share_at('r', 0x22));
    let o = combine(&[a.clone(), foreign.clone()], &[]);
    assert_eq!(o.status.code(), Some(0), "the mix combines: {}", err_s(&o));
    for given in [
        [a.clone(), damaged(&b), foreign.clone()],
        [
            foreign.to_uppercase(),
            a.to_uppercase(),
            damaged(&b).to_uppercase(),
        ],
        // The same place in the set, another text.
        [a.clone(), damaged(&share_at('r', 0x11)), foreign.clone()],
        // More than `ms repair` corrects.
        [a.clone(), unreadable(&b, &[(30, 43)]), foreign.clone()],
        [a.clone(), b[..b.len() - 1].to_string(), foreign.clone()],
        // A copy of a share that is there says nothing about the other one.
        [a.clone(), damaged(&a), foreign.clone()],
    ] {
        let o = combine(&given, &[]);
        assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
        assert_eq!(notes(&o).len(), 1, "{}", err_s(&o));
        assert!(!err_s(&o).contains("leave"), "{}", err_s(&o));
        assert_eq!(out_s(&o), "");
    }
}

/// Exactly K shares stay: a badly damaged one still shows that they are of its set. More than K
/// stay: they check each other, whatever the damaged one is.
#[test]
fn combine_names_a_badly_damaged_share_and_one_the_others_outweigh() {
    let (a, b) = (share_at('p', 0), share_at('z', 0x11));
    let pair = [&a, &b].map(|s| Codex32String::from_string(s.clone()).unwrap());
    let c = Codex32String::interpolate_at(&pair, Fe::from_char('y').unwrap())
        .unwrap()
        .to_string();
    let foreign = damaged(&share_at('r', 0x22));
    for (given, place) in [
        (
            vec![a.clone(), b.clone(), unreadable(&c, &[(8, 14), (30, 40)])],
            3,
        ),
        (
            vec![format!("{}{}", &c[..20], &c[30..]), a.clone(), b.clone()],
            1,
        ),
        (vec![a.clone(), c.replacen("ms1", "ns1", 1), b.clone()], 2),
        (vec![foreign, a.clone(), b.clone(), c.clone()], 1),
    ] {
        let o = combine(&given, &[]);
        assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
        assert_eq!(
            notes(&o).last().unwrap(),
            &format!(
                "note: the other shares are enough without share {place}: leave share {place} out \
                 and run `ms combine` again"
            )
        );
    }
}

// --- ms-repair-long-gap-text-says-uncorrectable ---

const UNCORRECTABLE: &str = "uncorrectable: repair fixes up to 4 changed characters, or up to 8 characters marked '?' at known positions, not both";

fn long_gap_text(n: usize) -> String {
    format!(
        "{n} unreadable characters in a row: this version of ms does not do this repair \
         (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 codex32 \
         can correct up to 13 unreadable characters in a row: keep it."
    )
}

#[test]
fn repair_long_gap_says_the_plate_may_still_be_recoverable() {
    for n in [9, 13] {
        let damaged = unreadable(ZERO_CARD, &[(9, 9 + n)]);
        let o = ms(&["repair", "--ms1", "-"], &damaged);
        assert_eq!(o.status.code(), Some(2), "{n}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{n}");
        assert_eq!(err_s(&o), format!("error: {}\n", long_gap_text(n)));
    }
}

#[test]
fn repair_long_gap_json_keeps_kind_and_details() {
    let damaged = unreadable(ZERO_CARD, &[(9, 19)]);
    let o = ms(&["repair", "--ms1", "-", "--json"], &damaged);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "TooManyErrors");
    assert_eq!(v["error"]["details"], serde_json::json!({ "bound": 8 }));
    assert_eq!(v["error"]["message"], long_gap_text(10));
}

#[test]
fn repair_gap_outside_9_to_13_in_a_row_keeps_the_uncorrectable_text() {
    for (name, damaged) in [
        ("14 in a row", unreadable(ZERO_CARD, &[(9, 23)])),
        ("9 in two runs", unreadable(ZERO_CARD, &[(9, 14), (20, 24)])),
        (
            "9 in a row and 1 more",
            unreadable(ZERO_CARD, &[(9, 18), (30, 31)]),
        ),
    ] {
        let o = ms(&["repair", "--ms1", "-"], &damaged);
        assert_eq!(o.status.code(), Some(2), "{name}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{name}");
        assert_eq!(err_s(&o), format!("error: {UNCORRECTABLE}\n"), "{name}");
    }
}

#[test]
fn capital_hint_on_every_phrase_channel() {
    let phrase = format!("Abandon {}about", "abandon ".repeat(10));
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), &phrase).unwrap();
    for args in [
        &["encode", "--in", file.path().to_str().unwrap()][..],
        &["derive", "--phrase", "-"],
        &["verify", ZERO_CARD, "--phrase", "-"],
    ] {
        let o = ms(args, &phrase);
        let err = err_s(&o);
        assert_eq!(o.status.code(), Some(2), "{err}");
        assert!(
            err.contains("has a capital letter") && !err.contains("holds hex entropy"),
            "{args:?} {err}"
        );
    }
}

#[test]
fn valid_environment_name_is_never_repeated() {
    let name = "MS_TEST_UNSET_17";
    for value in [None, Some(""), Some(" leading"), Some("a\tb")] {
        let mut cmd = Command::cargo_bin("ms").unwrap();
        cmd.env_remove(name);
        if let Some(v) = value {
            cmd.env(name, v);
        }
        let o = cmd
            .args(["derive", "-", "--passphrase", &format!("@env:{name}")])
            .write_stdin(ZERO_CARD)
            .output()
            .unwrap();
        assert!(!err_s(&o).contains(name) && !out_s(&o).contains(name));
        if value.is_none() {
            assert_eq!(o.status.code(), Some(32));
        }
    }
}

#[test]
fn combine_does_not_offer_an_exhausted_repair() {
    let mut shares = share_set(2, 3);
    for i in 10..19 {
        let c = if &shares[0][i..=i] == "q" { "p" } else { "q" };
        shares[0].replace_range(i..=i, c);
    }
    for extra in [&[][..], &["--json"][..]] {
        let o = combine(&shares, extra);
        assert_eq!(o.status.code(), Some(2));
        assert!(err_s(&o).contains("more errors than"), "{}", err_s(&o));
        assert!(!format!("{}{}", err_s(&o), out_s(&o)).contains("may fix it"));
    }
}

#[test]
fn combine_still_offers_a_repair_that_can_work() {
    let mut shares = share_set(2, 3);
    let c = if &shares[0][10..=10] == "q" { "p" } else { "q" };
    shares[0].replace_range(10..=10, c);
    for extra in [&[][..], &["--json"][..]] {
        let o = combine(&shares, extra);
        assert_eq!(o.status.code(), Some(2));
        assert!(format!("{}{}", err_s(&o), out_s(&o)).contains("may fix it"));
    }
}

#[test]
fn repair_does_not_call_entropy_a_card() {
    let phrase = format!("{}about", "abandon ".repeat(11));
    for (value, label) in [
        (phrase, "BIP-39 mnemonic"),
        ("00".repeat(16), "raw hex entropy"),
    ] {
        for args in [
            vec!["repair".to_string(), "--ms1".to_string(), value.clone()],
            vec!["repair".to_string(), format!("--ms1={value}")],
        ] {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let o = ms(&args, "");
            let err = err_s(&o);
            assert_eq!(o.status.code(), Some(8));
            assert!(err.contains(label) && !err.contains(&value));
        }
    }
}

#[test]
fn encode_confirms_a_file_only_after_success() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("private-card");
    let args = ["encode", "--hex", "-", "--out", file.to_str().unwrap()];
    for success in [true, false] {
        let o = ms(&args, &"00".repeat(16));
        assert_eq!(o.status.success(), success);
        assert!(o.stdout.is_empty());
        assert_eq!(
            err_s(&o).contains("wrote the ms1 card to the --out file"),
            success
        );
        assert!(!err_s(&o).contains("private-card"));
    }
}

#[cfg(unix)]
#[test]
fn encode_does_not_claim_a_card_in_dev_null() {
    let o = ms(
        &["encode", "--hex", "-", "--out", "/dev/null"],
        &"00".repeat(16),
    );
    assert!(o.status.success(), "{}", err_s(&o));
    assert!(!err_s(&o).contains("wrote the ms1 card"), "{}", err_s(&o));
}
