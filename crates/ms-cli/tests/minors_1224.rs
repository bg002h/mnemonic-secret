//! Minor rows of 2026-12-24. Each test is named after its row. Material rides
//! stdin (`-`) or a file, never argv; fixtures are published test words only.

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};
use std::process::Output;

/// The card of 16 zero bytes (`abandon` x11 + `about`).
const ZERO_CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const ZERO_HEX: &str = "00000000000000000000000000000000";
const ENGLISH_12: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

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

fn help(verb: &str) -> String {
    out_s(&ms(&[verb, "--help"], ""))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn ms77_r1_s1_n1_hardlink_old_secret() {
    for verb in ["encode", "decode", "combine", "repair", "hashlock"] {
        let h = help(verb);
        assert!(
            h.contains("Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has."),
            "{verb}: {h}"
        );
    }
}

#[test]
fn ms_stdio_exit_status_help_lines() {
    for verb in ["encode", "decode", "split", "repair", "hashlock"] {
        let h = help(verb);
        assert!(h.contains("--out naming the --in file"), "{verb}: {h}");
    }
    assert!(!help("derive").contains("--out naming the --in file"));
}

#[test]
fn ms_stdio_numeric_dash_tip() {
    for args in [
        &["split", "-k", "-5"][..],
        &["split", "--shares", "-5"],
        &["encode", "--group-size", "-1"],
    ] {
        let o = ms(args, "");
        assert_eq!(o.status.code(), Some(64), "{args:?}");
        assert!(!err_s(&o).contains("tip:"), "{args:?}: {}", err_s(&o));
    }
}

#[test]
fn ms_stdio_leading_dash_value_required() {
    for (args, want) in [
        (&["decode", "--in", "-h.txt"][..], "--in=VALUE or ./VALUE"),
        (&["split", "--out", "-n.txt"], "--out=VALUE or ./VALUE"),
    ] {
        let o = ms(args, "");
        assert_eq!(o.status.code(), Some(64), "{args:?}");
        let e = err_s(&o);
        assert!(e.contains("a value is required"), "{args:?}: {e}");
        assert!(
            e.contains(&format!(
                "tip: a value that begins with '-' is read as a flag; write it as {want}"
            )),
            "{args:?}: {e}"
        );
    }
    // A bare flag after the option is not a value: no tip.
    let o = ms(&["decode", "--in", "-h"], "");
    assert!(!err_s(&o).contains("tip:"), "{}", err_s(&o));
}

#[test]
fn ms_clapecho_dash_verb_tip() {
    let o = ms(&["-"], "");
    assert_eq!(o.status.code(), Some(64));
    let e = err_s(&o);
    assert!(e.contains("unrecognized subcommand"), "{e}");
    assert!(!e.contains("tip:"), "{e}");
}

#[test]
fn ms_second_bom_message_names_length() {
    let o = ms(&["decode", "-"], &format!("\u{feff}\u{feff}{ZERO_CARD}"));
    assert_eq!(o.status.code(), Some(2));
    assert!(
        err_s(&o).starts_with("note: the input still starts with a byte-order mark (U+FEFF) after one was removed; remove it.\n"),
        "{}",
        err_s(&o)
    );
    let one = ms(&["decode", "-"], &format!("\u{feff}{ZERO_CARD}"));
    assert_eq!(one.status.code(), Some(0));
    assert!(!err_s(&one).contains("byte-order mark"));
}

/// A single-string card under id `entr` whose first content byte is `first`.
fn card_with_first_byte(first: u8) -> String {
    let mut data = vec![first];
    data.extend_from_slice(&[0xab; 16]);
    Codex32String::from_seed("ms", 0, "entr", Fe::S, &data)
        .unwrap()
        .to_string()
}

/// A codex32 secret of another tool (id `test`) whose first byte happens to read as version 0,
/// kind 0: the id alone is reason enough not to print the payload.
#[test]
fn ms_inspect_unknown_id_prints_no_payload() {
    let mut data = vec![0u8];
    data.extend_from_slice(&[0xab; 16]);
    let card = Codex32String::from_seed("ms", 0, "test", Fe::S, &data)
        .unwrap()
        .to_string();
    for args in [&["inspect", "-"][..], &["inspect", "-", "--json"]] {
        let t = ms(args, &card);
        assert_eq!(t.status.code(), Some(2), "{}", err_s(&t));
        assert!(!out_s(&t).contains("abab"), "{}", out_s(&t));
        assert_eq!(
            err_s(&t),
            "note: this card may be sound and come from a newer version of ms: keep it.\n",
            "nothing secret was printed: no advisory"
        );
    }
}

#[test]
fn ms_inspect_unread_version_prints_payload() {
    let secret = "ab".repeat(16);
    // Version 1 (0x08) and kind 1 (0x01).
    for first in [0x08u8, 0x01] {
        let card = card_with_first_byte(first);
        let t = ms(&["inspect", "-"], &card);
        assert_eq!(t.status.code(), Some(2), "{}", err_s(&t));
        assert!(!out_s(&t).contains(&secret), "{}", out_s(&t));
        assert!(
            out_s(&t).contains(
                "payload_bytes: 16 bytes (not printed: this ms does not read this payload)\n"
            ),
            "{}",
            out_s(&t)
        );
        assert_eq!(
            err_s(&t),
            "note: this card may be sound and come from a newer version of ms: keep it.\n",
            "nothing secret was printed: no advisory"
        );

        let j = ms(&["inspect", "--json", "-"], &card);
        assert!(!out_s(&j).contains(&secret), "{}", out_s(&j));
        let v: serde_json::Value = serde_json::from_str(&out_s(&j)).unwrap();
        assert!(v["report"].get("payload_bytes_hex").is_none(), "{v}");
        assert_eq!(v["report"]["payload_length"], 16, "{v}");
    }
}

#[test]
fn ms_hashlock_json_record_notice_antecedent() {
    let phrase = "correct horse battery staple correct horse";
    let base = [
        "hashlock",
        "--kind",
        "sha256",
        "--hashlock-phrase-stdin",
        "--emit-record",
    ];
    let json = ms(&[&base[..], &["--json"]].concat(), phrase);
    assert_eq!(json.status.code(), Some(0), "{}", err_s(&json));
    assert!(
        err_s(&json).contains("THE phrase_record FIELD OF THE JSON CARRIES THE PHRASE. Feed it to `me sysw pack --pack-preimage` to cut a HASHLOCK PHRASE plate; treat the file you put it in like the phrase itself."),
        "{}",
        err_s(&json)
    );
    assert!(!err_s(&json).contains("THIS RECORD CARRIES"));
    let text = ms(&base, phrase);
    assert!(
        err_s(&text).contains("THIS RECORD CARRIES THE PHRASE."),
        "{}",
        err_s(&text)
    );
}

#[test]
fn ms_verify_stdin_alias_slips_guard() {
    for alias in ["/dev/stdin", "/dev/fd/0"] {
        let o = ms(&["verify", "--in", alias, "--phrase", "-"], ZERO_CARD);
        assert_eq!(o.status.code(), Some(64), "{alias}: {}", err_s(&o));
        assert!(
            err_s(&o).contains("cannot read both ms1 and --phrase from stdin"),
            "{alias}: {}",
            err_s(&o)
        );
    }
}

#[test]
fn ms_verify_entr_card_other_language_ok() {
    let french = bip39::Mnemonic::from_entropy_in(bip39::Language::French, &[0u8; 16])
        .unwrap()
        .to_string();
    let dir = tempfile::tempdir().unwrap();
    let card = dir.path().join("card");
    std::fs::write(&card, ZERO_CARD).unwrap();
    let card = card.to_str().unwrap();
    let o = ms(
        &[
            "verify",
            "--in",
            card,
            "--language",
            "french",
            "--phrase",
            "-",
        ],
        &french,
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(
        err_s(&o).contains("note: this card records no language: only the entropy was compared, reading the phrase with the french word list. The same entropy under another word list is a different wallet, and `ms decode` uses english unless given --language french.\n"),
        "{}",
        err_s(&o)
    );
    let en = ms(&["verify", "--in", card, "--phrase", "-"], ENGLISH_12);
    assert!(
        !err_s(&en).contains("records no language"),
        "{}",
        err_s(&en)
    );
}

#[cfg(unix)]
#[test]
fn ms82_s1_m1_alias_regular_stdout() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("/dev/fd", dir.path().join("d")).unwrap();
    let mut spellings = vec![dir.path().join("d/1").to_str().unwrap().to_string()];
    if cfg!(target_os = "linux") {
        spellings.push("/proc/thread-self/fd/1".into());
        spellings.push("/proc/self/../self/fd/1".into());
    }
    for spelling in spellings {
        let f = dir.path().join("f");
        let o = std::process::Command::new(assert_cmd::cargo::cargo_bin("ms"))
            .args(["encode", "--hex", "-", "--no-engraving-card", "--replace"])
            .args(["--out", &spelling])
            .stdin(std::process::Stdio::piped())
            .stdout(std::fs::File::create(&f).unwrap())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut c| {
                use std::io::Write;
                c.stdin.take().unwrap().write_all(ZERO_HEX.as_bytes())?;
                c.wait_with_output()
            })
            .unwrap();
        let e = err_s(&o);
        assert_eq!(o.status.code(), Some(0), "{spelling}: {e}");
        assert!(!e.contains("replaced"), "{spelling}: {e}");
        let plain = ms(
            &["encode", "--hex", "-", "--no-engraving-card", "--out", "-"],
            ZERO_HEX,
        );
        assert_eq!(e, err_s(&plain), "{spelling}");
        assert!(
            std::fs::read_to_string(&f).unwrap().contains(ZERO_CARD),
            "{spelling}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn ms_out_devtty_adv_1220() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("z.hex"), ZERO_HEX).unwrap();
    let line = format!(
        "'{}' encode --hex - --no-engraving-card --out /dev/tty < z.hex > out.txt",
        assert_cmd::cargo::cargo_bin("ms").display()
    );
    let o = std::process::Command::new("script")
        .args(["-qec", &line, "/dev/null"])
        .env("SHELL", "/bin/sh")
        .current_dir(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .expect("util-linux script");
    let screen = out_s(&o);
    assert!(screen.contains(ZERO_CARD), "{screen}");
    assert!(
        screen.contains("warning: --out /dev/tty wrote the secret to your terminal; it stays on the screen and in the scrollback."),
        "{screen}"
    );
}

#[test]
fn ms_bh1125_review_fable_nits() {
    let shares = out_s(&ms(
        &[
            "split",
            "--hex",
            "-",
            "-k",
            "2",
            "-n",
            "2",
            "--group-size",
            "0",
        ],
        ZERO_HEX,
    ));
    let mut lines: Vec<String> = shares
        .lines()
        .filter(|l| l.starts_with("ms1"))
        .map(str::to_string)
        .collect();
    let mut bad = lines[1].clone();
    bad.replace_range(20..21, "b");
    lines[1] = bad;
    let o = ms(&["combine", "-"], &lines.join("\n"));
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert!(
        err_s(&o).contains("note: share 2 of 2 holds a character that is not in the codex32 alphabet (b, i, o or 1 among them), which `ms repair` does not correct; check that character against the share\n"),
        "{}",
        err_s(&o)
    );
}
