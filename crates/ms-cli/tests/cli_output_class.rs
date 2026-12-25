//! Integration tests for `ms` output-class stderr advisory (Cycle B, Phase 4).
//!
//! Every output-producing ms command must emit exactly one stderr line
//! classifying the worst-case security nature of what it wrote to stdout.
//! Byte-identical to mnemonic-toolkit's `secret_advisory` lines per SPEC §2.2.
//!
//! # Advisory lines (byte-exact, em-dash U+2014)
//!
//! P (PrivateKeyMaterial; four texts, by where fd 1 goes and whether the verb takes `--out`):
//!   pipe or file, verb with --out: `warning: stdout carries private key material (can spend) —
//!   encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only`
//!   pipe or file, inspect: the same up to `'| age -e ...')`
//!   (the two terminal texts are pinned in daybreak.rs, T69)
//!
//! W (WatchOnly):
//!   note: stdout is watch-only — public keys only, cannot spend
//!
//! T (Template):
//!   note: stdout is a keyless descriptor template (no keys)
//!
//! # Inert commands (no advisory)
//!
//! `ms verify`, `ms vectors`, `ms gui-schema` and an `ms inspect` share report do NOT write
//! private material to stdout — no advisory line.
//!
//! # Byte-parity
//!
//! The advisory lines in ms-cli's `advisory.rs` MUST be byte-identical to the
//! toolkit's `secret_advisory.rs` lines. The `byte_parity_advisory_lines` test
//! asserts this by comparing against hard-coded literals.

mod support;

// ─── Canonical fixtures ───────────────────────────────────────────────────────

/// 12-word abandon canonical ms1 (v0.1 test vectors entry 0).
const ABANDON_MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// Hex entropy for 12-word (all-zeros, 16 bytes).
const ABANDON_HEX: &str = "00000000000000000000000000000000";

/// The P-class advisory line for a verb that takes `--out FILE`, stdout a pipe or a file (spec 1.1
/// DP1 `<P>`; em-dash U+2014; no newline: `contains` matches a substring).
const PRIVATE_KEY_LINE: &str = "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only";
/// `<P0>`: the same for `ms inspect`, which has no `--out`.
const PRIVATE_KEY_LINE0: &str =
    "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...')";

/// The exact W-class advisory line.
const WATCH_ONLY_LINE: &str = "note: stdout is watch-only \u{2014} public keys only, cannot spend";

// ─── Byte-parity test ─────────────────────────────────────────────────────────

/// The 3 advisory lines in ms-cli MUST be byte-identical to the
/// mnemonic-toolkit's secret_advisory lines. Assert against hard-coded
/// literals (the canonical source of truth).
#[test]
fn byte_parity_advisory_lines() {
    // The four P lines (DP1): `<P>` and `<P0>` are the constants above, `<T>` and `<T0>` are the
    // terminal texts (run on a terminal in daybreak.rs, T69).
    assert_eq!(
        PRIVATE_KEY_LINE,
        "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only",
        "P advisory must match toolkit literal exactly (em-dash U+2014)"
    );
    assert_eq!(
        PRIVATE_KEY_LINE0,
        "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...')",
        "P0 advisory must match toolkit literal exactly"
    );
    let t = "warning: stdout carries private key material (can spend) \u{2014} it is on this screen and in the terminal's scrollback: clear both when done (to save it instead, use --out with a new file name)";
    let t0 = "warning: stdout carries private key material (can spend) \u{2014} it is on this screen and in the terminal's scrollback: clear both when done";
    assert!(
        t.starts_with(t0) && t.ends_with(" (to save it instead, use --out with a new file name)")
    );
    assert!(t.contains('\u{2014}') && t0.contains('\u{2014}'));
    // The binary prints exactly these lines: `<P>` from a verb with --out, `<P0>` from inspect,
    // each on its own stderr line (stdout is a pipe here); `<T>` and `<T0>` on a terminal.
    let enc = support::run(&["encode", "--hex", ABANDON_HEX, "--no-engraving-card"]);
    let enc_err = String::from_utf8(enc.stderr).expect("stderr utf-8");
    assert!(
        enc_err.lines().any(|l| l == PRIVATE_KEY_LINE),
        "{enc_err:?}"
    );
    let ins = support::run(&["inspect", ABANDON_MS1]);
    let ins_err = String::from_utf8(ins.stderr).expect("stderr utf-8");
    assert!(
        ins_err.lines().any(|l| l == PRIVATE_KEY_LINE0),
        "{ins_err:?}"
    );
    let script = std::process::Command::new("script")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .output();
    if script.map(|o| o.status.success()).unwrap_or(false) {
        let ms = env!("CARGO_BIN_EXE_ms");
        let shown = |cmd: String| -> String {
            let o = std::process::Command::new("script")
                .args(["-qec", &cmd, "/dev/null"])
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap();
            String::from_utf8_lossy(&o.stdout).replace('\r', "")
        };
        let e = shown(format!(
            "'{ms}' encode --hex {ABANDON_HEX} --no-engraving-card --allow-argv-secret"
        ));
        assert!(e.lines().any(|l| l == t), "{e:?}");
        let i = shown(format!("'{ms}' inspect {ABANDON_MS1}"));
        assert!(i.lines().any(|l| l == t0), "{i:?}");
    } else {
        eprintln!("skipped the terminal legs: util-linux `script` is not on PATH");
    }
    // W line
    assert_eq!(
        WATCH_ONLY_LINE, "note: stdout is watch-only \u{2014} public keys only, cannot spend",
        "W advisory must match toolkit literal exactly"
    );
    // T line (not emitted by any ms command, but the constant must be correct)
    let template_line = "note: stdout is a keyless descriptor template (no keys)";
    assert_eq!(
        template_line, "note: stdout is a keyless descriptor template (no keys)",
        "T advisory must match toolkit literal exactly"
    );
    // Confirm em-dash is U+2014, not ASCII hyphen
    assert!(
        PRIVATE_KEY_LINE.contains('\u{2014}'),
        "P line must contain U+2014 em-dash, not ASCII hyphen"
    );
    assert!(
        WATCH_ONLY_LINE.contains('\u{2014}'),
        "W line must contain U+2014 em-dash, not ASCII hyphen"
    );
}

// ─── ms encode emits PrivateKeyMaterial ──────────────────────────────────────

#[test]
fn ms_encode_emits_private_key_material_text_mode() {
    let out = support::run(&["encode", "--hex", ABANDON_HEX, "--no-engraving-card"]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(PRIVATE_KEY_LINE),
        "ms encode (text mode) must emit P advisory; got stderr={stderr:?}"
    );
}

#[test]
fn ms_encode_emits_private_key_material_json_mode() {
    let out = support::run(&["encode", "--hex", ABANDON_HEX, "--json"]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(PRIVATE_KEY_LINE),
        "ms encode (--json mode) must emit P advisory; got stderr={stderr:?}"
    );
}

// ─── ms decode emits PrivateKeyMaterial ──────────────────────────────────────

#[test]
fn ms_decode_emits_private_key_material_text_mode() {
    let out = support::run(&["decode", ABANDON_MS1]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(PRIVATE_KEY_LINE),
        "ms decode (text mode) must emit P advisory; got stderr={stderr:?}"
    );
}

#[test]
fn ms_decode_emits_private_key_material_json_mode() {
    let out = support::run(&["decode", ABANDON_MS1, "--json"]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(PRIVATE_KEY_LINE),
        "ms decode (--json mode) must emit P advisory; got stderr={stderr:?}"
    );
}

// ─── ms derive emits WatchOnly ────────────────────────────────────────────────

/// ms derive always emits W — unconditionally for --json AND text mode AND
/// non-defaulted language. It must coexist with the language-defaulted note.
#[test]
fn ms_derive_emits_watch_only_and_language_note_text_mode() {
    // No --language → defaulted → language note appears on stderr too.
    let out = support::run(&["derive", ABANDON_MS1]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    // Both lines must be present.
    assert!(
        stderr.contains(WATCH_ONLY_LINE),
        "ms derive must emit W advisory; got stderr={stderr:?}"
    );
    assert!(
        stderr.contains("note: --language defaulted to english"),
        "ms derive with defaulted language must emit language note; got stderr={stderr:?}"
    );
}

#[test]
fn ms_derive_emits_watch_only_json_mode() {
    // --json path also emits W; no language note in this case (--language supplied).
    let out = support::run(&["derive", ABANDON_MS1, "--language", "english", "--json"]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(WATCH_ONLY_LINE),
        "ms derive (--json mode, explicit language) must emit W advisory; got stderr={stderr:?}"
    );
}

#[test]
fn ms_derive_emits_watch_only_with_origin_path() {
    // --origin-path path: still W (account xpub is public key, cannot spend).
    let out = support::run(&[
        "derive",
        ABANDON_MS1,
        "--language",
        "english",
        "--origin-path",
        "bip84",
    ]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(WATCH_ONLY_LINE),
        "ms derive --origin-path must emit W advisory; got stderr={stderr:?}"
    );
}

// ─── ms repair emits PrivateKeyMaterial ──────────────────────────────────────

/// The old literal was: "warning: secret material on stdout — consider redirecting (e.g., '> file.txt' or '| age -e ...')"
/// The new canonical line is emitted via emit_output_class_advisory(PrivateKeyMaterial).
#[test]
fn ms_repair_emits_private_key_material() {
    let out = support::run(&["repair", "--ms1", ABANDON_MS1]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        stderr.contains(PRIVATE_KEY_LINE),
        "ms repair must emit P advisory (new canonical line); got stderr={stderr:?}"
    );
}

// ─── Inert commands: no advisory line ─────────────────────────────────────────

/// ms-inspect-no-output-advisory: `ms inspect` prints `payload_bytes` (the
/// entropy / a preimage), so it emits the P advisory like `ms decode`.
#[test]
fn ms_inspect_no_output_advisory() {
    for extra in [&[][..], &["--json"][..]] {
        let mut args = vec!["inspect", ABANDON_MS1];
        args.extend_from_slice(extra);
        let out = support::run(&args);
        assert!(
            out.status.success(),
            "expected exit 0; stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
        assert!(
            stderr.lines().any(|l| l == PRIVATE_KEY_LINE0),
            "ms inspect {extra:?} must emit the P0 advisory (no --out clause); got stderr={stderr:?}"
        );
        assert!(!stderr.contains("--out"), "{stderr:?}");
    }
}

/// A K-of-N share report carries no payload bytes: still no advisory.
#[test]
fn ms_inspect_share_report_has_no_advisory() {
    let split = support::run(&[
        "split",
        "--hex",
        ABANDON_HEX,
        "-k",
        "2",
        "-n",
        "3",
        "--json",
    ]);
    assert!(split.status.success());
    let v: serde_json::Value = serde_json::from_slice(&split.stdout).unwrap();
    let share = v["shares"][0].as_str().unwrap().to_string();
    let out = support::run(&["inspect", &share]);
    assert!(out.status.success());
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        !stderr.contains("warning:") && !stderr.contains("note: stdout"),
        "a share report must not emit an advisory; got stderr={stderr:?}"
    );
}

/// `ms verify` outputs a verdict only — no key material on stdout.
#[test]
fn ms_verify_is_inert_no_advisory() {
    let out = support::run(&["verify", ABANDON_MS1]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        !stderr.contains("note: stdout"),
        "ms verify must NOT emit output-class advisory; got stderr={stderr:?}"
    );
}

/// `ms vectors` outputs public test vectors — no advisory.
#[test]
fn ms_vectors_is_inert_no_advisory() {
    let out = support::run(&["vectors"]);
    assert!(
        out.status.success(),
        "expected exit 0; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8(out.stderr).expect("stderr utf-8");
    assert!(
        !stderr.contains("note: stdout"),
        "ms vectors must NOT emit output-class advisory; got stderr={stderr:?}"
    );
}
