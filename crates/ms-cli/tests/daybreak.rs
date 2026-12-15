//! Daybreak ms-1 (design/SPEC_daybreak_ms1.md, test file D): the printed texts, refusals and exit
//! codes of the MS-01..MS-18 decisions. Each phase's RED commit adds its rows here. Material rides
//! stdin (`-`) or a file, never argv, as the argv guard requires. Fixtures are signet-only test
//! material: `<C>` is the zero card, `<JA>` the Japanese Mnem card, `<PL>` the hashlock plate.

use assert_cmd::Command;
use ms_codec::{encode_shares, Payload, Tag, Threshold};
use std::process::{Command as StdCommand, Output, Stdio};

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

// ---------------------------------------------------------------------------------------------
// P3: printed texts (DP1, MS-02, MS-07, MS-08, MS-10, MS-17, 1.19)
// ---------------------------------------------------------------------------------------------

const MS: &str = env!("CARGO_BIN_EXE_ms");
/// `<PH>`: abandon x11 + about.
const PH: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

const EM: &str = "warning: stdout carries private key material (can spend) \u{2014}";
/// DP1 `<P>`: stdout not a terminal, a verb that takes `--out FILE`.
fn adv_p() -> String {
    format!("{EM} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only")
}
/// DP1 `<P0>`: stdout not a terminal, inspect.
fn adv_p0() -> String {
    format!("{EM} encrypt it (e.g. '| age -e ...')")
}
/// DP1 `<T>`: stdout a terminal, a verb that takes `--out FILE`.
fn adv_t() -> String {
    format!("{EM} it is on this screen and in the terminal's scrollback: clear both when done (or rerun with --out FILE)")
}
/// DP1 `<T0>`: stdout a terminal, inspect.
fn adv_t0() -> String {
    format!("{EM} it is on this screen and in the terminal's scrollback: clear both when done")
}
const PASSPHRASE_NOTE: &str = "note: these shares do not contain a BIP-39 passphrase. If you used one, back it up separately and check the recovered wallet.";
const ENTR_LANGUAGE_NOTE: &str = "note: these shares carry no wordlist language, so the phrase is shown in the default 'english'; if your wallet was created with a different wordlist, recombine with --to ms1 and decode that card with `ms decode --language <lang>`.";

/// Run `ms <args>` with `stdin` text on a pipe, `stdout` wired as given, and extra environment;
/// returns the exit code and stderr.
fn ms_wired(
    args: &[&str],
    stdin: &str,
    stdout: Stdio,
    envs: &[(&str, &str)],
) -> (Option<i32>, String) {
    use std::io::Write;
    let mut cmd = StdCommand::new(MS);
    cmd.args(args)
        .envs(envs.iter().copied())
        .stdin(Stdio::piped())
        .stdout(stdout)
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{stdin}\n").as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// util-linux `script` on `PATH`?
fn script_available() -> bool {
    StdCommand::new("script")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Run the shell command `cmd` with fd 1 and fd 2 on a pseudo-terminal (`script -qec`), return what
/// the terminal showed with `\r` removed.
fn on_a_terminal(cmd: &str) -> String {
    let o = StdCommand::new("script")
        .args(["-qec", cmd, "/dev/null"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    String::from_utf8_lossy(&o.stdout).replace('\r', "")
}

/// The shares of `phrase` (K=2, N=3) from `ms split --json`.
fn split_shares(phrase: &str, extra: &[&str]) -> Vec<String> {
    let mut args = vec!["split", "--phrase", "-", "-k", "2", "-n", "3", "--json"];
    args.extend_from_slice(extra);
    let o = ms(&args, phrase);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    v["shares"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect()
}

fn japanese_phrase() -> String {
    bip39::Mnemonic::from_entropy_in(bip39::Language::Japanese, &[0u8; 16])
        .unwrap()
        .to_string()
}

/// An Entr set (`<PH>`) and a Mnem set (the Japanese phrase), two shares each, one per line.
fn entr_set() -> String {
    split_shares(PH, &[])[..2].join("\n")
}
fn mnem_set() -> String {
    split_shares(&japanese_phrase(), &["--language", "japanese"])[..2].join("\n")
}

/// T01 (spec 1.1 DP1), plan row P3-01. `<P>` on a pipe, a file, `/dev/null`, with every
/// environment override set, and with stdout on a file while stderr is the terminal. Mutants: the
/// base text; the terminal text on a pipe; `IsTerminal` asked of stderr; an environment override.
#[test]
fn advisory_names_encryption_and_owner_only_file() {
    let p = adv_p();
    let o = ms(&["encode", "--phrase", "-"], PH);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(last_line(&err_s(&o)), p);

    let dir = tempfile::tempdir().unwrap();
    let file = std::fs::File::create(dir.path().join("out.txt")).unwrap();
    let (rc, err) = ms_wired(&["encode", "--phrase", "-"], PH, Stdio::from(file), &[]);
    assert_eq!(rc, Some(0), "{err}");
    assert_eq!(last_line(&err), p, "stdout a regular file");
    let (rc, err) = ms_wired(&["encode", "--phrase", "-"], PH, Stdio::null(), &[]);
    assert_eq!(rc, Some(0), "{err}");
    assert_eq!(last_line(&err), p, "stdout /dev/null");

    let envs = [
        ("TERM", "dumb"),
        ("CI", "true"),
        ("NO_COLOR", "1"),
        ("FORCE_TTY", "1"),
        ("MS_STDOUT_IS_TERMINAL", "1"),
        ("SCRIPT", "1"),
    ];
    let (rc, err) = ms_wired(&["encode", "--phrase", "-"], PH, Stdio::piped(), &envs);
    assert_eq!(rc, Some(0), "{err}");
    assert_eq!(last_line(&err), p, "environment overrides");

    // stdout on a file while stderr is a terminal: the choice follows fd 1 alone.
    if script_available() {
        let phrase_file = dir.path().join("p.txt");
        std::fs::write(&phrase_file, format!("{PH}\n")).unwrap();
        let shown = on_a_terminal(&format!(
            "'{MS}' encode --phrase - < '{}' > '{}'",
            phrase_file.display(),
            dir.path().join("out2.txt").display()
        ));
        assert_eq!(
            last_line(shown.trim_end()),
            p,
            "stdout a file, stderr a terminal"
        );
    } else {
        eprintln!("skipped the terminal leg: util-linux `script` is not on PATH");
    }
}

/// T68 (spec 1.1 DP1), plan row P3-02. Mutant: inspect keeps `or rerun with --out FILE`.
#[test]
fn inspect_advisory_has_no_out_clause() {
    let o = ms(&["inspect", "-"], ZERO_CARD);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(err_s(&o), format!("{}\n", adv_p0()));
    assert!(!err_s(&o).contains("--out"));
}

/// T69 (spec 1.1 DP1), plan row P3-03. Mutants: the terminal text never chosen (stdin asked), or
/// one text for every case.
#[cfg(target_os = "linux")]
#[test]
fn terminal_advisory_names_the_screen() {
    if !script_available() {
        eprintln!("skipped: util-linux `script` is not on PATH");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let phrase_file = dir.path().join("p.txt");
    let card_file = dir.path().join("c.ms1");
    std::fs::write(&phrase_file, format!("{PH}\n")).unwrap();
    std::fs::write(&card_file, format!("{ZERO_CARD}\n")).unwrap();

    let shown = on_a_terminal(&format!(
        "'{MS}' encode --phrase - < '{}'",
        phrase_file.display()
    ));
    let hits = shown
        .lines()
        .filter(|l| l.contains("private key material"))
        .count();
    assert_eq!(hits, 1, "{shown}");
    assert_eq!(last_line(shown.trim_end()), adv_t(), "{shown}");

    let shown = on_a_terminal(&format!("'{MS}' inspect - < '{}'", card_file.display()));
    let hits = shown
        .lines()
        .filter(|l| l.contains("private key material"))
        .count();
    assert_eq!(hits, 1, "{shown}");
    assert_eq!(last_line(shown.trim_end()), adv_t0(), "{shown}");
}

/// T32 (spec 1.7), plan row P3-05. Mutants: the key always true; placed after `word_count`; true
/// for a Mnem set. Plan leg: the combine help example line.
#[test]
fn combine_json_language_defaulted_guards_the_phrase() {
    let o = ms(&["combine", "--json", "-"], &entr_set());
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(
        out_s(&o)
            .contains("\"language\":\"english\",\"language_defaulted\":true,\"word_count\":12"),
        "{}",
        out_s(&o)
    );
    let o = ms(&["combine", "--json", "-"], &mnem_set());
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(
        out_s(&o)
            .contains("\"language\":\"japanese\",\"language_defaulted\":false,\"word_count\":12"),
        "{}",
        out_s(&o)
    );
    let help = out_s(&ms(&["combine", "--help"], ""));
    assert!(
        help.lines().any(|l| l
            == "  ms combine --in shares.txt --json | jq -er 'select(.language_defaulted == false) | .phrase'"),
        "{help}"
    );
}

/// T64 GUARD (spec 1.7), plan row P3-06: no `language_defaulted` key outside phrase mode. Passes
/// on base. Mutant: the key emitted under `--to entropy` or `--to ms1`.
#[test]
fn language_defaulted_only_in_phrase_mode() {
    for set in [entr_set(), mnem_set()] {
        for to in ["entropy", "ms1"] {
            let o = ms(&["combine", "--to", to, "--json", "-"], &set);
            assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
            assert!(
                !out_s(&o).contains("language_defaulted"),
                "--to {to}: {}",
                out_s(&o)
            );
        }
    }
}

/// T33 (spec 1.8), plan row P3-07. Mutants: the label `mnem` with the language of the default;
/// an Entr card relabelled.
#[test]
fn verify_labels_a_mnem_card_with_its_language() {
    let o = ms(&["verify", "-"], JA_CARD);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "OK: valid mnem (japanese) (12 words, 51 chars)\n"
    );
    let o = ms(&["verify", "-"], ZERO_CARD);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), "OK: valid v0.1 entr (12 words, 50 chars)\n");
}

/// T62 (spec 1.8), plan row P3-08. Mutants: the message keeps `OK: `, or the old label.
#[test]
fn verify_json_message_names_mnem() {
    let o = ms(&["verify", "-", "--json"], JA_CARD);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"status\":\"valid\",\"message\":\"valid mnem (japanese) (12 words, 51 chars)\"}\n"
    );
}

/// T35 (spec 1.10), plan row P3-09. Mutants: the note twice, or in text mode only. Plan leg: the
/// Entr language note also under combine `--json`.
#[test]
fn language_and_separate_passphrase_stay_visible() {
    let o = ms(&["split", "--phrase", "-", "-k", "2", "-n", "3"], PH);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).matches(PASSPHRASE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );

    let set = entr_set();
    let o = ms(&["combine", "-"], &set);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).matches(PASSPHRASE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );
    assert_eq!(
        err_s(&o).matches(ENTR_LANGUAGE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );

    let o = ms(&["combine", "--json", "-"], &set);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).matches(PASSPHRASE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );
    assert_eq!(
        err_s(&o).matches(ENTR_LANGUAGE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );
}

/// T63 (spec 1.10), plan row P3-10. Mutants: the note before the share labels; absent from one
/// `--to` form.
#[test]
fn passphrase_note_places() {
    let o = ms(&["split", "--phrase", "-", "-k", "2", "-n", "3"], PH);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let err = err_s(&o);
    let lines: Vec<&str> = err.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "share 3 of 3:")
        .expect("share 3 of 3 label");
    assert_eq!(lines[at + 1], PASSPHRASE_NOTE, "{err}");
    assert_eq!(err.matches(PASSPHRASE_NOTE).count(), 1);

    let o = ms(
        &["split", "--phrase", "-", "-k", "2", "-n", "3", "--json"],
        PH,
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        err_s(&o).matches(PASSPHRASE_NOTE).count(),
        1,
        "{}",
        err_s(&o)
    );

    let set = entr_set();
    for to in ["phrase", "entropy", "ms1"] {
        let o = ms(&["combine", "--to", to, "--json", "-"], &set);
        assert_eq!(o.status.code(), Some(0), "--to {to}: {}", err_s(&o));
        assert_eq!(
            err_s(&o).lines().next(),
            Some(PASSPHRASE_NOTE),
            "--to {to}: {}",
            err_s(&o)
        );
    }
}

/// T46 (spec 1.17), plan row P3-11. Mutant: help keeps `2 ≤ K ≤ N ≤ 31`.
#[test]
fn split_help_states_the_k_bound() {
    let help = out_s(&ms(&["split", "--help"], ""));
    assert!(
        help.contains("Bounds: 2 \u{2264} K \u{2264} 9 and K \u{2264} N \u{2264} 31."),
        "{help}"
    );
}

/// T48 (spec 1.19), plan row P3-12. Mutants: combine keeps the old string; the repair `about`
/// sentence missing.
#[test]
fn exit_status_help_strings() {
    const SEED_READER: &str = "Exit status: 0 done; 2 invalid input (bad checksum, length, phrase or hex; empty input); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.";
    const HASHLOCK: &str = "Exit status: 0 done; 2 invalid input (bad hex, phrase or ms1; empty input); 8 refused (unsafe argument or output, or a digest-shaped phrase); 32 an I/O failure (added to the code); 64 a bad command line (sources, flag gates).";
    const INSPECT: &str = "Exit status: 0 the string would decode (or the share would combine); 2 would not decode, or would not combine (the report is printed); 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
    const VERIFY: &str = "Exit status: 0 valid (and the phrase matches); 1 the phrase does not match; 2 invalid input; 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
    const REPAIR: &str = "Exit status: 0 already valid; 20 corrected (16 repaired + 4 verify before use); 22 corrected, but not a card or share (--out not written); 2 uncorrectable, mixed case, or not a card or share; 8 refused (unsafe argument or output); 32 an I/O failure, added to the code, e.g. 52 for a lost corrected report; 64 a bad command line.";
    const SPLIT: &str = "Exit status: 0 done; 2 invalid input; 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line (K or N out of range).";
    const COMBINE: &str = "Exit status: 0 recovered; 2 invalid shares (bad checksum, the secret share, an inconsistent set, too few); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.";
    for (verb, want) in [
        ("encode", SEED_READER),
        ("decode", SEED_READER),
        ("derive", SEED_READER),
        ("hashlock", HASHLOCK),
        ("inspect", INSPECT),
        ("verify", VERIFY),
        ("repair", REPAIR),
        ("split", SPLIT),
        ("combine", COMBINE),
    ] {
        let help = out_s(&ms(&[verb, "--help"], ""));
        assert!(help.trim_end().ends_with(want), "{verb}: {help}");
    }
    let help = out_s(&ms(&["repair", "--help"], ""));
    assert!(
        help.contains("Type ? for each character after ms1 that you cannot read (up to 8, and then every other character must be right), or let repair fix up to 4 changed characters. Keep the original length and use one case throughout. With --out FILE, stdout carries no corrected string and no report."),
        "{help}"
    );
}

const CHECKSUM_SHORT: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7xf";

/// T73 (spec 1.19), plan row P3-13. Mutants: the suffix on the long code, or missing on decode.
#[test]
fn checksum_error_points_to_repair() {
    for verb in ["verify", "decode"] {
        let o = ms(&[verb, "-"], CHECKSUM_SHORT);
        assert_eq!(o.status.code(), Some(2), "{verb}: {}", err_s(&o));
        assert_eq!(
            err_s(&o),
            "error: BCH checksum invalid (short code); engraving error or transcription typo; ms repair --ms1 - may fix it\n",
            "{verb}"
        );
    }
    let help = out_s(&ms(&["repair", "--help"], ""));
    assert!(
        help.contains("Type ? for each character after ms1 that you cannot read (up to 8, and then every other character must be right), or let repair fix up to 4 changed characters."),
        "{help}"
    );
}

/// T75 GUARD (spec 1.19), plan row P3-14: the long code names no repair. Passes on base. Mutant:
/// the suffix added to the long code.
#[test]
fn long_code_checksum_error_names_no_repair() {
    let card = format!("ms1{}", "q".repeat(123));
    assert_eq!(card.len(), 126);
    let o = ms(&["inspect", "-"], &card);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(
        err_s(&o),
        "error: BCH checksum invalid (long code); engraving error or transcription typo\n"
    );
}

// ---------------------------------------------------------------------------------------------
// P4: repair advice per kind and `?` erasures (MS-09, MS-16; spec 1.9, 1.16).
// ---------------------------------------------------------------------------------------------

/// The 1.9 seed-card line, byte for byte.
const SEED_CARD_LINE: &str = "repair: correction UNVERIFIED \u{2014} a corrected seed card cannot be self-verified; confirm the derived address/xpub against a known-good copy before use; BIP-93 recommends confirming a corrected codex32 string";
/// The 1.9 hashlock-plate line, byte for byte.
const PLATE_LINE: &str = "repair: correction UNVERIFIED \u{2014} use `ms hashlock --kind <TYPE> --in FILE --no-engraving-card` with the hash type from your trusted wallet policy. Confirm the digest matches before use";
/// The 1.9 share line, byte for byte.
const SHARE_LINE: &str = "repair: correction UNVERIFIED \u{2014} a corrected K-of-N share cannot be self-verified; recombine it with the other shares (ms combine) and confirm the recovered seed's address/xpub or the preimage's ms hashlock digest against a trusted policy before use; BIP-93 recommends confirming a corrected codex32 string";
/// `<PL>`: the hashlock plate of the all-zero preimage.
const PLATE: &str = "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";
/// A split share of `<PH>` (2-of-3).
const SHARE_OF_PH: &str = "ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm";

/// `s` with the characters at the string indices `at` replaced by `ch`.
fn with_chars_at(s: &str, at: std::ops::RangeInclusive<usize>, ch: char) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| if at.contains(&i) { ch } else { c })
        .collect()
}

/// T41 (spec 1.16), plan row P4-04, with its plan leg (text mode). Mutants: exit 0 for a filled
/// result; the filled position reported as unchanged.
#[test]
fn missing_share_symbols_produce_an_unverified_candidate_only() {
    // 8 `?` at positions 6-13 of the data part of `<C>` (string indices 9..=16).
    let damaged = with_chars_at(ZERO_CARD, 9..=16, '?');
    assert_eq!(damaged.matches('?').count(), 8);
    let o = ms(&["repair", "--ms1", "-", "--json"], &damaged);
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["verdict"], "candidate", "{v}");
    let pos = v["repairs"][0]["corrected_positions"].as_array().unwrap();
    assert_eq!(pos.len(), 8, "{v}");
    for (i, p) in pos.iter().enumerate() {
        assert_eq!(p["position"], 6 + i, "{v}");
        assert_eq!(p["was"], "?", "{v}");
        assert_eq!(p["now"], "q", "{v}");
    }
    // Text mode: `'?' -> 'q'` per position, the corrected string, the seed-card line.
    let o = ms(&["repair", "--ms1", "-"], &damaged);
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let out = out_s(&o);
    assert_eq!(out.matches("'?' -> 'q'").count(), 8, "{out}");
    assert_eq!(last_line(&out), ZERO_CARD, "{out}");
    assert!(err_s(&o).lines().any(|l| l == SEED_CARD_LINE), "{}", err_s(&o));
}

/// T42 (spec 1.16), plan row P4-05. Mutant: solves for the erasures and ignores the substitution.
#[test]
fn eight_erasures_plus_one_substitution_is_never_exit_0() {
    for damaged in [
        "ms10entrs????????qqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p",
        "ms10entrs????????qqqqpqqqqqqqqqqqqqqqcj9sxraq34v7f",
    ] {
        let o = ms(&["repair", "--ms1", "-"], damaged);
        assert_eq!(o.status.code(), Some(2), "{damaged}: {}", err_s(&o));
        assert_eq!(out_s(&o), "", "{damaged}");
        assert_eq!(err_s(&o), UNCORRECTABLE, "{damaged}");
    }
}

/// T43 (spec 1.16), plan row P4-06 and its plan leg. Mutants: 9 erasures solved; the 49-character
/// `?` string prints the 1.15 text; a `?` in `ms1` treated as an erasure. The two HRP legs pass on
/// base (guard legs).
#[test]
fn nine_erasures_or_wrong_length_is_uncorrectable() {
    let nine = with_chars_at(ZERO_CARD, 9..=17, '?');
    assert_eq!(nine.matches('?').count(), 9);
    let o = ms(&["repair", "--ms1", "-"], &nine);
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), UNCORRECTABLE);

    let o = ms(
        &["repair", "--ms1", "-"],
        "ms10entrsqqqqqqqqqqq?qqqqqqqqqqqqqqqqcj9sxraq34v7",
    );
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), no_card_length(49, "50, 56, 62, 69 or 75"));

    // Plan leg: a `?` in `ms1` itself is not an erasure.
    let o = ms(
        &["repair", "--ms1", "-"],
        "m?10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f",
    );
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert_eq!(err_s(&o), "error: wrong HRP: got \"m?\", expected \"ms\"\n");
    let o = ms(
        &["repair", "--ms1", "-"],
        "ms?0entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f",
    );
    assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
    assert!(err_s(&o).starts_with("error: wrong HRP: got \""), "{}", err_s(&o));
}

/// T45 (spec 1.16), plan row P4-07. Mutant: the lowercase string still says `mixed case` (the base
/// fault, `?` read as an upper-case non-letter).
#[test]
fn strict_verbs_name_question_mark_as_invalid_character() {
    const WANT: &str = "error: invalid character '?' (not in codex32 alphabet)";
    let lower = "ms10entrs?qqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
    assert_eq!(lower.len(), 50);
    for verb in ["decode", "verify", "inspect"] {
        let o = ms(&[verb, "-"], lower);
        assert_eq!(o.status.code(), Some(2), "{verb}: {}", err_s(&o));
        assert_eq!(err_s(&o), format!("{WANT}\n"), "{verb}");
    }
    let upper = "MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F";
    for args in [
        &["combine", "-"][..],
        &["derive", "-"][..],
        &["hashlock", "--kind", "sha256", "--in", "-"][..],
    ] {
        let o = ms(args, upper);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", err_s(&o));
        assert_eq!(last_line(&err_s(&o)), WANT, "{args:?}");
    }
}

/// T66 (spec 1.16), plan row P4-08. Mutant: an upper-case `?` string refused.
#[test]
fn uppercase_erasure_is_filled() {
    let o = ms(
        &["repair", "--ms1", "-"],
        "MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F",
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    assert!(out_s(&o).contains("'?' -> 'q'"), "{}", out_s(&o));
    assert!(err_s(&o).lines().any(|l| l == SEED_CARD_LINE), "{}", err_s(&o));
}

/// T34 (spec 1.9), plan row P4-09. Mutant: one advice line for every kind. The not-a-card line is
/// asserted in `exit_codes_constellation.rs::repair_of_a_corrected_non_card_is_22`.
#[test]
fn erasure_repair_is_unverified_and_advice_matches_kind() {
    // `<PL>` with index 10 changed (`v` -> `q`): the hashlock-plate line, and only that line.
    let plate = with_chars_at(PLATE, 10..=10, 'q');
    assert_ne!(plate, PLATE);
    let o = ms(&["repair", "--ms1", "-"], &plate);
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let err = err_s(&o);
    assert!(err.lines().any(|l| l == PLATE_LINE), "{err}");
    assert!(!err.contains("seed card"), "{err}");
    assert!(!err.contains("K-of-N"), "{err}");

    // `<C>` with one `?`: the seed-card line.
    let o = ms(&["repair", "--ms1", "-"], &with_chars_at(ZERO_CARD, 12..=12, '?'));
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let err = err_s(&o);
    assert!(err.lines().any(|l| l == SEED_CARD_LINE), "{err}");
    assert!(!err.contains("--no-engraving-card"), "{err}");

    // The share with position 12 substituted: the share line.
    let sub = if SHARE_OF_PH.as_bytes()[12] == b'q' { 'p' } else { 'q' };
    let o = ms(&["repair", "--ms1", "-"], &with_chars_at(SHARE_OF_PH, 12..=12, sub));
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let err = err_s(&o);
    assert!(err.lines().any(|l| l == SHARE_LINE), "{err}");
    assert!(!err.contains("seed card"), "{err}");
}
