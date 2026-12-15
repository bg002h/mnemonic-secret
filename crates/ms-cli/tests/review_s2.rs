//! Proposed tests from review-ms78-s2-1214 (new file `crates/ms-cli/tests/review_s2.rs`).
//! Each test names the plant it catches; each passes on 8c12fc1d and fails on the plant.
//! Fixtures are signet-only test material.

use assert_cmd::Command;
use std::process::Output;

const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const JA52: &str = "ms10entrsqgqsqqqqqqqqqqqqqqqqqxqqqqqqqqj9tawneveyd9j";
const PLATE: &str = "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";
const PL76: &str = "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqxqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";
const ADV: &str = "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only\n";

fn ms_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .current_dir(dir)
        .args(args)
        .write_stdin(format!("{stdin}\n"))
        .output()
        .unwrap()
}

fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn no_card_length(n: usize, list: &str) -> String {
    format!(
        "error: {n} characters is not a length this card can have ({list}): a character is extra or missing (look for a correction mark)\n"
    )
}

/// Plants B5 (`card_lengths` reads the prefix without lower-casing it) and B5b (the payload
/// symbols are read without lower-casing): an all-upper card (a QR or an engraving read back) one
/// character short or long names the wrong-length text with its OWN kind's list. On the plants the
/// text is the `uncorrectable` one, which tells the reader to look for substitutions, not for the
/// extra or missing character.
#[test]
fn upper_case_wrong_length_cards_name_their_own_kinds_lengths() {
    let d = tempfile::tempdir().unwrap();
    let mut c51 = ZERO_CARD.to_string();
    c51.insert(c51.len() - 1, 'x');
    let cases = [
        (c51.to_ascii_uppercase(), 51, "50, 56, 62, 69 or 75"),
        (JA52.to_ascii_uppercase(), 52, "51, 58, 64, 70 or 77"),
        (PL76.to_ascii_uppercase(), 76, "75"),
    ];
    for (card, n, list) in &cases {
        assert_eq!(card.len(), *n);
        let o = ms_in(d.path(), &["repair", "--ms1", "-"], card);
        assert_eq!(o.status.code(), Some(2), "{card}: {}", err_s(&o));
        assert_eq!(err_s(&o), no_card_length(*n, list), "{card}");
    }
}

/// Plant C-decode-preadvF (the advisory of `emit_preimage` removed): a hashlock plate decoded to
/// the terminal or a pipe prints the preimage on stdout, so the stdout-carries-a-secret line is on
/// stderr; with `--out FILE` it is not.
#[test]
fn decode_of_a_plate_carries_the_advisory_only_when_stdout_has_the_preimage() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(d.path(), &["decode"], PLATE);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("preimage:  "));
    assert!(err_s(&o).contains(ADV), "{}", err_s(&o));

    let o = ms_in(d.path(), &["decode", "--out", "p.txt"], PLATE);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("preimage:  "));
    assert!(!err_s(&o).contains("warning: stdout"), "{}", err_s(&o));
}

/// Plant C-decode-pwrite (`let _ = o.write(..)` on the preimage path): a failed `--out` write of
/// a plate is exit 32 with the write-failure text, never exit 0 with the file missing.
#[test]
fn decode_of_a_plate_into_an_unwritable_out_is_a_write_failure() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(d.path(), &["decode", "--out", "nodir/p.txt"], PLATE);
    assert_eq!(o.status.code(), Some(32), "{}", err_s(&o));
    assert!(o.stdout.is_empty());
    assert!(
        err_s(&o).contains("ms: cannot write the output: "),
        "{}",
        err_s(&o)
    );
    assert!(!d.path().join("nodir").exists());
}

/// Plants C-repair-exist and C-hashlock-exist (the early BRIAN-1 refusal removed; the late
/// exclusive create still refuses a valid input): the refusal comes before the input is read, so
/// an existing `--out` with bad input on stdin is exit 8 and not the input's own error.
#[test]
fn existing_out_is_refused_before_repair_and_hashlock_read_their_input() {
    for (verb, args) in [
        ("repair", vec!["repair", "--ms1", "-", "--out", "o.txt"]),
        (
            "hashlock",
            vec![
                "hashlock", "--hex", "-", "--kind", "sha256", "--out", "o.txt",
            ],
        ),
    ] {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("o.txt"), "old\n").unwrap();
        let o = ms_in(d.path(), &args, "not an input at all");
        assert_eq!(o.status.code(), Some(8), "{verb}: {}", err_s(&o));
        assert_eq!(
            err_s(&o),
            format!("error: the --out file already exists; ms {verb} will not overwrite it (choose another file, or add --replace to overwrite it)\n"),
            "{verb}"
        );
        assert_eq!(
            std::fs::read_to_string(d.path().join("o.txt")).unwrap(),
            "old\n"
        );
    }
}
