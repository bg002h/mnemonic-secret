//! A sound card that this `ms` does not read: one of a later version of the format is to be kept, and a
//! BIP-93 master seed belongs to another wallet program. Published test data only.

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};

const NOTE: &str = "note: this card may be sound and come from a newer version of ms: keep it.";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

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

/// A single card with the identifier `id` and the content `head`, then 16 bytes.
fn card(id: &str, head: &[u8]) -> String {
    let data = [head, &[0x5a; 16]].concat();
    Codex32String::from_seed("ms", 0, id, Fe::S, &data)
        .unwrap()
        .to_string()
}

/// Version 1; kind 1; word list 10; a planned identifier; an unknown one.
fn later() -> [(String, &'static str); 5] {
    [
        (card("entr", &[0x08]), "ms1 version 1 is not one this release reads (it reads 0)"),
        (card("entr", &[0x01]), "ms1 kind 1 is not one this release reads (it reads 0, 2, 3)"),
        (card("entr", &[0x02, 10]), "unknown mnem wordlist-language code 10 (known codes are 0-9)"),
        (card("seed", &[0]), "tag \"seed\" is planned but not yet supported by this ms; only its checksum was checked, not the secret it holds"),
        (card("next", &[0]), "unknown tag \"next\": this ms reads \"entr\" and \"hash\""),
    ]
}

fn notes(err: &str) -> usize {
    err.lines().filter(|l| *l == NOTE).count()
}

#[test]
fn a_card_of_a_later_format_is_to_be_kept() {
    for (card, sentence) in later() {
        for verb in ["decode", "verify", "derive", "hashlock", "inspect"] {
            for json in [false, true] {
                let mut args = vec![verb, "-"];
                if json {
                    args.push("--json");
                }
                let (code, out, err) = ms(&args, &card);
                assert_eq!(code, Some(2), "{verb} {card}: {err}");
                assert_eq!(notes(&err), 1, "{verb} {card}: {err}");
                if verb != "inspect" {
                    let all = if json { out.replace("\\\"", "\"") } else { err };
                    assert!(all.contains(sentence), "{verb}: {all}");
                }
            }
        }
        // Repaired from one wrong letter, and as it is.
        let mut broken = card.clone();
        let other = if &card[20..21] == "q" { "p" } else { "q" };
        broken.replace_range(20..21, other);
        for (s, want) in [(&broken, 22), (&card, 2)] {
            let (code, _, err) = ms(&["repair", "--ms1", "-"], s);
            assert_eq!(code, Some(want), "{err}");
            assert_eq!(notes(&err), 1, "{err}");
        }
    }
}

#[test]
fn a_damaged_or_foreign_card_is_not_called_a_newer_one() {
    let mut broken = CARD.to_string();
    broken.replace_range(20..21, "p");
    for s in [
        broken.as_str(),
        CARD,
        "mk10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f",
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    ] {
        for verb in ["decode", "inspect", "verify"] {
            let (_, _, err) = ms(&[verb, "-"], s);
            assert_eq!(notes(&err), 0, "{verb} {s}: {err}");
        }
    }
}

/// The published shares of BIP-93 test vectors 2 and 3.
#[test]
fn bip93_shares_of_a_master_seed_are_named_as_that() {
    let sets = [
        "MS12NAMEA320ZYXWVUTSRQPNMLKJHGFEDCAXRPP870HKKQRM\nMS12NAMECACDEFGHJKLMNPQRSTUVWXYZ023FTR2GDZMPY6PN\n",
        "ms13casha320zyxwvutsrqpnmlkjhgfedca2a8d0zehn8a0t\nms13cashcacdefghjklmnpqrstuvwxyz023949xq35my48dr\nms13cashd0wsedstcdcts64cd7wvy4m90lm28w4ffupqs7rm\n",
    ];
    for set in sets {
        let (code, out, err) = ms(&["combine", "-"], set);
        assert_eq!((code, out.as_str()), (Some(2), ""), "{err}");
        assert!(
            err.contains("error: these are sound codex32 (BIP-93) shares of 48 characters, but not of an ms1 set: ms1 shares have other lengths. They may be of a BIP-32 master seed, split by another wallet program: ms does not read those, so use that program.\n"),
            "{err}"
        );
        assert!(!err.contains("version"), "{err}");
        assert_eq!(notes(&err), 0, "{err}");
    }
}

/// `ms inspect` names the BIP-93 seed card too, beside its report.
#[test]
fn inspect_names_a_bip93_seed_card() {
    let (code, _, err) = ms(
        &["inspect", "-"],
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
    );
    assert_eq!(code, Some(2));
    assert!(
        err.contains(
            "note: this is a sound codex32 (BIP-93) string of 48 characters, but not an ms1 card"
        ),
        "{err}"
    );
}

/// `ms combine` names a single among the shares, and sends only a card that has an ms1 length to
/// `ms decode`: that verb refuses the seed card of another wallet program (BIP-93, test vector 1).
#[test]
fn a_single_among_shares_is_sent_to_decode_only_when_decode_reads_it() {
    let card = CARD;
    let (code, _, err) = ms(&["combine", "-"], card);
    assert_eq!(code, Some(2), "{err}");
    let note = "note: share 1 of 1 is a single card, not a share: `ms decode` reads it";
    assert!(err.contains(note), "{err}");
    assert_eq!(ms(&["decode"], card).0, Some(0));

    let seed = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
    let (code, _, err) = ms(&["combine", "-"], seed);
    assert_eq!(code, Some(2), "{err}");
    assert!(!err.contains("`ms decode` reads it"), "{err}");
    assert!(
        err.contains("note: share 1 of 1 is a single string, not a share\n"),
        "{err}"
    );
    assert_eq!(ms(&["decode"], seed).0, Some(2));
}
