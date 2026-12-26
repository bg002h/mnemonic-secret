//! Pre-release review 2026-12-25, half B: a valid card of another kind is not called damaged, a
//! space nobody can see in a hashlock phrase is named, and a derive with a passphrase says that
//! one was used. Published test material only; it rides stdin or the environment, never argv.

use assert_cmd::Command;
use std::process::Output;

/// One valid card of a three-card descriptor set (`md1`) and one of a two-card key set (`mk1`).
const MD1: &str = "md1pean9ss99gtpr98q8s808l6szjkxjt6r83rk2jg0cqns0f30mtxq4agmphnztunt";
const MK1: &str =
    "mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh";
/// 16 zero bytes, one changed character (position 20).
const DAMAGED_MS1: &str = "ms10entrsqqqqqqqqqqpqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const PHRASE: &str = "correct horse battery staple again";

const SPACE_WARNING: &str = "this phrase begins or ends with a space, or holds two spaces in a row. Each space is part of the phrase: leave one out and the digest is another one, and on paper nobody sees it. If a space is a slip, run this again without it.";
const PASSPHRASE_USED: &str = "note: a BIP-39 passphrase was used. A mistyped one gives a valid wallet too, but another one: compare master_fingerprint with the fingerprint you recorded for this wallet.";

fn ms(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .env("MS_TEST_PASSPHRASE", "TREZOR")
        .env("MS_TEST_EMPTY", "")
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

/// B-1. `ms inspect` and `ms combine` called a valid md1 or mk1 card an engraving error and sent
/// the holder to `ms repair`, which refuses the card for its prefix.
#[test]
fn a_card_of_another_kind_is_named_by_its_prefix_and_not_called_damaged() {
    for (card, got) in [(MD1, "md"), (MK1, "mk")] {
        let upper = card.to_ascii_uppercase();
        for card in [card, upper.as_str()] {
            let want = format!("error: wrong HRP: got \"{got}\", expected \"ms\"");
            for args in [&["inspect", "-"][..], &["combine", "--in", "-"][..]] {
                let o = ms(args, card);
                let err = err_s(&o);
                assert_eq!(o.status.code(), Some(2), "{args:?}: {err}");
                assert_eq!(out_s(&o), "");
                assert_eq!(err.lines().last(), Some(want.as_str()), "{args:?}");
                assert!(!err.contains("BCH checksum invalid"), "{args:?}: {err}");
                assert!(!err.contains("ms repair"), "{args:?}: {err}");
            }
            let o = ms(&["inspect", "-", "--json"], card);
            let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
            assert_eq!(v["error"]["kind"], "WrongHrp");
            assert_eq!(v["error"]["exit_code"], 2);
        }
    }
}

/// The other side of B-1: a damaged ms1 card keeps its text, and the command that text names runs.
#[test]
fn a_damaged_ms1_card_is_still_sent_to_repair() {
    let o = ms(&["inspect", "-"], DAMAGED_MS1);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        err_s(&o),
        "error: BCH checksum invalid (short code); engraving error or transcription typo; ms repair --ms1 - may fix it\n"
    );
    let o = ms(&["repair", "--ms1", "-"], DAMAGED_MS1);
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    assert!(out_s(&o).contains(ZERO_CARD), "{}", out_s(&o));
}

fn hashlock(phrase: &str, more: &[&str]) -> Output {
    let mut args = vec!["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"];
    args.extend_from_slice(more);
    ms(&args, phrase)
}

/// B-2. A space at an end of the phrase, or two in a row, changes the digest and is not seen on
/// paper. The bytes stay as typed (SPEC_ms_hashlock 4.3); the holder is told, in every mode.
#[test]
fn a_space_nobody_sees_in_a_hashlock_phrase_is_named() {
    let plain = out_s(&hashlock(PHRASE, &["--no-engraving-card"]));
    for phrase in [
        format!("{PHRASE} "),
        format!(" {PHRASE}"),
        PHRASE.replacen(' ', "  ", 1),
    ] {
        for more in [&[][..], &["--no-engraving-card"][..], &["--json"][..]] {
            let o = hashlock(&phrase, more);
            assert_eq!(o.status.code(), Some(0), "{more:?}");
            let line = format!("WARNING: {SPACE_WARNING}");
            let seen = err_s(&o).lines().filter(|l| *l == line).count();
            assert_eq!(seen, 1, "{more:?}: {}", err_s(&o));
        }
        assert_ne!(out_s(&hashlock(&phrase, &["--no-engraving-card"])), plain);
        // Machine mode: stderr stays as the spec pins it; the warning is in the object.
        let o = hashlock(&phrase, &["--json", "--no-engraving-card"]);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["warnings"][1], SPACE_WARNING);
        assert!(!err_s(&o).contains("WARNING"), "{}", err_s(&o));
    }
    let o = hashlock(PHRASE, &["--json"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["warnings"].as_array().unwrap().len(), 1);
    assert!(!err_s(&o).contains("two spaces"), "{}", err_s(&o));
}

/// The `ms` command lines a refusal prints as the way out, without their comments.
fn ways_out(err: &str) -> Vec<String> {
    err.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("ms ") && !l.contains("HISTFILE"))
        .map(|l| l.split('#').next().unwrap().trim().to_string())
        .collect()
}

/// B-4. `ms hashlock --kind hash256 --hashlock-phrase P` was refused with the way out
/// `ms hashlock --hashlock-phrase-stdin < phrase.txt`: run as printed it exits 0 and gives the
/// sha256 record. The refusal now names the options its lines leave out; the printed line with
/// those options gives what was asked.
#[test]
fn the_way_out_names_the_options_it_leaves_out() {
    const LEAD: &str = "These lines leave out options of your command. Give them again: ";
    let refused = ms(
        &[
            "hashlock",
            "--kind",
            "hash256",
            "--method=sha256",
            "--hashlock-phrase",
            PHRASE,
        ],
        "",
    );
    let err = err_s(&refused);
    assert_eq!(refused.status.code(), Some(8), "{err}");
    let named = err
        .lines()
        .find_map(|l| l.trim().strip_prefix(LEAD))
        .unwrap_or_else(|| panic!("no line names --kind and --method:\n{err}"));
    assert_eq!(named, "--kind --method");
    assert!(!err.contains(PHRASE));

    let ways = ways_out(&err);
    assert_eq!(ways, ["ms hashlock --hashlock-phrase-stdin < phrase.txt"]);
    let line = ways[0].strip_suffix(" < phrase.txt").unwrap();
    let mut args: Vec<&str> = line.split(' ').skip(1).collect();
    args.extend(["--kind", "hash256", "--method=sha256"]);
    let o = ms(&args, PHRASE);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let asked = ms(
        &[
            "hashlock",
            "--allow-argv-secret",
            "--kind",
            "hash256",
            "--method=sha256",
            "--hashlock-phrase",
            PHRASE,
        ],
        "",
    );
    assert!(out_s(&o).starts_with("hash:hash256:"), "{}", out_s(&o));
    assert_eq!(out_s(&o), out_s(&asked));

    // The other verbs, and a command with nothing left out.
    const ZERO: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    for (args, want) in [
        (
            &[
                "derive",
                "--origin-path",
                "bip84",
                "--account=3",
                "--network",
                "testnet",
                "--phrase",
                ZERO,
            ][..],
            Some("--origin-path --account --network"),
        ),
        (
            &["encode", "--language", "english", "--phrase", ZERO][..],
            Some("--language"),
        ),
        (&["encode", "--phrase", ZERO][..], None),
        (&["hashlock", "--hashlock-phrase", PHRASE][..], None),
    ] {
        let err = err_s(&ms(args, ""));
        let got = err.lines().find_map(|l| l.trim().strip_prefix(LEAD));
        assert_eq!(got, want, "{args:?}: {err}");
    }
}

/// B-3. Every passphrase makes a valid wallet, so a slip shows only in the fingerprint: `ms derive`
/// says that a passphrase was used and what to compare. The result on stdout is unchanged.
#[test]
fn derive_with_a_passphrase_says_so_and_what_to_compare() {
    for more in [&[][..], &["--json"][..], &["--origin-path", "bip84"][..]] {
        let mut args = vec!["derive", "-", "--passphrase", "@env:MS_TEST_PASSPHRASE"];
        args.extend_from_slice(more);
        let o = ms(&args, ZERO_CARD);
        assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
        assert!(out_s(&o).contains("b4e3f5ed"), "{}", out_s(&o));
        let seen = err_s(&o).lines().filter(|l| *l == PASSPHRASE_USED).count();
        assert_eq!(seen, 1, "{more:?}: {}", err_s(&o));
        assert!(!err_s(&o).contains("TREZOR") && !out_s(&o).contains("TREZOR"));
    }
    for args in [
        &["derive", "-"][..],
        &["derive", "-", "--passphrase", "@env:MS_TEST_EMPTY"][..],
    ] {
        let o = ms(args, ZERO_CARD);
        assert!(out_s(&o).contains("73c5da0a"), "{}", out_s(&o));
        assert!(!err_s(&o).contains("passphrase was used"), "{args:?}");
    }
}

/// `--json` says whether a passphrase went into the keys; an empty one did not.
#[test]
fn derive_json_has_the_field_passphrase_used() {
    for (more, used) in [
        (&[][..], false),
        (&["--passphrase", "@env:MS_TEST_EMPTY"][..], false),
        (&["--passphrase", "@env:MS_TEST_PASSPHRASE"][..], true),
    ] {
        let mut args = vec!["derive", "-", "--json"];
        args.extend_from_slice(more);
        let o = ms(&args, ZERO_CARD);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["passphrase_used"], used, "{v}");
        let want = if used { "b4e3f5ed" } else { "73c5da0a" };
        assert_eq!(v["master_fingerprint"], want);
    }
}
