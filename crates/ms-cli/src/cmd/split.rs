//! `ms split` — split a secret (entr / mnem) into N codex32 K-of-N shares.
//!
//! Realizes SPEC_ms_v0_2_kofn §3 (`ms split`). The secret source uses the same
//! `--phrase`/`--hex`/`--language` forms as `ms encode` (via the shared
//! `encode::resolve_secret_payload` helper), so a non-English phrase splits as a
//! `mnem` share-set (the wordlist language survives the split). Emits N share
//! strings; any K recombine via `ms combine`. The whole N-share SET is
//! secret-equivalent → `PrivateKeyMaterial` advisory.

use std::io::Write;

use clap::Args;
use ms_codec::{PayloadKind, Tag, Threshold};
use serde_json::to_string;
use zeroize::Zeroizing;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::cmd::encode::{note_verb, resolve_secret_payload};
use crate::error::{CliError, Result};
use crate::format::{render_grouped, SplitJson};
use crate::language::CliLanguage;

/// `ms split` arguments.
///
/// `--phrase` and `--hex` form a required mutually-exclusive group (mirrors
/// `ms encode`). `-k`/`-n` carry the K-of-N threshold + share count.
#[derive(Args, Debug)]
#[command(group = clap::ArgGroup::new("split_input").required(true).args(["phrase", "hex", "in_path"]))]
pub struct SplitArgs {
    /// Write the canonical artifact to FILE, **owner-only (0600)**.
    ///
    /// `-` writes to stdout, as if --out were not given (with --json it is
    /// refused, exit 64). An --out that is the same file as the --in file is
    /// refused (exit 8).
    ///
    /// FILE must not exist: each run draws a new share set, so a set it
    /// overwrote could not be re-made. Any existing FILE (a directory, a
    /// symlink, /dev/null) is refused with exit 8 before the secret is read,
    /// and the file is created with O_CREAT|O_EXCL, so one that appears after
    /// that check is refused too.
    ///
    /// **Not to be confused with `ms gen-man --out <DIR>`**, which is shipped,
    /// exampled, driven by this repo's `man-release.yml` and by
    /// `scripts/install.sh` in mnemonic-toolkit, and means a DIRECTORY. P2 does
    /// not rename it; F-282 records that one binary now carries two meanings.
    #[arg(long, value_name = "FILE")]
    pub out: Option<std::path::PathBuf>,

    /// Proceed even though secret material is on argv.
    ///
    /// **Read off RAW argv before the parser, and it is a CHANNEL rather than a
    /// flag** (§6d): the admitted value is replaced by `-` and routed to the
    /// verb through a side channel, so it is never handed back to clap. It is
    /// declared here so `--help` documents it, and destructured nowhere --
    /// consulting it after parsing would be a decision reached too late.
    ///
    /// For a single-user air-gapped box, or an amnesic Tails session.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// BIP-39 mnemonic to split. Use `-` to read from stdin.
    #[arg(long)]
    pub phrase: Option<String>,

    /// Hex-encoded entropy bytes to split (16/20/24/28/32 B = 32/40/48/56/64 hex chars).
    #[arg(long)]
    pub hex: Option<String>,

    /// Read the BIP-39 PHRASE from FILE (never hex — use `--hex - < FILE`). `-` reads stdin; a file named `-` is `./-`.
    ///
    /// Same ruling as `ms encode --in`: one kind, no sniffing. See that flag.
    #[arg(long = "in", value_name = "FILE")]
    pub in_path: Option<std::path::PathBuf>,

    /// BIP-39 wordlist for the input phrase. A --hex card carries no language,
    /// so a non-English value with --hex is refused (use the phrase instead).
    #[arg(long, default_value = "english")]
    pub language: CliLanguage,

    /// Threshold K — the minimum number of shares needed to recombine (2..=9).
    #[arg(short = 'k', long = "threshold")]
    pub k: u8,

    /// Total number of shares N to produce (K ≤ N ≤ 31).
    #[arg(short = 'n', long = "shares")]
    pub n: usize,

    /// Insert a separator every N characters in each emitted share string
    /// (0 = unbroken). SPEC §3. Display only; --json stays unbroken.
    #[arg(long, default_value_t = 5)]
    pub group_size: u16,

    /// Separator between groups: `space` (or the literal " "). SPEC §5.
    /// `hyphen` and `comma` are no longer emitted (§6c); a card already
    /// grouped with them still decodes.
    #[arg(long, default_value = "space", value_parser = crate::format::SeparatorParser)]
    pub separator: char,

    /// Emit a single JSON object on stdout instead of multi-line text.
    #[arg(long)]
    pub json: bool,
}

/// Run `ms split`. Writes the N shares to stdout per SPEC_ms_v0_2_kofn §3.
pub fn run(mut args: SplitArgs) -> Result<u8> {
    // Consume + Zeroizing-wrap the clap-owned secret fields at run() entry
    // (mirrors encode::run; clap-derive can't emit Zeroizing<String>).
    let phrase_arg: Option<Zeroizing<String>> =
        std::mem::take(&mut args.phrase).map(Zeroizing::new);
    let hex_arg: Option<Zeroizing<String>> = std::mem::take(&mut args.hex).map(Zeroizing::new);

    // §6j J6: `--out -` is stdout; refused with `--json`. First, before any other check.
    crate::out::out_dash_means_no_out(&mut args.out, args.json, false)?;

    // bh-ms-I1: with `--json` the shares go to stdout too; stdout must not be --out.
    if args.json {
        if let Some(path) = args.out.as_deref() {
            crate::out::refuse_stdout_alias(path)?;
        }
    }

    // §6j J8: `--out` is not the `--in` file (before the "already exists" refusal, which would not
    // say why).
    let reads_stdin = crate::parse::seed_reads_stdin(
        phrase_arg.as_ref().map(|p| p.as_str()),
        hex_arg.as_ref().map(|h| h.as_str()),
        args.in_path.as_deref(),
    );
    crate::out::refuse_same_file(args.out.as_deref(), args.in_path.as_deref(), reads_stdin)?;

    // An existing --out is refused before the secret is read or a share drawn.
    if let Some(path) = args.out.as_deref() {
        crate::out::refuse_existing_out(path, SPLIT_OUT_WHAT)?;
    }

    // K and N are checked before the secret is read, so the `--in` note (which
    // prints them) is only ever printed with a valid pair.
    let threshold = Threshold::new(args.k)?;
    if !((args.k as usize) <= args.n && args.n <= 31) {
        return Err(ms_codec::Error::InvalidShareCount {
            k: args.k,
            n: args.n,
        }
        .into());
    }

    // Shared entropy-resolution + AUTO-route (English/hex → entr; non-English
    // phrase → mnem). The 2nd tuple element (language_for_card) is ignored —
    // split derives the JSON `language` field from the Payload itself.
    let (payload, _language_for_card) = resolve_secret_payload(
        phrase_arg.as_ref().map(|p| p.as_str()),
        hex_arg.as_ref().map(|h| h.as_str()),
        args.in_path.as_deref(),
        args.language,
        &note_verb(
            &format!("split -k {} -n {}", args.k, args.n),
            args.out.as_deref(),
        ),
        args.json,
        args.group_size,
    )?;

    // K-of-N split. `Threshold::new` rejects k ∉ 2..=9 (→ InvalidThreshold →
    // Usage exit 64); `encode_shares` rejects n ∉ k..=31 (→ InvalidShareCount).
    let shares = ms_codec::encode_shares(Tag::ENTR, threshold, args.n, &payload)?;

    // Each share carries the share-set's shared random id + threshold char;
    // re-read the id off the first share for the report.
    let id = share_id(&shares[0]);
    let (kind, language): (&'static str, Option<&'static str>) = match payload.kind() {
        PayloadKind::Preimage => ("hash", None),
        PayloadKind::Entr => ("entr", None),
        PayloadKind::Mnem => (
            "mnem",
            Some(language_str_for_payload(&payload, args.language)),
        ),
        // PayloadKind is #[non_exhaustive]; guard against future kinds.
        _ => ("unknown", None),
    };

    // As on `encode`: `--out` receives the canonical shares, one per line,
    // ungrouped, so `ms combine --in` reads them back unchanged.
    if let Some(path) = args.out.as_deref() {
        let mut body = String::new();
        for share in &shares {
            body.push_str(share);
            body.push('\n');
        }
        let body = zeroize::Zeroizing::new(body);
        write_shares(path, &body)?;
    }

    if args.json {
        emit_json(
            &shares,
            args.k,
            args.n,
            &id,
            kind,
            language,
            args.out.is_some(),
        )?;
    } else if args.out.is_none() {
        emit_text(&shares, args.group_size as usize, args.separator);
    } else {
        // The shares went to the file; the human labels still go to stderr.
        emit_labels(&shares);
    }

    // The N-share SET is secret-equivalent (any K reconstruct the secret), so
    // the advisory fires whenever stdout carries it -- and only then (F-677,
    // the `ms encode` F-589 ruling applied here). `--out FILE` in text mode
    // leaves stdout EMPTY, so "stdout carries private key material" would be
    // false; `--out FILE --json` still prints every share in the JSON report,
    // so keying on `--out` alone would silence a TRUE warning.
    // After the share labels (spec 1.10): the shares carry no BIP-39 passphrase.
    eprintln!("{PASSPHRASE_NOTE}");
    if crate::out::stdout_carries_the_artifact(args.out.as_deref()) {
        if args.k > 0 {
            eprintln!("A rerun creates a different share set. If you rerun, keep only one complete set and never mix shares from different runs.");
        }
        emit_output_class_advisory(
            OutputClass::PrivateKeyMaterial,
            true,
            &mut std::io::stderr().lock(),
        );
    }
    Ok(0)
}

/// What `split --out` refuses to overwrite, in the exit-8 message.
const SPLIT_OUT_WHAT: &str = "a new share set";

/// Create-new, never truncate: the early check in `run` is not atomic.
fn write_shares(path: &std::path::Path, body: &str) -> Result<()> {
    // An `--out` that names stdout as a stream is written into (spec 1.1, T67); anything else is
    // a new file, refused if one appeared since the early check (the base text, no `--replace`).
    if crate::out::names_stdout_stream(path) {
        return crate::out::write_artifact(path, body);
    }
    crate::out::write_artifact_create_new(path, body, SPLIT_OUT_WHAT, false)
}

/// The 4-char codex32 id field of a share string (between the `1` separator +
/// threshold char and the share-index char).
fn share_id(share: &str) -> String {
    match share.rfind('1') {
        Some(sep) if share.len() >= sep + 6 => share[sep + 2..sep + 6].to_string(),
        // Defensive: any parseable codex32 short string has >= 48 chars, so the
        // id slice is always present. Fall back to empty rather than panic.
        _ => String::new(),
    }
}

/// The wordlist language name for a `mnem` payload. The on-wire language byte is
/// authoritative; fall back to the CLI `--language` if the byte is out of range
/// (cannot happen for a freshly-split payload — `validate()` already gated it).
fn language_str_for_payload(payload: &ms_codec::Payload, cli_lang: CliLanguage) -> &'static str {
    if let ms_codec::Payload::Mnem { language, .. } = payload {
        CliLanguage::from_code(*language)
            .unwrap_or(cli_lang)
            .as_str()
    } else {
        cli_lang.as_str()
    }
}

fn emit_json(
    shares: &[String],
    k: u8,
    n: usize,
    id: &str,
    kind: &str,
    language: Option<&str>,
    public_only: bool,
) -> Result<()> {
    // Spec 1.1 DP2: under `--out FILE` the shares are in the file; the object drops `shares`.
    let json = SplitJson {
        schema_version: "1",
        shares: (!public_only).then(|| shares.to_vec()),
        k,
        n,
        id: id.to_string(),
        kind: kind.to_string(),
        language,
    };
    // cycle-15 Lane M (slug #8, defense-in-depth): the serialized JSON carries
    // the secret share strings — scrub the buffer on drop.
    let s: Zeroizing<String> = Zeroizing::new(
        to_string(&json).map_err(|e| CliError::Internal(format!("json serialization: {e}")))?,
    );
    println!("{}", *s);
    Ok(())
}

/// Text form (print-once, SPEC §6 + §15 C1/C2): stdout carries the N share
/// strings one per line in the flag-controlled grouped form (machine-pipeable
/// into `ms combine -`); all human labels ("share i of n") move to stderr
/// (mirrors the engraving-card panel). Emit ALL stdout shares first, then the
/// stderr labels.
fn emit_text(shares: &[String], group_size: usize, separator: char) {
    let mut out = crate::sink::Out;
    for share in shares {
        let _ = writeln!(out, "{}", render_grouped(share, group_size, separator));
    }
    emit_labels(shares);
}

/// The stderr "share i of n" panel, emitted whether or not the shares
/// themselves went to stdout or to `--out`.
fn emit_labels(shares: &[String]) {
    let stderr = std::io::stderr();
    let mut err = stderr.lock();
    for (i, _share) in shares.iter().enumerate() {
        let _ = writeln!(err, "share {} of {}:", i + 1, shares.len());
    }
}

/// Printed by `split` after the share labels and by `combine` first (spec 1.10).
pub(super) const PASSPHRASE_NOTE: &str = "note: these shares do not contain a BIP-39 passphrase. If you used one, back it up separately and check the recovered wallet.";

#[cfg(test)]
mod tests {
    /// The write itself is create-new: a file that appears between the early
    /// check and the write is refused, not truncated.
    #[test]
    fn write_shares_refuses_a_file_that_appeared_after_the_check() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("shares.txt");
        std::fs::write(&p, "planted\n").unwrap();
        let e = super::write_shares(&p, "new\n").unwrap_err();
        assert_eq!(e.exit_code(), 8);
        assert_eq!(
            e.message(),
            "the --out file already exists; a new share set will not overwrite it (choose another file, or move the old one first)"
        );
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "planted\n");
    }
}
