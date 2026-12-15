//! Daybreak ms-1 (design/SPEC_daybreak_ms1.md, test file D): the printed texts, refusals and exit
//! codes of the MS-01..MS-18 decisions. Each phase's RED commit adds its rows here. Material rides
//! stdin (`-`) or a file, never argv, as the argv guard requires. Fixtures are signet-only test
//! material: `<C>` is the zero card, `<JA>` the Japanese Mnem card, `<PL>` the hashlock plate.

use assert_cmd::Command;
use ms_codec::{encode_shares, Payload, Tag, Threshold};
use std::process::Output;

/// `<C>`: the card of 16 zero bytes (`abandon` x11 + `about`).
const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
/// `<JA>`: the Japanese Mnem card.
const JA_CARD: &str = "ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j";
/// The 54-character string with a 39-character HRP and a 13-character data part (T37).
const LONG_HRP: &str = "laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x";

/// Run `ms <args>` with `stdin` on the private channel (one trailing newline added).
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

fn last_line(text: &str) -> &str {
    text.lines().last().unwrap_or("")
}

/// `s` with `ch` inserted before its last character.
fn with_char_before_last(s: &str, ch: char) -> String {
    let mut t = s.to_string();
    t.insert(s.len() - 1, ch);
    t
}

/// The `error: ` line of the 1.15 wrong-length text for `n` characters and the list `list`.
fn no_card_length(n: usize, list: &str) -> String {
    format!(
        "error: {n} characters is not a length this card can have ({list}): a character is extra or missing (look for a correction mark)\n"
    )
}

const UNCORRECTABLE: &str = "error: uncorrectable: repair fixes up to 4 changed characters, or up to 8 characters marked '?' at known positions, not both\n";

/// T37 (spec 1.13), plan row P2-04. Mutants: the panic mapped to exit 2 (text says 54 instead of
/// 13); `catch_unwind` around the parse. Plan leg of T37: the other verbs keep their base exit-2
/// texts (these pass on base; only the inspect line fails there).
#[test]
fn inspect_long_hrp_short_data_is_exit_2() {
    let o = ms(&["inspect", "-"], LONG_HRP);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(
        last_line(&err_s(&o)),
        "error: string length 13 not a valid codex32 length (need 48-93 short or 125-127 long)"
    );

    for args in [
        &["decode", "-"][..],
        &["verify", "-"][..],
        &["derive", "-"][..],
        &["hashlock", "--kind", "sha256", "--in", "-"][..],
    ] {
        let o = ms(args, LONG_HRP);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", err_s(&o));
        assert_eq!(
            last_line(&err_s(&o)),
            "error: string length 54 not in v0.1 set [50, 56, 62, 69, 75]",
            "{args:?}"
        );
    }
    let o = ms(&["repair", "--ms1", "-"], LONG_HRP);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(
        last_line(&err_s(&o)),
        "error: wrong HRP: got \"laaa\", expected \"ms\""
    );
}

/// T65 (spec 1.13), plan row P2-05. Mutant: as P2-04, on the combine path.
#[test]
fn combine_long_hrp_short_data_is_exit_2() {
    let o = ms(&["combine", "-"], LONG_HRP);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(
        last_line(&err_s(&o)),
        "error: string length 13 not a valid codex32 length (need 48-93 short or 125-127 long)"
    );
}

/// T38 (spec 1.14), plan row P2-07 and its plan leg. Mutants: corrects and prints (base: rc 20);
/// names the first upper-case letter, or the first lower-case one, instead of the first character
/// whose case differs from the first cased character.
#[test]
fn repair_refuses_mixed_case() {
    // `<C>` with its share-index `s` upper-cased and its last character substituted.
    let o = ms(
        &["repair", "--ms1", "-"],
        "ms10entrSqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p",
    );
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(
        err_s(&o),
        "error: mixed case at character 'S' (codex32 strings must be all-lower or all-upper)\n"
    );

    // Plan leg: `<C>` upper-cased, its 9th character the `s` lower-cased, last character `P`: the
    // first cased character is upper, so the character named is the lower-case `s`.
    let o = ms(
        &["repair", "--ms1", "-"],
        "MS10ENTRsQQQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7P",
    );
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(
        err_s(&o),
        "error: mixed case at character 's' (codex32 strings must be all-lower or all-upper)\n"
    );
}

/// T70 (spec 1.15, MS1-W4), plan row P2-13. Mutants: asks the length before correcting; counts the
/// bytes of a different string; JSON kind `TooManyErrors`.
#[test]
fn repair_names_a_wrong_length() {
    let c51 = with_char_before_last(ZERO_CARD, 'x');
    assert_eq!(c51.len(), 51);
    let list = "50, 56, 62, 69 or 75";
    let o = ms(&["repair", "--ms1", "-"], &c51);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), no_card_length(51, list));

    let c49 = &ZERO_CARD[..ZERO_CARD.len() - 1];
    assert_eq!(c49.len(), 49);
    let o = ms(&["repair", "--ms1", "-"], c49);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), no_card_length(49, list));

    let o = ms(&["repair", "--json", "--ms1", "-"], &c51);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"error\":{\"kind\":\"NoCardLength\",\"message\":\"51 characters is not a length this card can have (50, 56, 62, 69 or 75): a character is extra or missing (look for a correction mark)\",\"exit_code\":2,\"details\":{\"card_lengths\":[50,56,62,69,75],\"length\":51}}}\n"
    );
}

/// T71 (spec 1.15, MS1-W4), plan row P2-14. Mutants: one fixed list for every kind; the list of a
/// hash card for a seed card.
#[test]
fn repair_wrong_length_lists_the_kinds_lengths() {
    let ja52 = "ms10entrsqgqsqqqqqqqqqqqqqqqqqxqqqqqqqqj9tawneveyd9j";
    assert_eq!(ja52.len(), 52);
    let o = ms(&["repair", "--ms1", "-"], ja52);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), no_card_length(52, "51, 58, 64, 70 or 77"));

    let pl76 = "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqxqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";
    assert_eq!(pl76.len(), 76);
    let o = ms(&["repair", "--ms1", "-"], pl76);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), no_card_length(76, "75"));
}

/// T72 GUARD (spec 1.15, MS1-W4), plan row P2-15; passes on base. The length is asked only after
/// correction fails: `<JA>` with its `g` read as `q` is 51 characters with an Entr prefix, a length
/// the Entr list does not have, and still repairs. Mutant: "length check before correction".
#[test]
fn prefix_substitution_on_a_mnem_card_still_repairs() {
    let o = ms(
        &["repair", "--ms1", "-"],
        "ms10entrsqqqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j",
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    assert_eq!(last_line(&out_s(&o)), JA_CARD);
}

/// T74 GUARD (spec 1.15, MS1-W4), plan row P2-16, owed `ms-combine-note-nocardlength`; passes on
/// base. A share that repair cannot correct, whatever its length, prints the checksum note and
/// never `is not an ms1 share string`. Mutant (by hand): `note_failing_checksums` without an arm
/// for the codec's `NoCardLength`.
#[test]
fn combine_note_for_a_wrong_length_share() {
    let shares = encode_shares(
        Tag::ENTR,
        Threshold::new(2).unwrap(),
        3,
        &Payload::Entr(vec![0; 16]),
    )
    .unwrap();
    let short = &shares[0][..shares[0].len() - 1];
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("s.txt");
    std::fs::write(&file, format!("{short}\n{}\n", shares[1])).unwrap();
    let o = Command::cargo_bin("ms")
        .unwrap()
        .args(["combine", "--in"])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    let first = err_s(&o).lines().next().unwrap_or("").to_string();
    assert_eq!(
        first,
        "note: share 1 of 2 does not pass its checksum, with more errors than `ms repair` can correct"
    );
    assert!(
        !err_s(&o).contains("is not an ms1 share string"),
        "{}",
        err_s(&o)
    );
}

/// T71 leg (spec 1.15, MS1-W4), plan row P2-17, owed `ms1-w4-share-and-prefix-text-decided`: a
/// share of any other length gets the wrong-length text with the ten lengths, and a share whose
/// length is in the ten keeps the 1.15 text. Mutant: the share kept on the 1.15 text at 49.
#[test]
fn repair_share_length_text_follows_the_list_it_reads() {
    let share50 = "ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm";
    assert_eq!(share50.len(), 50);
    let share49 = &share50[..49];
    let o = ms(&["repair", "--ms1", "-"], share49);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(
        err_s(&o),
        no_card_length(49, "50, 51, 56, 58, 62, 64, 69, 70, 75 or 77")
    );

    let share51 = format!("{share50}q");
    let o = ms(&["repair", "--ms1", "-"], &share51);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), UNCORRECTABLE);
}
