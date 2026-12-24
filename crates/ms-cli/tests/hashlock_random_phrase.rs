//! A phrase a person made up can be guessed (Brian 2026-12-24): `ms hashlock`
//! warns, and `--random-phrase` generates one. The derivation does not change.

use std::process::Output;

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple";
const H_HARD: &str = "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12";
const WARNING: &str = "WARNING: a phrase people make up can be guessed by anyone who prepares for it. To have one generated, run `ms hashlock --random-phrase`.";
const ADVISORY: &str = "warning: stdout carries private key material";

fn run(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .arg("hashlock")
        .args(args)
        .write_stdin(stdin.as_bytes().to_vec())
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

fn warnings(o: &Output) -> usize {
    text(&o.stderr).lines().filter(|l| *l == WARNING).count()
}

/// The words on the card's one `new phrase:` line.
fn card_phrase(stderr: &str) -> String {
    let lines: Vec<&str> = stderr
        .lines()
        .filter_map(|l| l.strip_prefix("new phrase:"))
        .collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    lines[0].trim().to_string()
}

fn assert_generated(phrase: &str) {
    let words: Vec<&str> = phrase.split(' ').collect();
    assert_eq!(words.len(), 11, "{phrase}");
    let list = bip39::Language::English.word_list();
    assert!(words.iter().all(|w| list.contains(w)), "{phrase}");
}

/// The record that typing `phrase` back in gives.
fn record_of(phrase: &str, extra: &[&str]) -> String {
    let mut args = vec!["--hashlock-phrase-stdin"];
    args.extend_from_slice(extra);
    let o = run(&args, phrase);
    assert!(o.status.success(), "{}", text(&o.stderr));
    text(&o.stdout)
}

#[test]
fn a_typed_phrase_is_warned_about_and_its_digest_is_unchanged() {
    for args in [
        &["--hashlock-phrase-stdin"][..],
        &["--hashlock-phrase-stdin", "--no-engraving-card"][..],
        &["--allow-argv-secret", "--hashlock-phrase", PHRASE][..],
    ] {
        let o = run(args, PHRASE);
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        assert_eq!(warnings(&o), 1, "{args:?}: {}", text(&o.stderr));
        assert_eq!(text(&o.stdout), format!("{H_HARD}\n"), "{args:?}");
    }
}

#[test]
fn the_json_object_carries_the_warning() {
    let want = serde_json::json!([WARNING.strip_prefix("WARNING: ").unwrap()]);
    let o = run(&["--hashlock-phrase-stdin", "--json"], PHRASE);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["warnings"], want);
    assert_eq!(warnings(&o), 1);
    // The pinned machine pair keeps stderr to the advisory alone.
    let o = run(
        &["--hashlock-phrase-stdin", "--json", "--no-engraving-card"],
        PHRASE,
    );
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["warnings"], want);
    assert_eq!(text(&o.stderr).lines().count(), 1);
}

#[test]
fn a_supplied_or_random_preimage_is_not_warned_about() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let hex = "c3e97525442520da4cffd5f57aae3f6273990017f2e0fa30c056e32172e22016";
    for o in [
        run(&["--hex", "-", "--json"], hex),
        run(&["--random", "--json", "--out", p.to_str().unwrap()], ""),
        run(&["--in", p.to_str().unwrap(), "--json"], ""),
    ] {
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        assert_eq!(warnings(&o), 0);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert!(v.get("warnings").is_none());
    }
}

#[test]
fn a_generated_phrase_is_shown_once_and_typed_back_gives_the_same_record() {
    let o = run(&["--random-phrase"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let (out, err) = (text(&o.stdout), text(&o.stderr));
    let phrase = card_phrase(&err);
    assert_generated(&phrase);
    assert_eq!(err.matches(&phrase).count(), 1, "{err}");
    assert!(!out.contains(&phrase), "{out}");
    assert_eq!(out.lines().count(), 1, "{out}");
    assert_eq!(warnings(&o), 0, "{err}");
    assert!(err.contains("121 bits"), "{err}");
    assert_eq!(out, record_of(&phrase, &[]));
    let again = card_phrase(&text(&run(&["--random-phrase"], "").stderr));
    assert_ne!(phrase, again);
}

#[test]
fn a_generated_phrase_takes_method_kind_and_emit_record_and_gets_no_warning() {
    let o = run(
        &[
            "--random-phrase",
            "--method",
            "sha256",
            "--kind",
            "hash160",
            "--emit-record",
        ],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let err = text(&o.stderr);
    assert!(!err.contains("brainwallet"), "{err}");
    assert!(!err.contains("a person chose"), "{err}");
    assert_eq!(warnings(&o), 0, "{err}");
    let phrase = card_phrase(&err);
    assert_eq!(
        text(&o.stdout),
        record_of(&phrase, &["--method", "sha256", "--kind", "hash160"])
    );
    let hex: String = hex::encode(format!("sha256,{phrase}"));
    assert!(err.contains(&format!("phrase:{hex}")), "{err}");
}

#[test]
fn a_generated_phrase_under_out_is_on_the_card_and_the_preimage_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let p = p.to_str().unwrap();
    let o = run(&["--random-phrase", "--out", p], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let (out, err) = (text(&o.stdout), text(&o.stderr));
    let phrase = card_phrase(&err);
    assert_eq!(err.matches(&phrase).count(), 1, "{err}");
    assert!(err.contains("THIS CARD CARRIES THE PHRASE"), "{err}");
    let file = std::fs::read_to_string(p).unwrap();
    assert!(file.starts_with("ms10hash"), "{file}");
    assert!(!err.contains(file.trim()), "{err}");
    assert!(!file.contains(&phrase));
    let q = dir.path().join("q");
    assert_eq!(out, record_of(&phrase, &["--out", q.to_str().unwrap()]));
    assert_eq!(file, std::fs::read_to_string(q).unwrap());
    // As with --random: never over an existing file.
    let o = run(&["--random-phrase", "--out", p], "");
    assert_eq!(o.status.code(), Some(8), "{}", text(&o.stderr));
    assert!(o.stdout.is_empty());
    assert!(text(&o.stderr).contains("a --random-phrase preimage"));
    let o = run(&["--random-phrase", "--out", p, "--replace"], "");
    assert_eq!(o.status.code(), Some(64), "{}", text(&o.stderr));
    assert_eq!(file, std::fs::read_to_string(p).unwrap());
}

#[test]
fn a_generated_phrase_under_json() {
    let o = run(&["--random-phrase", "--json"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let phrase = v["phrase"].as_str().unwrap().to_string();
    assert_generated(&phrase);
    let err = text(&o.stderr);
    assert!(!err.contains(&phrase), "{err}");
    assert!(err.contains("in the JSON (phrase)"), "{err}");
    assert!(err.contains(ADVISORY), "{err}");
    assert!(v.get("warnings").is_none());
    assert_eq!(v["source"], "random phrase (OS CSPRNG)");
    assert_eq!(
        format!("{}\n", v["hash_record"].as_str().unwrap()),
        record_of(&phrase, &[])
    );

    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let o = run(
        &["--random-phrase", "--json", "--out", p.to_str().unwrap()],
        "",
    );
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(v.get("phrase").is_none(), "{v}");
    assert!(v.get("preimage_hex").is_none(), "{v}");
    assert_generated(&card_phrase(&text(&o.stderr)));
}

#[test]
fn a_generated_phrase_with_nowhere_to_be_shown_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let p = p.to_str().unwrap();
    for args in [
        &["--random-phrase", "--no-engraving-card"][..],
        &["--random-phrase", "--no-engraving-card", "--out", p][..],
        &[
            "--random-phrase",
            "--no-engraving-card",
            "--json",
            "--out",
            p,
        ][..],
    ] {
        let o = run(args, "");
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o.stderr));
        // Under --json an error is the envelope on stdout.
        if args.contains(&"--json") {
            let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
            assert!(v.to_string().contains("--random-phrase"), "{args:?}: {v}");
        } else {
            assert!(o.stdout.is_empty(), "{args:?}");
            assert!(text(&o.stderr).contains("--random-phrase"), "{args:?}");
        }
        assert!(!std::path::Path::new(p).exists(), "{args:?}");
    }
    let o = run(&["--random-phrase", "--no-engraving-card", "--json"], "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_generated(v["phrase"].as_str().unwrap());
}

#[test]
fn a_generated_phrase_is_one_source_among_the_others() {
    let o = run(&["--random-phrase", "--hashlock-phrase-stdin"], PHRASE);
    assert_eq!(o.status.code(), Some(64));
    assert!(o.stdout.is_empty());
    assert!(text(&o.stderr).contains("--random-phrase"));
}
