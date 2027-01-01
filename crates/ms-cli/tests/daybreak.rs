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
const LONG_GAP_9: &str = "error: 9 unreadable characters in a row: this version of ms does not do this repair (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 codex32 can correct up to 13 unreadable characters in a row: keep it.\n";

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
            "error: string length 54 not in allowed lengths [50, 51, 56, 58, 62, 64, 69, 70, 75, 77]",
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
    // The length is named as `ms repair` names it for the same share (deep read 2026-12-25).
    assert_eq!(
        first,
        "note: share 1 of 2: 49 characters is not a length this card can have (50, 51, 56, 58, 62, 64, 69, 70, 75 or 77): a character is extra or missing (look for a correction mark)"
    );
    let repair = ms(&["repair", "--ms1", "-"], short);
    assert_eq!(
        err_s(&repair),
        format!(
            "error: {}\n",
            first.strip_prefix("note: share 1 of 2: ").unwrap()
        )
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
    format!("{EM} it is on this screen and in the terminal's scrollback: clear both when done (to save it instead, use --out with a new file name)")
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
    assert!(
        script_available(),
        "terminal test requires util-linux script on PATH"
    );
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
        help.lines()
            .any(|l| l == "  ms combine --in shares.txt --json | jq -r .phrase"),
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
        .position(|l| l.starts_with("3 shares on stdout, "))
        .expect("the count line");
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

    // ms#78 review s1 I1: with `--out` the write comes first, so `ms: replaced f` precedes the note.
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("s.txt"), &set).unwrap();
    std::fs::write(d.path().join("f"), "old").unwrap();
    let o = ms_in(
        d.path(),
        &["combine", "--in", "s.txt", "--replace", "--out", "f"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let err = err_s(&o);
    let mut ls = err.lines();
    assert_eq!(ls.next(), Some("ms: replaced f"), "{err}");
    assert_eq!(ls.next(), Some(PASSPHRASE_NOTE), "{err}");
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
    const SEED_WRITER: &str = "Exit status: 0 done; 2 invalid input (bad checksum, length, phrase or hex; empty input); 8 refused (unsafe argument or output, including --out naming the --in file or a file read on stdin); 32 an I/O failure (added to the code); 64 a bad command line.";
    const HASHLOCK: &str = "Exit status: 0 done; 2 invalid input (bad hex, phrase or ms1; empty input); 8 refused (unsafe argument or output, including --out naming the --in file or a file read on stdin, or a digest-shaped phrase); 32 an I/O failure (added to the code); 64 a bad command line (sources, flag gates).";
    const INSPECT: &str = "Exit status: 0 the string would decode (or the share would combine); 2 would not decode, or would not combine (the report is printed); 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
    const VERIFY: &str = "Exit status: 0 valid (and the phrase matches); 1 the phrase does not match; 2 invalid input; 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
    const REPAIR: &str = "Exit status: 0 already valid; 20 corrected (16 repaired + 4 verify before use); 22 corrected, but not a card or share (--out not written); 2 uncorrectable, mixed case, or not a card or share; 8 refused (unsafe argument or output, including --out naming the --in file or a file read on stdin); 32 an I/O failure, added to the code, e.g. 52 for a lost corrected report; 64 a bad command line.";
    const SPLIT: &str = "Exit status: 0 done; 2 invalid input; 8 refused (unsafe argument or output, including --out naming the --in file or a file read on stdin); 32 an I/O failure (added to the code); 64 a bad command line (K or N out of range).";
    const COMBINE: &str = "Exit status: 0 recovered; 2 invalid shares (bad checksum, the secret share, an inconsistent set, too few); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.";
    for (verb, want) in [
        ("encode", SEED_WRITER),
        ("decode", SEED_WRITER),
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
const PLATE_LINE: &str = "repair: correction UNVERIFIED \u{2014} use `ms hashlock --kind <KIND> --in FILE --no-engraving-card` with the hash type from your trusted wallet policy. Confirm the digest matches before use";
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
    assert!(
        err_s(&o).lines().any(|l| l == SEED_CARD_LINE),
        "{}",
        err_s(&o)
    );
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
    // Nine in a row is a long gap (deep read 2026-12-25), not "uncorrectable".
    assert_eq!(err_s(&o), LONG_GAP_9);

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
    assert_eq!(
        err_s(&o),
        "error: wrong HRP: the string does not begin with \"ms1\"\n"
    );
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
    assert!(
        err_s(&o).lines().any(|l| l == SEED_CARD_LINE),
        "{}",
        err_s(&o)
    );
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
    let o = ms(
        &["repair", "--ms1", "-"],
        &with_chars_at(ZERO_CARD, 12..=12, '?'),
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let err = err_s(&o);
    assert!(err.lines().any(|l| l == SEED_CARD_LINE), "{err}");
    assert!(!err.contains("--no-engraving-card"), "{err}");

    // The share with position 12 substituted: the share line.
    let sub = if SHARE_OF_PH.as_bytes()[12] == b'q' {
        'p'
    } else {
        'q'
    };
    let o = ms(
        &["repair", "--ms1", "-"],
        &with_chars_at(SHARE_OF_PH, 12..=12, sub),
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    let err = err_s(&o);
    assert!(err.lines().any(|l| l == SHARE_LINE), "{err}");
    assert!(!err.contains("seed card"), "{err}");
}

// ---------------------------------------------------------------------------------------------
// P5: `--out FILE` on encode, split, repair and hashlock (BRIAN-1, DP2, DP3, Q2)
// ---------------------------------------------------------------------------------------------

/// How many lines of `text` are exactly `line`.
fn count_lines(text: &str, line: &str) -> usize {
    text.lines().filter(|l| *l == line).count()
}

/// Run `ms <args>` in `dir` with `stdin` written exactly as given; stdout and stderr are pipes.
fn ms_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> Output {
    use std::io::Write;
    let mut child = StdCommand::new(MS)
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut sin = child.stdin.take().unwrap();
    let _ = sin.write_all(stdin.as_bytes());
    drop(sin);
    child.wait_with_output().unwrap()
}

/// `<C>` with its last character substituted (one correctable error, position 46).
const ZERO_CARD_P: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p";
const ZERO_HEX: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const RANDOM_REPLACE: &str = "error: --random never permits --replace: a random preimage cannot be re-made, so ms never overwrites a file with it. Give --out a new name.\n";
const EMIT_RECORD_OUT: &str = "--emit-record has nowhere to print the `phrase:` record under --no-engraving-card: with --out FILE the record goes on the card, because FILE holds only the preimage and stdout carries only public output. Drop --no-engraving-card to get it on the card.";
const TRAIL_RECORD: &str = "phrase:68617264656e65642c747261696c";

fn mode_of(p: &std::path::Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

fn json_keys(stdout: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(stdout).unwrap();
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

/// T02 (spec 1.1 DP2 encode), plan row P5-01. Mutants: `--json` prints `ms1` or `entropy_hex`;
/// the file is created wider than 0600.
#[test]
fn encode_out_json_prints_public_fields_only() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "c.ms1", "--json"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"language\":\"english\",\"word_count\":12}\n"
    );
    assert!(!err_s(&o).contains("warning:"), "{}", err_s(&o));
    assert_eq!(
        std::fs::read_to_string(d.path().join("c.ms1")).unwrap(),
        format!("{ZERO_CARD}\n")
    );
    assert_eq!(mode_of(&d.path().join("c.ms1")), 0o600);
}

/// T03 (spec 1.1 DP2 split), plan row P5-02. Mutant: `shares` kept in the JSON.
#[test]
fn split_out_json_prints_no_shares() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &[
            "split", "--phrase", "-", "-k", "2", "-n", "3", "--out", "s.txt", "--json",
        ],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let mut want = vec!["schema_version", "k", "n", "id", "kind"];
    want.sort();
    assert_eq!(json_keys(&out_s(&o)), want);
    assert!(!out_s(&o).contains("ms1"), "{}", out_s(&o));
    let body = std::fs::read_to_string(d.path().join("s.txt")).unwrap();
    assert_eq!(body.lines().count(), 3, "{body}");
    assert!(!err_s(&o).contains("warning: stdout"), "{}", err_s(&o));
}

/// T04 (spec 1.1 DP2 repair), plan row P5-03. Mutant: `was`/`now` or `corrected_chunks` kept.
#[test]
fn repair_out_json_prints_positions_only() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &["repair", "--ms1", "-", "--out", "o.ms1", "--json"],
        &format!("{ZERO_CARD_P}\n"),
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"schema_version\":\"1\",\"kind\":\"ms1\",\"verdict\":\"candidate\",\"repairs\":[{\"chunk_index\":0,\"corrected_positions\":[{\"position\":46}]}]}\n"
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join("o.ms1")).unwrap(),
        format!("{ZERO_CARD}\n")
    );
    assert!(!err_s(&o).contains("warning: stdout"), "{}", err_s(&o));
}

/// T05 (spec 1.1 DP2 hashlock, the card), plan row P5-04. Mutants: `preimage_hex` kept; the card's
/// line 1 left as the text-mode line.
#[test]
fn hashlock_out_json_omits_the_preimage() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &[
            "hashlock", "--hex", "-", "--kind", "sha256", "--out", "h.ms1", "--json",
        ],
        &format!("{ZERO_HEX}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o),
        "{\"digest\":\"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925\",\"hash_operand\":\"sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925\",\"hash_record\":\"hash:66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925\",\"kind\":\"sha256\",\"schema_version\":\"1\",\"source\":\"preimage supplied (--hex)\"}\n"
    );
    let err = err_s(&o);
    assert!(err.contains("preimage (ms1):  written to h.ms1\n"), "{err}");
    assert!(!err.contains(ZERO_HEX), "{err}");
    // Plan leg: the card under `--out FILE --json`.
    assert_eq!(
        err.lines().next().unwrap(),
        "THE PREIMAGE -- the secret -- is in h.ms1, not on this card. The JSON on stdout carries only public fields."
    );
    assert!(
        err.contains("preimage (hex):  not printed; `ms decode --in` on that file prints it\n"),
        "{err}"
    );
    assert!(!err.contains("warning: stdout"), "{err}");
}

/// T06 (spec 1.1 DP3), plan row P5-05 and its plan leg. Mutants: the report still printed; the
/// advisory still fires; the line only when n > 0; a non-card written.
#[test]
fn repair_out_text_prints_no_report() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &["repair", "--ms1", "-", "--out", "o.ms1"],
        &format!("{ZERO_CARD_P}\n"),
    );
    assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    let err = err_s(&o);
    assert!(
        err.lines()
            .any(|l| l == "repair: wrote the private file. Corrected symbols: 1"),
        "{err}"
    );
    assert!(!err.contains("warning: stdout"), "{err}");
    assert_eq!(
        std::fs::read_to_string(d.path().join("o.ms1")).unwrap(),
        format!("{ZERO_CARD}\n")
    );

    // A clean string: the same line with 0, exit 0.
    let o = ms_in(
        d.path(),
        &["repair", "--ms1", "-", "--out", "clean.ms1"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert!(
        err_s(&o)
            .lines()
            .any(|l| l == "repair: wrote the private file. Corrected symbols: 0"),
        "{}",
        err_s(&o)
    );

    // Exit 22 (a corrected non-card): nothing written, stdout empty, the 1.9 not-a-card line.
    let mut data = vec![0x00u8];
    data.extend_from_slice(&[0u8; 16]);
    let good = ms_codec::codex32::Codex32String::from_seed(
        "ms",
        0,
        "zzzz",
        ms_codec::codex32::Fe::S,
        &data,
    )
    .unwrap()
    .to_string();
    let damaged = with_chars_at(
        &good,
        12..=12,
        if good.as_bytes()[12] == b'q' {
            'p'
        } else {
            'q'
        },
    );
    let o = ms_in(
        d.path(),
        &["repair", "--ms1", "-", "--out", "nc.ms1"],
        &format!("{damaged}\n"),
    );
    assert_eq!(o.status.code(), Some(22), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    let err = err_s(&o);
    assert!(
        err.lines().any(
            |l| l == "repair: correction UNVERIFIED \u{2014} do not use or engrave this result"
        ),
        "{err}"
    );
    assert!(
        err.contains("was not written: the corrected string is not a card"),
        "{err}"
    );
    assert!(!err.contains("wrote the private file"), "{err}");
    assert!(!d.path().join("nc.ms1").exists());
}

/// T07 (spec 1.1 BRIAN-1), plan row P5-06 and its plan leg. Mutants: overwrites (base); the text
/// without the verb; a dangling symlink treated as absent.
#[test]
fn existing_out_is_refused_and_names_replace() {
    let want = |verb: &str| {
        format!(
            "error: the --out file already exists; ms {verb} will not overwrite it (choose another file, or add --replace to overwrite it)\n"
        )
    };
    let cases: [(&str, Vec<&str>, String); 3] = [
        (
            "encode",
            vec!["encode", "--phrase", "-", "--out", "o.txt"],
            format!("{PH}\n"),
        ),
        (
            "repair",
            vec!["repair", "--ms1", "-", "--out", "o.txt"],
            format!("{ZERO_CARD}\n"),
        ),
        (
            "hashlock",
            vec![
                "hashlock", "--hex", "-", "--kind", "sha256", "--out", "o.txt",
            ],
            format!("{ZERO_HEX}\n"),
        ),
    ];
    for (verb, args, stdin) in &cases {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("o.txt"), "old\n").unwrap();
        let o = ms_in(d.path(), args, stdin);
        assert_eq!(o.status.code(), Some(8), "{verb}: {}", err_s(&o));
        assert_eq!(err_s(&o), want(verb), "{verb}");
        assert_eq!(out_s(&o), "", "{verb}");
        assert_eq!(
            std::fs::read_to_string(d.path().join("o.txt")).unwrap(),
            "old\n"
        );
    }

    // Plan leg: a dangling symlink, a hard link and a symlink to a regular file are refused too.
    let d = tempfile::tempdir().unwrap();
    let args = ["encode", "--phrase", "-", "--out", "o.txt"];
    std::os::unix::fs::symlink("nowhere", d.path().join("o.txt")).unwrap();
    let o = ms_in(d.path(), &args, &format!("{PH}\n"));
    assert_eq!(o.status.code(), Some(8), "dangling: {}", err_s(&o));
    assert_eq!(err_s(&o), want("encode"));
    assert!(!d.path().join("nowhere").exists());
    // The refusal comes before anything is read: a bad phrase on stdin does not change it.
    let o = ms_in(d.path(), &args, "not a phrase\n");
    assert_eq!(
        o.status.code(),
        Some(8),
        "dangling, bad input: {}",
        err_s(&o)
    );
    assert_eq!(err_s(&o), want("encode"));

    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("other"), "old\n").unwrap();
    std::fs::hard_link(d.path().join("other"), d.path().join("o.txt")).unwrap();
    let o = ms_in(d.path(), &args, &format!("{PH}\n"));
    assert_eq!(o.status.code(), Some(8), "hard link: {}", err_s(&o));
    assert_eq!(err_s(&o), want("encode"));
    assert_eq!(
        std::fs::read_to_string(d.path().join("other")).unwrap(),
        "old\n"
    );

    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("target"), "old\n").unwrap();
    std::os::unix::fs::symlink("target", d.path().join("o.txt")).unwrap();
    let o = ms_in(d.path(), &args, &format!("{PH}\n"));
    assert_eq!(o.status.code(), Some(8), "symlink: {}", err_s(&o));
    assert_eq!(err_s(&o), want("encode"));
    assert_eq!(
        std::fs::read_to_string(d.path().join("target")).unwrap(),
        "old\n"
    );

    // Under `--json` stdout is the Refused envelope only.
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("o.txt"), "old\n").unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "o.txt", "--json"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(8), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused", "{v}");
    assert_eq!(v["error"]["exit_code"], 8, "{v}");
    assert_eq!(
        format!("error: {}\n", v["error"]["message"].as_str().unwrap()),
        want("encode")
    );
    assert_eq!(err_s(&o), "");
}

/// T08 (spec 1.1 BRIAN-1), plan row P5-07. Mutant: `--replace` accepted but no `ms: replaced` line.
#[test]
fn replace_overwrites_with_the_replaced_line() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("o.txt"), "old\n").unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "o.txt", "--replace"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(err_s(&o).lines().next().unwrap(), "ms: replaced o.txt");
    assert_eq!(
        std::fs::read_to_string(d.path().join("o.txt")).unwrap(),
        format!("{ZERO_CARD}\n")
    );
}

/// T09 (spec 1.1 BRIAN-1), plan row P5-08. Mutant: exit 64 from clap with the wrong text.
#[test]
fn replace_without_out_is_a_usage_error() {
    let d = tempfile::tempdir().unwrap();
    let want = "error: --replace requires --out FILE\n";
    for (args, stdin) in [
        (
            vec!["repair", "--ms1", "-", "--replace"],
            format!("{ZERO_CARD}\n"),
        ),
        (
            vec!["encode", "--phrase", "-", "--replace", "--out", "-"],
            format!("{PH}\n"),
        ),
        (
            vec!["hashlock", "--hex", "-", "--kind", "sha256", "--replace"],
            format!("{ZERO_HEX}\n"),
        ),
    ] {
        let o = ms_in(d.path(), &args, &stdin);
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", err_s(&o));
        assert_eq!(err_s(&o), want, "{args:?}");
        assert_eq!(out_s(&o), "", "{args:?}");
    }
    assert!(!d.path().join("-").exists());
}

/// T10 (spec 1.1 BRIAN-1), plan row P5-09. Mutants: `--random --replace` accepted without `--out`;
/// `r.ms1` written.
#[test]
fn random_preimages_never_offer_replacement_even_with_explicit_opt_in() {
    let d = tempfile::tempdir().unwrap();
    for args in [
        vec!["hashlock", "--random", "--replace"],
        vec!["hashlock", "--random", "--replace", "--out", "r.ms1"],
    ] {
        let o = ms_in(d.path(), &args, "");
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", err_s(&o));
        assert_eq!(err_s(&o), RANDOM_REPLACE, "{args:?}");
        assert_eq!(out_s(&o), "", "{args:?}");
    }
    assert!(!d.path().join("r.ms1").exists());
}

/// T11 (spec 1.1 DP2), plan row P5-10, GUARD. The patch's `--also-print-secret` flag is not taken.
/// Mutant: the flag added to a verb.
#[test]
fn also_print_secret_is_not_an_option() {
    let d = tempfile::tempdir().unwrap();
    for verb in ["encode", "split", "repair", "hashlock"] {
        let o = ms_in(d.path(), &[verb, "--also-print-secret"], "");
        assert_eq!(o.status.code(), Some(64), "{verb}: {}", err_s(&o));
        assert!(
            err_s(&o).contains("unexpected argument"),
            "{verb}: {}",
            err_s(&o)
        );
    }
}

/// T51 (spec 1.1 DP2, Q2), plan row P5-12 and its plan leg. Mutants: the record left in the JSON;
/// the `THIS RECORD CARRIES THE PHRASE` notice dropped with it.
#[test]
fn hashlock_emit_record_out_json_keeps_the_record_on_the_card() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &[
            "hashlock",
            "--hashlock-phrase-stdin",
            "--emit-record",
            "--out",
            "h.ms1",
            "--json",
        ],
        "trail\n",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        json_keys(&out_s(&o)),
        [
            "digest",
            "digests_by_kind",
            "hash_operand",
            "hash_record",
            "kind",
            "kind_specified",
            "method",
            "phrase_chars",
            "schema_version",
            "source",
            "warnings"
        ]
    );
    let err = err_s(&o);
    assert_eq!(
        err.lines().next().unwrap(),
        "THE PREIMAGE -- the secret -- is in h.ms1. THIS CARD CARRIES THE PHRASE RECORD -- also secret. The JSON on stdout carries only public fields."
    );
    assert!(
        err.contains(&format!("record (phrase): {TRAIL_RECORD}\n")),
        "{err}"
    );
    assert!(err.contains("THIS RECORD CARRIES THE PHRASE."), "{err}");
    assert!(!err.contains("warning: stdout"), "{err}");
}

/// T52 (spec 1.1 DP2, Q2), plan row P5-13. Mutant: the base refusal text (`in text mode the record
/// goes on the card`).
#[test]
fn hashlock_emit_record_without_card_and_out_file_is_usage() {
    let d = tempfile::tempdir().unwrap();
    let base = [
        "hashlock",
        "--hashlock-phrase-stdin",
        "--emit-record",
        "--no-engraving-card",
    ];
    let mut text = base.to_vec();
    text.extend_from_slice(&["--out", "h.ms1"]);
    let o = ms_in(d.path(), &text, "trail\n");
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(out_s(&o), "");
    assert_eq!(err_s(&o), format!("error: {EMIT_RECORD_OUT}\n"));

    let mut json = text.clone();
    json.push("--json");
    let o = ms_in(d.path(), &json, "trail\n");
    assert_eq!(o.status.code(), Some(64), "{}", err_s(&o));
    assert_eq!(err_s(&o), "");
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Usage", "{v}");
    assert_eq!(v["error"]["message"], EMIT_RECORD_OUT, "{v}");
    assert!(!d.path().join("h.ms1").exists());

    // Without `--out`, `--json --no-engraving-card` keeps `phrase_record` in the JSON (base pin).
    let mut keep = base.to_vec();
    keep.push("--json");
    let o = ms_in(d.path(), &keep, "trail\n");
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["phrase_record"], TRAIL_RECORD, "{v}");
}

/// T59 (spec 1.1 *What exists*), plan row P5-15 (the decode leg is the P6 extension at its end). Mutants: a directory, a
/// socket or a loop named as existing (exit 8, names `--replace`).
#[test]
fn out_directory_socket_or_link_loop_is_a_write_failure() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("dd")).unwrap();
    let args = ["encode", "--phrase", "-", "--out", "dd"];
    let o = ms_in(d.path(), &args, &format!("{PH}\n"));
    let stderr = err_s(&o);
    assert_eq!(o.status.code(), Some(32), "{}", stderr);
    assert!(
        stderr
            .contains("ms: cannot write the output: the --out file: Is a directory (os error 21)"),
        "{}",
        stderr
    );
    assert!(!stderr.contains("--replace"), "{}", stderr);
    let mut with = args.to_vec();
    with.push("--replace");
    let o = ms_in(d.path(), &with, &format!("{PH}\n"));
    let stderr = err_s(&o);
    assert_eq!(o.status.code(), Some(32), "{}", stderr);
    assert!(!stderr.contains("ms: replaced"), "{}", stderr);

    std::os::unix::fs::symlink("dl", d.path().join("dl")).unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "dl"],
        &format!("{PH}\n"),
    );
    let stderr = err_s(&o);
    assert_eq!(o.status.code(), Some(32), "{}", stderr);
    // The text after the prefix is the C library's own, and the errno number is the OS's
    // (ELOOP is 40 on Linux, 62 on macOS: `sys/errno.h`). Ask the OS what opening the loop
    // says, and expect that exact text.
    let loop_err = std::fs::File::open(d.path().join("dl")).unwrap_err();
    assert_eq!(loop_err.raw_os_error(), Some(libc::ELOOP), "{loop_err}");
    assert!(
        stderr.contains(&format!(
            "ms: cannot write the output: the --out file: {loop_err}"
        )),
        "{} (the OS says: {loop_err})",
        stderr
    );
    assert!(!stderr.contains("--replace"), "{}", stderr);

    let _sock = std::os::unix::net::UnixListener::bind(d.path().join("so")).unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "so"],
        &format!("{PH}\n"),
    );
    let stderr = err_s(&o);
    assert_eq!(o.status.code(), Some(32), "{}", stderr);
    assert!(!stderr.contains("--replace"), "{}", stderr);
    assert!(!stderr.contains("already exists"), "{}", stderr);

    // P6 leg: `ms decode --out dd < c.ms1` is a write failure too.
    let o = ms_in(
        d.path(),
        &["decode", "--out", "dd"],
        &format!("{ZERO_CARD}\n"),
    );
    let stderr = err_s(&o);
    assert_eq!(o.status.code(), Some(32), "{}", stderr);
    assert!(
        stderr
            .contains("ms: cannot write the output: the --out file: Is a directory (os error 21)"),
        "{}",
        stderr
    );
    assert!(!stderr.contains("--replace"), "{}", stderr);
}

/// T60 (spec 1.1 *What exists*), plan row P5-16. Mutant: `Path::exists` used (a FIFO refused, exit 8).
#[test]
fn out_fifo_is_a_stream_written_without_replace() {
    use std::io::Read;
    let d = tempfile::tempdir().unwrap();
    let ff = d.path().join("ff");
    let c = std::ffi::CString::new(ff.to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    for extra in [None, Some("--replace")] {
        let ff2 = ff.clone();
        let reader = std::thread::spawn(move || {
            let mut s = String::new();
            std::fs::File::open(ff2)
                .unwrap()
                .read_to_string(&mut s)
                .unwrap();
            s
        });
        let mut args = vec!["encode", "--phrase", "-", "--out", "ff"];
        args.extend(extra);
        let o = ms_in(d.path(), &args, &format!("{PH}\n"));
        assert_eq!(o.status.code(), Some(0), "{extra:?}: {}", err_s(&o));
        assert_eq!(
            reader.join().unwrap(),
            format!("{ZERO_CARD}\n"),
            "{extra:?}"
        );
        assert!(
            !err_s(&o).contains("ms: replaced"),
            "{extra:?}: {}",
            err_s(&o)
        );
        assert!(
            !err_s(&o).contains("already exists"),
            "{extra:?}: {}",
            err_s(&o)
        );
    }
}

/// T61 (spec 1.1 *What exists*), plan row P5-17, GUARD. `/dev/null` is a stream, not an existing
/// file; ms-cli takes io-lib 0.1.7, which writes into it (0.1.6: no mode change on a character
/// device), so the write succeeds with exit 0 (architect-constellation-replace-1213 U5 row:
/// `--out /dev/null` exits 0). Mutant: `/dev/null` refused as existing.
#[test]
fn out_dev_null_is_not_an_existing_file() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "/dev/null"],
        &format!("{PH}\n"),
    );
    assert!(!err_s(&o).contains("already exists"), "{}", err_s(&o));
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
}

/// T67 (spec 1.1 DP1, *What exists*), plan row P5-18 (encode, repair, split and hashlock legs; the
/// combine and decode legs are the P6 extension at its end). stdout is a pipe. The macOS-specific
/// path (the name decides although its stat differs from fd 1's) is pinned by the unit rows in
/// `out.rs` (`dev_stdout_names_stdout_whatever_its_stat`), not here. Mutants: `/dev/stdout` treated as a file (no advisory);
/// the advisory twice; the stream rule applied to encode and combine only.
#[test]
fn out_naming_stdout_fires_the_advisory() {
    let d = tempfile::tempdir().unwrap();
    let p = adv_p();

    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--out", "/dev/stdout"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), format!("{ZERO_CARD}\n"));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));
    assert!(!err_s(&o).contains("ms: replaced"), "{}", err_s(&o));

    let o = ms_in(
        d.path(),
        &["encode", "--phrase", "-", "--json", "--out", "/dev/stdout"],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));

    let o = ms_in(
        d.path(),
        &["repair", "--ms1", "-", "--out", "/dev/stdout"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), format!("{ZERO_CARD}\n"));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));

    let o = ms_in(
        d.path(),
        &[
            "split",
            "--phrase",
            "-",
            "-k",
            "2",
            "-n",
            "3",
            "--out",
            "/dev/stdout",
        ],
        &format!("{PH}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(
        out_s(&o).lines().filter(|l| l.starts_with("ms1")).count(),
        3,
        "{}",
        out_s(&o)
    );
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));

    let o = ms_in(
        d.path(),
        &[
            "hashlock",
            "--hex",
            "-",
            "--kind",
            "sha256",
            "--out",
            "/dev/stdout",
        ],
        &format!("{ZERO_HEX}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(out_s(&o).contains(PLATE_ZERO), "{}", out_s(&o));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));

    // P6 legs: combine and decode (plan row P6, T67).
    std::fs::write(d.path().join("s.txt"), format!("{}\n", entr_set())).unwrap();
    let o = ms_in(
        d.path(),
        &[
            "combine",
            "--in",
            "s.txt",
            "--to",
            "ms1",
            "--out",
            "/dev/stdout",
        ],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert_eq!(out_s(&o), format!("{ZERO_CARD}\n"));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));
    assert!(!err_s(&o).contains("ms: replaced"), "{}", err_s(&o));

    let o = ms_in(
        d.path(),
        &["decode", "--out", "/dev/stdout"],
        &format!("{ZERO_CARD}\n"),
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(out_s(&o).contains(PH), "{}", out_s(&o));
    assert_eq!(count_lines(&err_s(&o), &p), 1, "{}", err_s(&o));

    // A regular file that stdout was redirected to is not a stream: `--replace` writes a new file
    // and the advisory does not fire.
    let o = StdCommand::new("bash")
        .current_dir(d.path())
        .args([
            "-c",
            "$MS combine --in s.txt --to ms1 --replace --out f > f",
        ])
        .env("MS", MS)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(!err_s(&o).contains(EM), "{}", err_s(&o));
}

/// `<PL>` for the zero preimage (`ms hashlock --hex` of 64 zeros).
const PLATE_ZERO: &str =
    "ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk";

fn help_of(args: &[&str]) -> String {
    let o = ms(args, "");
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    out_s(&o).split_whitespace().collect::<Vec<_>>().join(" ")
}

const REPLACE_HELP: &str = "--replace Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has.";
const ENCODE_OUT_HELP: &str = "--out <FILE> Write a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. `-` means stdout and cannot be used with --json.";

/// Plan row P5-19 (spec 1.1 help texts). Mutants: the patch's flag text; `--replace` missing from a
/// verb's help; the encode and repair `--out` text on split.
#[test]
fn out_and_replace_help_texts_are_exact() {
    for verb in ["encode", "repair"] {
        let h = help_of(&[verb, "--help"]);
        assert!(h.contains(ENCODE_OUT_HELP), "{verb}: {h}");
        assert!(h.contains(REPLACE_HELP), "{verb}: {h}");
    }
    let h = help_of(&["hashlock", "--help"]);
    assert!(
        h.contains("--out <FILE> Write the preimage ms1 string to a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. With --random or --random-phrase an existing FILE is always refused, and --replace is a usage error (exit 64). The public digest stays on stdout, so a file that stdout is redirected to may not be FILE; nor may the --in file (refused, exit 8, even with --replace). `-` means no file: the preimage goes on the card (refused with --json, --random or --random-phrase, exit 64)."),
        "{h}"
    );
    assert!(h.contains(REPLACE_HELP), "{h}");
    // Split keeps its base `--out` text and has no `--replace`.
    let h = help_of(&["split", "--help"]);
    assert!(!h.contains("--replace"), "{h}");
    assert!(!h.contains("Write a new owner-only file (0600)."), "{h}");
    assert!(
        h.contains("FILE must not exist: each run draws a new share set"),
        "{h}"
    );
}

/// Plan row P5-20 (spec 1.1 help texts). Mutants: `--json` help keeps "It carries the secret." alone;
/// the `--emit-record` paragraph without the `--out FILE` clause.
#[test]
fn hashlock_json_and_emit_record_help_texts_are_exact() {
    let h = help_of(&["hashlock", "--help"]);
    assert!(
        h.contains("One JSON object on stdout in place of the record line. It carries the secret, except under --out FILE: then only public fields."),
        "{h}"
    );
    assert!(
        h.contains("Also print a `phrase:` record for `me sysw pack --pack-preimage`, so a PHRASE-form plate can be cut from this phrase without hand-encoding the hex. Requires a phrase source: `--hex` and `--random` have no phrase to record, and asking for one there is a usage error rather than a silent omission. THE RECORD CARRIES THE PHRASE, so it goes on the card and never in the stdout record. Under --json without --out FILE it is in the object (`phrase_record`) instead of on the card; with --out FILE it stays on the card, because the JSON then carries only public fields. Without the card it has nowhere else to go, so --emit-record --no-engraving-card is refused (exit 64) unless --json is given without --out FILE."),
        "{h}"
    );
}

/// Plan row P5-21, GUARD (closes `ms-hashlock-random-json-only-copy`). Mutant: the notice dropped
/// under `--json --out FILE` once the JSON carries only public fields.
#[test]
fn hashlock_random_json_out_prints_the_only_copy_notice() {
    let d = tempfile::tempdir().unwrap();
    let o = ms_in(
        d.path(),
        &["hashlock", "--random", "--json", "--out", "r.ms1"],
        "",
    );
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
    assert!(
        err_s(&o).contains("No phrase exists, so nothing can be guessed, and nothing can be remembered. The file you just wrote is the only copy until you cut the plate."),
        "{}",
        err_s(&o)
    );
    assert!(d.path().join("r.ms1").is_file());
}

// ---------------------------------------------------------------------------------------------
// P7: docs (MS-03, MS-11, DP4)
// ---------------------------------------------------------------------------------------------

fn read_repo_file(rel: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

/// T28 (spec 1.3, 1.11, DP4), plan row P7-01. Mutants: the patch's `development build` wording;
/// a README that keeps `< seed.txt` or "tagged release above predates"; an Output rules bullet
/// reworded; the MS-03 paragraph or the `--out` example line not in `ms encode --help`.
#[test]
fn private_guidance_avoids_shell_file_examples() {
    let readmes = [
        ("README.md", read_repo_file("README.md")),
        (
            "crates/ms-cli/README.md",
            read_repo_file("crates/ms-cli/README.md"),
        ),
        (
            "crates/ms-codec/README.md",
            read_repo_file("crates/ms-codec/README.md"),
        ),
    ];
    for (name, r) in &readmes {
        assert!(!r.contains("< seed.txt"), "{name} keeps `< seed.txt`");
        assert!(
            !r.contains("tagged release above predates"),
            "{name} keeps the predates sentence"
        );
        assert!(
            !r.contains("development build"),
            "{name} contains `development build`"
        );
    }
    let label = "**Label the backup \u{201c}ms1\u{201d} and record its kind**";
    assert!(
        readmes[0].1.contains(label),
        "root README lacks the label paragraph"
    );
    assert!(
        readmes[2].1.contains(label),
        "ms-codec README lacks the label paragraph"
    );
    let codec = &readmes[2].1;
    assert!(codec.lines().any(|l| l == "## Ownership and wiping"));
    assert!(codec.contains("ms-codec accepts one to eight"));
    assert!(codec.contains(
        "Each returns a wiping owner, or `None` for the wrong kind; `into_entropy` also returns the Mnem language byte (`None` for Entr)."
    ));

    let cli = &readmes[1].1;
    assert!(
        cli.lines().any(|l| l == "## Quickstart"),
        "heading `## Quickstart`"
    );
    assert!(cli.lines().any(|l| l == "### Output rules"));
    for bullet in [
        "- `encode`, `repair`, `decode`, `combine` and `hashlock` (non-random) write `--out FILE` owner-only (0600) and refuse an existing FILE (exit 8); `--replace` permits replacing it, including the target of a symlink, and prints `ms: replaced <path>` on stderr. `split` and `hashlock --random` always refuse an existing FILE: their output cannot be re-made.",
        "- With `--out FILE` the secret goes to FILE only (`hashlock --emit-record` also prints the `phrase:` record, a secret, on the stderr card). Stdout keeps only public output: `--json` prints only public fields (every verb with `--out`), `repair` prints no report, and `decode` and `combine` print no secret line. A hashlock's public digest still goes to stdout.",
        "- Shell redirection can create a file that other accounts can read. Use `--out FILE`, or encrypt the output directly. Keep temporary plaintext off persistent media where possible.",
        "- Memory locking is best effort. The CLI attempts to lock completed input buffers through use, including normalized phrases, passphrases and share strings. It wipes these buffers before releasing their page locks. The initial read, earlier allocations, terminal history and copies made by other software are outside this guarantee.",
    ] {
        assert!(cli.lines().any(|l| l == bullet), "Output rules lacks: {bullet}");
    }
    assert!(!cli.contains("--also-print-secret"));
    // The repair example's stderr advisory is `<P>`.
    let want = format!("#   {}", adv_p());
    assert!(cli.lines().any(|l| l == want), "repair example lacks `<P>`");

    // `--help` texts: no shell-file example; `ms encode --help` has the MS-03 paragraph and the
    // `--out` example line.
    for verb in [
        "encode", "decode", "verify", "inspect", "derive", "split", "combine", "repair", "hashlock",
    ] {
        let o = ms(&[verb, "--help"], "");
        assert_eq!(o.status.code(), Some(0), "{verb}");
        assert!(
            !out_s(&o).contains("< seed.txt"),
            "{verb} help keeps `< seed.txt`"
        );
        assert!(
            !out_s(&o).contains("tagged release above predates"),
            "{verb} help"
        );
    }
    let o = ms(&["encode", "--help"], "");
    let h = out_s(&o);
    assert!(
        h.lines().any(|l| {
            l
            == "  ms encode --in phrase.txt --out new-card.ms1  # the ms1 to a new owner-only file"
        }),
        "{h}"
    );
    let flat = h.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("Keep secrets off the command line. Phrases and hex are refused unless --allow-argv-secret is given (argv is visible to `ps` and lands in shell history). Use --in FILE, or `-` for stdin."),
        "{flat}"
    );
}

#[test]
fn combine_keeps_a_share_with_a_long_gap() {
    let shares = encode_shares(
        Tag::ENTR,
        Threshold::new(2).unwrap(),
        3,
        &Payload::Entr(vec![0; 16]),
    )
    .unwrap();
    for gap in [9, 13, 14] {
        let damaged = with_chars_at(&shares[0], 9..=8 + gap, '?');
        let input = format!("{damaged}\n{}", shares[1]);
        let o = ms(&["combine", "--in", "-"], &input);
        assert_eq!(o.status.code(), Some(2), "{}", err_s(&o));
        assert!(out_s(&o).is_empty());
        let e = err_s(&o);
        assert!(e.contains("share 1 of 2"), "{e}");
        let repair = format!(
            "{gap} unreadable characters in a row: this version of ms does not do this repair \
             (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 codex32 \
             can correct up to 13 unreadable characters in a row: keep it."
        );
        assert_eq!(e.contains(&repair), gap <= 13, "{e}");
        assert!(!e.contains(&damaged));
    }
}

#[test]
fn private_fifo_help_distinguishes_split() {
    for verb in ["encode", "combine", "decode", "repair", "hashlock"] {
        let h = help_of(&[verb, "--help"]);
        assert!(h.contains("mkfifo -m 600"), "{verb}");
    }
    let h = help_of(&["split", "--help"]);
    assert!(h.contains("FIFO"));
    assert!(!h.contains("mkfifo"));
}
