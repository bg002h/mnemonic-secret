//! SPEC_versioning_v0_1: what `ms` prints for an `ms1` this release does not read.

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};

const T1: &str = "ms1 version 1 is not one this release reads (it reads 0)";
/// Version 1, kind 0.
const VERSION_1: u8 = 0x08;

fn data(first: u8) -> Vec<u8> {
    let mut d = vec![first];
    d.extend_from_slice(&[0xAAu8; 16]);
    d
}

/// Two distributed shares of a 2-of-3 set whose content is `data`, built with the
/// codex32 primitives, not with the encoder under test.
fn shares(data: &[u8]) -> [String; 2] {
    let secret = Codex32String::from_seed("ms", 2, "tpqz", Fe::S, data).unwrap();
    let a = Codex32String::from_seed("ms", 2, "tpqz", Fe::A, &[0x5Au8; 17]).unwrap();
    let defining = [secret, a.clone()];
    let c = Codex32String::interpolate_at(&defining, Fe::C).unwrap();
    [a.to_string(), c.to_string()]
}

fn ms(args: &[&str], stdin: String) -> std::process::Output {
    Command::cargo_bin("ms")
        .unwrap()
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap()
}

/// R3, R22: `ms inspect` names an unread version or kind with the codec's
/// sentence. The strings are the shared vector rows with that refusal.
#[test]
fn ms_inspect_names_an_unread_version_or_kind() {
    let vectors = include_str!("../../../testdata/version-rule.tsv");
    let mut seen = 0;
    for line in vectors.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let sentence = f.get(4).copied().unwrap_or("");
        if f[1] != "ms1" || f[2] == "repair" || !sentence.ends_with(')') {
            continue;
        }
        if !sentence.contains(" is not one this release reads (") {
            continue;
        }
        let out = ms(&["inspect", "-"], f[3].to_string());
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(2), "{}", f[0]);
        assert!(
            text.contains(&format!("    reason: non-zero-prefix ({sentence})\n")),
            "{}: {text}",
            f[0]
        );
        seen += 1;
    }
    assert!(seen >= 2, "{seen}");
}

#[test]
fn versioning_ms_share_says_version_after_combine() {
    let [a, c] = shares(&data(VERSION_1));
    for verb in [&["decode", "-"][..], &["inspect", "-"][..]] {
        let out = ms(verb, a.clone());
        let all = [&out.stdout[..], &out.stderr[..]].concat();
        let all = String::from_utf8(all).unwrap();
        assert!(!all.contains("is not one this release reads"), "{all}");
    }
    let out = ms(&["combine", "--in", "-"], format!("{a}\n{c}\n"));
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "stdout is not empty");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains(&format!("error: {T1}\n")), "{err}");
}

/// R26, R27, R29 for `ms repair`: the report and the corrected string as today, then
/// one T6 line in place of the UNVERIFIED and NOT-a-card lines, exit 22.
#[test]
fn ms_repair_of_an_unread_card_says_corrected_but() {
    let dir = tempfile::tempdir().unwrap();
    for (first, sentence) in [
        (VERSION_1, T1),
        (
            0x01,
            "ms1 kind 1 is not one this release reads (it reads 0, 2, 3)",
        ),
    ] {
        let good = Codex32String::from_seed("ms", 0, "entr", Fe::S, &data(first))
            .unwrap()
            .to_string();
        let mut bad = good.clone().into_bytes();
        bad[20] = if bad[20] == b'q' { b'p' } else { b'q' };
        let bad = String::from_utf8(bad).unwrap();

        let out = ms(&["repair", "--in", "-"], bad.clone());
        assert_eq!(out.status.code(), Some(22), "{sentence}");
        assert!(String::from_utf8(out.stdout).unwrap().contains(&good));
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(
            err.contains(&format!("\nrepair: corrected, but {sentence}\n"))
                || err.starts_with(&format!("repair: corrected, but {sentence}\n")),
            "{err}"
        );
        assert!(!err.contains("UNVERIFIED"), "{err}");
        assert!(!err.contains("NOT an ms1 card"), "{err}");

        let file = dir.path().join(format!("out-{first}"));
        let out = ms(
            &["repair", "--in", "-", "--out", file.to_str().unwrap()],
            bad,
        );
        assert_eq!(out.status.code(), Some(22), "{sentence}");
        assert!(!file.exists());
        let err = String::from_utf8(out.stderr).unwrap();
        let t6 = err.find("corrected, but ").unwrap();
        let second = err
            .find("was not written: this release does not read the corrected card\n")
            .unwrap_or_else(|| panic!("{err}"));
        assert!(second > t6, "{err}");

        // R28: a string that needed no correction is the plain refusal.
        let out = ms(&["repair", "--in", "-"], good);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(&format!("error: {sentence}\n")), "{err}");
    }
}
