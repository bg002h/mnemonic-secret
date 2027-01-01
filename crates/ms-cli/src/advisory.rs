//! Inline-secret argv-leak advisory (ported from mnemonic-toolkit's
//! `secret_advisory`). `/proc/$PID/cmdline` is readable by every user of the
//! machine (`process_hardening` does not change that), so an inline secret is
//! exposed while ms runs; this warns and points at the stdin/`-` alternative.
//!
//! Also provides the output-class advisory helper, a byte-for-byte duplicate of
//! mnemonic-toolkit's `secret_advisory::emit_output_class_advisory`. Cross-repo
//! byte parity is enforced by `tests/cli_output_class.rs::byte_parity_advisory_lines`.

use std::io::Write;

use crate::language::CliLanguage;

/// Stderr advisory when a non-English mnem secret is emitted as a
/// language-dropping form (raw entropy). English → no advisory (English
/// self-recovers as the universal default). Ported from mnemonic-toolkit
/// `non_english_seed_advisory` (toolkit `language.rs`); uses
/// `CliLanguage::as_str()` (kebab) — byte-equivalent to toolkit `human_name()`
/// except Chinese word-order (cosmetic, ungated). `form` names the
/// language-dropping output (e.g. "raw entropy"). Writes directly to stderr,
/// matching the existing `*_warning` idiom (toolkit returns `Option<String>`;
/// behavior is identical — English → no output).
pub fn non_english_seed_advisory<W: Write>(stderr: &mut W, lang: CliLanguage, form: &str) {
    if lang == CliLanguage::English {
        return;
    }
    let name = lang.as_str();
    let _ = writeln!(
        stderr,
        "warning: encoding a {name} BIP-39 seed as {form} — it carries only the \
         entropy, not the wordlist language. Record \"{name}\" alongside the backup: \
         recovering the entropy with English-defaulted software derives a DIFFERENT \
         seed and a DIFFERENT wallet."
    );
}

/// The bits after the last whole byte of a card are not 0 (design/SPEC_ms1_format.md, section 2):
/// it is read, and this says so.
const CARD_BITS_WARNING: &str = "WARNING: the left-over bits at the end of this card are not 0. ms writes 0 there, so another program made this card, or a correction went wrong. Before you use it, compare the wallet (for a preimage, the digest) with a record you trust.";
/// The same for the secret that shares give; exactly K shares of two sets can cause it too.
const SHARES_BITS_WARNING: &str = "WARNING: the left-over bits at the end of the recovered secret are not 0. ms writes 0 there, so another program made these shares, a correction went wrong, or shares of two sets were mixed and this secret belongs to neither. Before you use it, compare the wallet (for a preimage, the digest) with a record you trust.";

/// Say that the left-over bits of a single card are not 0.
pub fn warn_card_bits(stderr: &mut impl Write, bits: u8) {
    if bits != 0 {
        let _ = writeln!(stderr, "{CARD_BITS_WARNING}");
    }
}

/// Say that the left-over bits of a recovered secret are not 0.
pub fn warn_shares_bits(stderr: &mut impl Write, bits: u8) {
    if bits != 0 {
        let _ = writeln!(stderr, "{SHARES_BITS_WARNING}");
    }
}

/// Emit a stderr advisory when a secret arrives inline on argv.
pub fn secret_in_argv_warning<W: Write>(stderr: &mut W, flag: &str, alternative: &str) {
    let _ = writeln!(
        stderr,
        "warning: secret material on argv ({flag}) — pipe via {alternative} to avoid /proc/$PID/cmdline exposure"
    );
}

/// Security class of what a command wrote to stdout.
///
/// Byte-identical to mnemonic-toolkit's `secret_advisory::OutputClass`.
/// `Template` is present for byte-parity completeness (ms-cli has no
/// template-producing command, but the enum must mirror the toolkit's variant
/// set so the advisory text is also present — enforced by the byte-parity test).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputClass {
    PrivateKeyMaterial,
    WatchOnly,
    Template,
}

/// The advisory line for `class` (spec 1.1, DP1). `PrivateKeyMaterial` is one of four texts, picked by
/// where fd 1 goes (`on_terminal`) and by whether the verb takes `--out FILE` (`offers_out_file`:
/// every verb that prints a secret except `inspect`). The other classes ignore both.
fn advisory_line(class: OutputClass, offers_out_file: bool, on_terminal: bool) -> &'static str {
    match (class, on_terminal, offers_out_file) {
        (OutputClass::PrivateKeyMaterial, true, true) =>
            "warning: stdout carries private key material (can spend) \u{2014} it is on this screen and in the terminal's scrollback: clear both when done (to save it instead, use --out with a new file name)",
        (OutputClass::PrivateKeyMaterial, true, false) =>
            "warning: stdout carries private key material (can spend) \u{2014} it is on this screen and in the terminal's scrollback: clear both when done",
        (OutputClass::PrivateKeyMaterial, false, true) =>
            "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only",
        (OutputClass::PrivateKeyMaterial, false, false) =>
            "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...')",
        (OutputClass::WatchOnly, _, _) => "note: stdout is watch-only \u{2014} public keys only, cannot spend",
        (OutputClass::Template, _, _) => "note: stdout is a keyless descriptor template (no keys)",
    }
}

/// Emit the one-line stderr class advisory (`offers_out_file`: the verb takes `--out FILE`; see
/// [`advisory_line`]). The same four lines are in mnemonic-toolkit's `secret_advisory.rs`
/// (cross-repo parity, see the byte-parity test). Inert outputs do NOT call this.
pub fn emit_output_class_advisory<W: std::io::Write>(
    class: OutputClass,
    offers_out_file: bool,
    stderr: &mut W,
) {
    let on_terminal =
        matches!(class, OutputClass::PrivateKeyMaterial) && crate::sink::stdout_is_terminal();
    // First, so that the class line stays the last line on stderr.
    if matches!(class, OutputClass::PrivateKeyMaterial) {
        if let Some(mode) = crate::sink::stdout_file_mode().filter(|m| m & 0o077 != 0) {
            let _ = writeln!(stderr, "{}", stdout_mode_warning(mode, offers_out_file));
        }
    }
    let _ = writeln!(
        stderr,
        "{}",
        advisory_line(class, offers_out_file, on_terminal)
    );
}

/// A secret went into a regular file that is not its owner's alone: a warning, never a refusal
/// (ruled 2026-12-25, F-281). `ms` does not change the mode of a file the shell opened.
fn stdout_mode_warning(mode: u32, offers_out_file: bool) -> String {
    format!(
        "WARNING: stdout is a file of mode {mode:04o} \u{2014} its permissions grant access to \
         group or others, and this output is the secret itself. Take the rights away \
         (chmod 600 FILE){}.",
        if offers_out_file { " or use --out" } else { "" }
    )
}

/// The same for stderr, where `ms hashlock` prints its card. Called when what went to stderr
/// carries the secret. `out_keeps_it_off`: with `--out FILE` stderr would carry no secret.
pub fn warn_stderr_file_mode<W: Write>(stderr: &mut W, out_keeps_it_off: bool) {
    if let Some(mode) = crate::sink::stderr_file_mode().filter(|m| m & 0o077 != 0) {
        let _ = writeln!(
            stderr,
            "WARNING: stderr is a file of mode {mode:04o} \u{2014} its permissions grant access to \
             group or others, and this output carries the secret. Take the rights away \
             (chmod 600 FILE){}.",
            if out_keeps_it_off { " or use --out" } else { "" }
        );
    }
}
