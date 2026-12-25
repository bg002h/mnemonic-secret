//! The mends of the `ms` deep read of 2026-12-25. Published test patterns only.

use assert_cmd::Command;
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

/// `s` with the characters at `at` replaced by `?`.
fn unreadable(s: &str, at: &[std::ops::Range<usize>]) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| {
            if at.iter().any(|r| r.contains(&i)) {
                '?'
            } else {
                c
            }
        })
        .collect()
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
        let damaged = unreadable(ZERO_CARD, &[9..9 + n]);
        let o = ms(&["repair", "--ms1", "-"], &damaged);
        assert_eq!(o.status.code(), Some(2), "{n}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{n}");
        assert_eq!(err_s(&o), format!("error: {}\n", long_gap_text(n)));
    }
}

#[test]
fn repair_long_gap_json_keeps_kind_and_details() {
    let damaged = unreadable(ZERO_CARD, &[9..19]);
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
        ("14 in a row", unreadable(ZERO_CARD, &[9..23])),
        ("9 in two runs", unreadable(ZERO_CARD, &[9..14, 20..24])),
        (
            "9 in a row and 1 more",
            unreadable(ZERO_CARD, &[9..18, 30..31]),
        ),
    ] {
        let o = ms(&["repair", "--ms1", "-"], &damaged);
        assert_eq!(o.status.code(), Some(2), "{name}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{name}");
        assert_eq!(err_s(&o), format!("error: {UNCORRECTABLE}\n"), "{name}");
    }
}
