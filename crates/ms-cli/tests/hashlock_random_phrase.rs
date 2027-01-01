//! A phrase a person made up can be guessed (Brian 2026-12-24): `ms hashlock`
//! warns, and `--random-phrase` generates one. The derivation does not change.
//! As `--random`, `--random-phrase` needs `--out FILE`, in text mode too: a
//! redirect such as `2>/dev/null` must never throw away the only copy.

use std::process::Output;

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple";
const H_HARD: &str = "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12";
const WARNING: &str = "WARNING: a phrase people make up can be guessed by anyone who prepares for it. To have one generated, run `ms hashlock --random-phrase --out FILE`.";
const ADVISORY: &str = "warning: stdout carries private key material";
const NEEDS_OUT: &str = "--random-phrase needs --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)";
const NEEDS_CARD: &str =
    "--random-phrase shows the new phrase only on the card. Drop --no-engraving-card.";

fn run(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .arg("hashlock")
        .args(args)
        .write_stdin(stdin.as_bytes().to_vec())
        .output()
        .unwrap()
}

/// `--random-phrase` with `extra`, writing to a new file in a fresh directory.
fn generate(extra: &[&str]) -> (Output, tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p").to_str().unwrap().to_string();
    let mut args = vec!["--random-phrase", "--out", p.as_str()];
    args.extend_from_slice(extra);
    let o = run(&args, "");
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    (o, dir, p)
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

/// An error sentence: on stderr, or under `--json` in the envelope on stdout.
fn assert_refusal(o: &Output, args: &[&str], want: &str) {
    assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o.stderr));
    if args.contains(&"--json") {
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert!(v.to_string().contains(want), "{args:?}: {v}");
        assert!(!v.to_string().contains("hash:"), "{args:?}: {v}");
    } else {
        assert!(o.stdout.is_empty(), "{args:?}: {}", text(&o.stdout));
        assert_eq!(text(&o.stderr), format!("error: {want}\n"), "{args:?}");
    }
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
fn the_warning_names_the_kind_and_its_command_runs() {
    for kind in ["sha256", "hash256", "ripemd160", "hash160"] {
        let command = format!("ms hashlock --kind {kind} --random-phrase --out FILE");
        let want = WARNING.replace("ms hashlock --random-phrase --out FILE", &command);
        let o = run(
            &["--kind", kind, "--hashlock-phrase-stdin", "--json"],
            PHRASE,
        );
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        assert!(
            text(&o.stderr).lines().any(|l| l == want),
            "{}",
            text(&o.stderr)
        );
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["warnings"][0], want.strip_prefix("WARNING: ").unwrap());

        // Run what was printed, with a file name for FILE.
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("p");
        let args: Vec<&str> = command
            .split(' ')
            .skip(2)
            .map(|a| if a == "FILE" { p.to_str().unwrap() } else { a })
            .collect();
        let o = run(&args, "");
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        let prefix = if kind == "sha256" {
            "hash:".to_string()
        } else {
            format!("hash:{kind}:")
        };
        assert!(text(&o.stdout).starts_with(&prefix), "{}", text(&o.stdout));
    }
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
fn a_generated_phrase_without_out_is_refused() {
    for args in [
        &["--random-phrase"][..],
        &["--kind", "sha256", "--random-phrase"][..],
        &["--random-phrase", "--no-engraving-card"][..],
        &["--random-phrase", "--emit-record"][..],
        &["--random-phrase", "--out", "-"][..],
        &["--random-phrase", "--json"][..],
        &["--random-phrase", "--json", "--out", "-"][..],
        &[
            "--kind",
            "sha256",
            "--random-phrase",
            "--json",
            "--no-engraving-card",
        ][..],
    ] {
        assert_refusal(&run(args, ""), args, NEEDS_OUT);
    }
}

/// `--random` takes no stream and no existing device as its `--out`; nor does `--random-phrase`.
#[cfg(unix)]
#[test]
fn a_generated_phrase_takes_no_stream_as_out() {
    for path in ["/dev/stdout", "/dev/stderr", "/dev/null"] {
        for source in ["--random", "--random-phrase"] {
            let args = [source, "--out", path];
            let o = run(&args, "");
            assert_eq!(o.status.code(), Some(8), "{args:?}: {}", text(&o.stderr));
            assert!(o.stdout.is_empty(), "{args:?}");
            assert!(!text(&o.stderr).contains("new phrase:"), "{args:?}");
        }
    }
}

#[test]
fn a_generated_phrase_is_shown_once_and_typed_back_gives_the_same_record() {
    let (o, _dir, p) = generate(&[]);
    let (out, err) = (text(&o.stdout), text(&o.stderr));
    let phrase = card_phrase(&err);
    assert_generated(&phrase);
    assert_eq!(err.matches(&phrase).count(), 1, "{err}");
    assert!(!out.contains(&phrase), "{out}");
    assert_eq!(out.lines().count(), 1, "{out}");
    assert_eq!(warnings(&o), 0, "{err}");
    assert!(err.contains("121 bits"), "{err}");
    assert!(
        err.starts_with(&format!(
            "THE PREIMAGE -- the secret -- is in {p}. THIS CARD CARRIES THE PHRASE"
        )),
        "{err}"
    );
    let file = std::fs::read_to_string(&p).unwrap();
    assert!(file.starts_with("ms10hash"), "{file}");
    assert!(!err.contains(file.trim()), "{err}");
    assert!(!file.contains(&phrase));
    let dir = tempfile::tempdir().unwrap();
    let q = dir.path().join("q");
    assert_eq!(out, record_of(&phrase, &["--out", q.to_str().unwrap()]));
    assert_eq!(file, std::fs::read_to_string(q).unwrap());
    let again = card_phrase(&text(&generate(&[]).0.stderr));
    assert_ne!(phrase, again);
}

/// The 12th word, with the BIP-39 checksum, is not there: the card says how to check a copy.
#[test]
fn the_card_says_how_to_check_a_copy_and_the_command_works() {
    for (extra, command) in [
        (&[][..], "ms hashlock --kind sha256 --hashlock-phrase-stdin"),
        (
            &["--kind", "ripemd160"][..],
            "ms hashlock --kind ripemd160 --hashlock-phrase-stdin",
        ),
        (
            &["--kind", "hash160", "--method", "sha256"][..],
            "ms hashlock --kind hash160 --method sha256 --hashlock-phrase-stdin",
        ),
    ] {
        let (o, _dir, _p) = generate(extra);
        let err = text(&o.stderr);
        let want = format!("                 These words have no checksum: a wrong word gives a different digest and no error. To check your copy, run `{command}`, type the words, and compare the digest.");
        assert_eq!(err.lines().filter(|l| *l == want).count(), 1, "{err}");
        let args: Vec<&str> = command.split(' ').skip(2).collect();
        let typed = run(&args, &card_phrase(&err));
        assert_eq!(typed.status.code(), Some(0), "{}", text(&typed.stderr));
        assert_eq!(text(&typed.stdout), text(&o.stdout), "{command}");
    }
}

#[test]
fn a_generated_phrase_takes_method_kind_and_emit_record_and_gets_no_warning() {
    let (o, _dir, _p) = generate(&["--method", "sha256", "--kind", "hash160", "--emit-record"]);
    let err = text(&o.stderr);
    assert!(!err.contains("brainwallet"), "{err}");
    assert!(!err.contains("a person chose"), "{err}");
    assert!(!err.contains("people make up"), "{err}");
    let phrase = card_phrase(&err);
    assert_eq!(
        text(&o.stdout),
        record_of(&phrase, &["--method", "sha256", "--kind", "hash160"])
    );
    let hex: String = hex::encode(format!("sha256,{phrase}"));
    assert!(err.contains(&format!("phrase:{hex}")), "{err}");
}

#[test]
fn a_generated_phrase_never_overwrites() {
    let (_o, _dir, p) = generate(&[]);
    let file = std::fs::read_to_string(&p).unwrap();
    // As with --random: never over an existing file.
    let o = run(&["--random-phrase", "--out", &p], "");
    assert_eq!(o.status.code(), Some(8), "{}", text(&o.stderr));
    assert!(o.stdout.is_empty());
    assert!(text(&o.stderr).contains("a --random-phrase preimage"));
    let o = run(&["--random-phrase", "--out", &p, "--replace"], "");
    assert_eq!(o.status.code(), Some(64), "{}", text(&o.stderr));
    assert_eq!(file, std::fs::read_to_string(&p).unwrap());
}

#[test]
fn a_generated_phrase_under_json() {
    let (o, _dir, p) = generate(&["--json"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(v.get("phrase").is_none(), "{v}");
    assert!(v.get("preimage_hex").is_none(), "{v}");
    assert!(v.get("preimage_ms1").is_none(), "{v}");
    assert!(v.get("warnings").is_none());
    assert_eq!(v["source"], "random phrase (OS CSPRNG)");
    let err = text(&o.stderr);
    let phrase = card_phrase(&err);
    assert_generated(&phrase);
    assert!(!v.to_string().contains(&phrase), "{v}");
    assert!(!err.contains(ADVISORY), "{err}");
    assert_eq!(
        format!("{}\n", v["hash_record"].as_str().unwrap()),
        record_of(&phrase, &[])
    );
    assert!(std::path::Path::new(&p).exists());
}

#[test]
fn a_generated_phrase_with_nowhere_to_be_shown_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("p");
    let p = p.to_str().unwrap();
    for args in [
        &["--random-phrase", "--no-engraving-card", "--out", p][..],
        &[
            "--random-phrase",
            "--no-engraving-card",
            "--json",
            "--out",
            p,
        ][..],
    ] {
        assert_refusal(&run(args, ""), args, NEEDS_CARD);
        assert!(!std::path::Path::new(p).exists(), "{args:?}");
    }
}

#[test]
fn a_generated_phrase_is_one_source_among_the_others() {
    let o = run(&["--random-phrase", "--hashlock-phrase-stdin"], PHRASE);
    assert_eq!(o.status.code(), Some(64));
    assert!(o.stdout.is_empty());
    assert!(text(&o.stderr).contains("--random-phrase"));
}

#[test]
fn warn_only_for_a_valid_wallet_mnemonic_on_each_phrase_channel() {
    let valid = format!("{}about", "abandon ".repeat(11));
    let invalid = "abandon ".repeat(12);
    let notice = "warning: these words also form a valid BIP-39 seed phrase. If they are the seed of a wallet, do not use them here: choose another phrase for the hash lock.";
    let upper = valid.to_ascii_uppercase();
    let mixed = valid.replacen("abandon", "Abandon", 1);
    let wrong = invalid.to_ascii_uppercase();
    for (phrase, expected) in [
        (valid.as_str(), 1),
        (upper.as_str(), 1),
        (mixed.as_str(), 1),
        (invalid.trim(), 0),
        (wrong.trim(), 0),
        (PHRASE, 0),
    ] {
        let notice = if phrase.bytes().any(|b| b.is_ascii_uppercase()) {
            notice.replace("seed phrase.", "seed phrase when read in lowercase.")
        } else {
            notice.to_owned()
        };
        for source in [
            &["--hashlock-phrase-stdin"][..],
            &["--hashlock-phrase", "-"],
            &["--allow-argv-secret", "--hashlock-phrase", phrase],
        ] {
            for json in [false, true] {
                let mut args = source.to_vec();
                args.push("--no-engraving-card");
                if json {
                    args.push("--json");
                }
                let o = run(&args, phrase);
                assert!(o.status.success());
                let err = text(&o.stderr);
                assert_eq!(err.lines().filter(|l| *l == notice).count(), expected);
                assert!(!err.contains("abandon"));
                assert!(!text(&o.stdout).contains(&notice));
                if json {
                    assert!(serde_json::from_slice::<serde_json::Value>(&o.stdout).is_ok());
                }
            }
        }
    }
}
