//! `ms repair` — BCH error-correction for ms1 strings.
//!
//! Realizes plan §2.B.3 (v0.22.x follow-ups Tranche B.5). Wraps
//! `ms_codec::decode_with_correction` (which performs full BCH(93,80,8)
//! correction up to t=4 and returns
//! `(Tag, Payload, Vec<CorrectionDetail>)`) and renders a per-input repair
//! report.
//!
//! One share of a K-of-N set (threshold 2-9, index not `s`) is corrected
//! through the checksum alone, without decoding a payload; a corrected share is
//! a candidate (exit 20) like any other correction, and a share needing none is
//! echoed (exit 0) (bug hunt 2026-11-25 ms#1; exit-code spec final review I-2).
//!
//! Single-chunk context: ms1 is single-chunk per codex32 spec, so the
//! `--ms1` flag is non-repeating (cf. mk-cli's variadic `mk1_strings`).
//! Single-HRP context (always `ms`): no `--hrp` flag and no Levenshtein
//! "did you mean" suggestion — `decode_with_correction` validates HRP
//! internally against `"ms"`. HRP mismatches surface as exit 2 (via
//! `From<ms_codec::Error>` mapping `WrongHrp` → `CliError::FormatViolation`).
//!
//! Exit codes (the constellation exit-code spec's bits; D26's meanings, Cycle F
//! `ms1-repair-demote-to-candidate`):
//!   - 0 — input was already valid (no corrections applied)
//!   - 20 — 16 REPAIRED + 4 UNVERIFIED, a VERIFY-ME candidate: a substitution
//!     correction was applied. An
//!     ms1 is a single-string bearer secret with no cross-chunk hash and no
//!     internal redundancy, so a bounded-distance BCH substitution-correction
//!     spends the checksum's error-detection budget and can alias to a
//!     DIFFERENT valid seed undetectably (BIP-93: implementations SHOULD NOT
//!     automatically proceed with a corrected codex32 string without user
//!     confirmation). `ms repair` therefore NEVER silently "recovers" an
//!     ms1 — any correction is surfaced as an unverified candidate (exit 20),
//!     mirroring the toolkit's `mnemonic repair --ms1` demotion (same
//!     `ms_codec` engine). A single ms1 has no oracle, so 16 never comes
//!     without 4 here.
//!   - 22 — 20 + 2 INVALID: a correction was applied but the corrected
//!     string is not an ms1 card this version decodes (exit-code spec
//!     decision 6). The corrected string is still printed, with the warning,
//!     for a person repairing by hand.
//!   - 2 — unrepairable input (`TooManyErrors`), or a string with a clean
//!     checksum that is not a card: nothing is printed (`?`).
//!
//! D9 secret-on-stdout: ms1 IS the seed-secret (BIP-39 entropy), so this
//! subcommand ALWAYS emits a stderr advisory when invoked (regardless of
//! whether corrections fired or whether `--json` was set — even
//! pass-through of a valid ms1 to stdout is sensitive material on stdout).
//! Emitted via `emit_output_class_advisory(PrivateKeyMaterial)` — byte-identical
//! to mnemonic-toolkit's `secret_advisory::emit_output_class_advisory`.
//!
//! Text output mirrors `mnemonic repair`'s text-form report shape (see
//! `mnemonic-toolkit/src/cmd/repair.rs::emit_repair_text`). JSON output
//! byte-matches the toolkit's standalone `RepairJson` schema (D27 — fields
//! `schema_version`, `kind`, `verdict`, `corrected_chunks`, `repairs`) so
//! cross-CLI parsers reuse the same struct. `verdict` (Cycle F
//! `ms1-repair-demote-to-candidate`) is `"blessed"` for a clean (0-correction)
//! decode, `"candidate"` for a touched substitution correction. A corrected
//! string that does not decode (exit 22) adds `not_a_card: {kind, message}`
//! after `verdict`; the field is absent otherwise. A distributed share
//! (threshold 2-9, index not `s`) repairs like a card (0 or 20) and adds
//! `share: {threshold, index}`.

use clap::Args;
use ms_codec::CorrectionDetail;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::error::{CliError, Result};
use crate::exit_code::Bits;
use crate::parse::{read_input, Source};

/// `ms repair` arguments.
#[derive(Args, Debug)]
#[command(group = clap::ArgGroup::new("repair_input").required(true).args(["ms1", "in_path"]))]
pub struct RepairArgs {
    #[arg(
        long,
        value_name = "FILE",
        help = "Write a new owner-only file (0600). On Windows the file gets the rights of its folder instead. An existing FILE or symlink is refused (exit 8) unless --replace is given. `-` means stdout and cannot be used with --json. FILE cannot be the --in file or a file read on stdin, or the file stdout is redirected to. On Unix, where stream output is allowed, name only a FIFO you own with no group or other access (mkfifo -m 600), or your own terminal."
    )]
    pub out: Option<std::path::PathBuf>,

    #[arg(
        long,
        help = "Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone from FILE, but stay under any other name (hard link) the file has."
    )]
    pub replace: bool,

    /// Proceed even though secret material is on the command line.
    ///
    /// Other programs can read a command line while `ms` runs (`ps`, /proc), and the shell
    /// keeps it in its history. For a single-user air-gapped box, or an amnesic Tails session.
    // Read off raw argv by the guard, before clap; never consulted after parsing.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// ms1 string to attempt to repair. Use `-` to read the string from
    /// stdin (a single line). One string per run.
    #[arg(long, value_name = "MS1")]
    pub ms1: Option<String>,

    /// Read the ms1 string from FILE instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// A named file leaves stdin free. The command line is public (/proc, `ps`, shell history).
    #[arg(long = "in", value_name = "FILE")]
    pub in_path: Option<std::path::PathBuf>,

    /// Emit a single JSON object on stdout instead of the text report, in the form of
    /// `mnemonic repair --json`. In it `position` counts from 0 (the first character after
    /// `ms1`); the text report counts from 1.
    #[arg(long)]
    pub json: bool,
}

/// Per-input repair report. Mirrors toolkit's `RepairDetail` shape so
/// JSON output is byte-identical to `mnemonic repair --json`.
///
/// cycle-15 Lane M (slug #6, RULE Z-DEBUG): `original_chunk`/`corrected_chunk`
/// are decodable secret ms1 strings, held as `Zeroizing<String>` (scrub-on-
/// drop). The `#[derive(Debug)]` is DROPPED (no `{:?}` consumer exists) because
/// a derived `Debug` over a `Zeroizing<String>` forwards to `String::fmt` and
/// would LEAK the secret chunk. `Clone` is kept.
#[derive(Clone)]
struct RepairDetail {
    chunk_index: usize,
    original_chunk: Zeroizing<String>,
    corrected_chunk: Zeroizing<String>,
    /// `(position, was, now)` — `position` is 0-indexed into the data-part
    /// (chars after the `ms` HRP + `1` separator).
    corrected_positions: Vec<(usize, char, char)>,
}

/// Run `ms repair`.
pub fn run(mut args: RepairArgs) -> Result<u8> {
    // §6j J6: `--out -` is stdout; refused with `--json`. First, before any other check.
    crate::out::out_dash_means_no_out(&mut args.out, args.json, false)?;
    crate::out::check_replace_flag(args.replace, args.out.as_deref(), false)?;
    // bh-ms-I1: the report goes to stdout; stdout must not be the `--out` file.
    if let Some(path) = args.out.as_deref() {
        crate::out::refuse_stdout_alias(path)?;
    }
    // §6j J8: `--out` is not the `--in` file.
    let reads_stdin = Source::new(args.ms1.as_deref(), args.in_path.as_deref())
        .on("--ms1")
        .reads_stdin();
    crate::out::refuse_same_file(args.out.as_deref(), args.in_path.as_deref(), reads_stdin)?;
    // BRIAN-1: an existing FILE is refused before anything is read, unless `--replace`.
    if let Some(path) = args.out.as_deref() {
        crate::out::refuse_existing_unless_replace(path, "repair", args.replace)?;
    }
    // `read_input` handles the `-` stdin sentinel (single line / trimmed).
    // cycle-15 Lane M (slug #6): the ms1 intake IS secret material — scrub on drop.
    let original: crate::parse::LockedInput = read_input(
        Source::new(args.ms1.as_deref(), args.in_path.as_deref())
            .on("--ms1")
            .verb("repair"),
    )?;

    // `decode_with_correction` performs BCH correction internally; HRP /
    // length / BCH-uncorrectable rejections surface as `ms_codec::Error`
    // and route to the appropriate exit code via `From<ms_codec::Error>`
    // in error.rs (`TooManyErrors` → `FormatViolation` → exit 2 per D26).
    //
    // Exit-code spec decision 6: a CORRECTED string that does not decode is
    // still printed (a person repairing by hand needs to see it), and the run
    // adds 2. A clean string that does not decode fails atomically (2).
    // A distributed share (threshold 2-9, index not `s`) is a valid string of
    // the format, not a non-card: clean it is echoed (0), corrected it is a
    // candidate like a card (20) and is filed (final review I-2).
    let mut share: Option<(char, char)> = None;
    // A hashlock plate (a preimage card) takes its own advice: it cannot be self-verified either,
    // but its digest can be checked against the wallet policy (spec 1.9).
    let mut plate = false;
    let (corrections, not_a_card): (Vec<CorrectionDetail>, Option<CliError>) =
        match ms_codec::decode_with_correction(&original) {
            Ok((_tag, payload, corrections)) => {
                plate = matches!(payload.kind(), ms_codec::PayloadKind::Preimage);
                (corrections, None)
            }
            Err(
                e @ (ms_codec::Error::TooManyErrors { .. } | ms_codec::Error::NoCardLength { .. }),
            ) => {
                return Err(crate::error::foreign_codex32(&original, &e)
                    .unwrap_or_else(|| uncorrected_error(&original, e)))
            }
            Err(e) => match (correct_only(&original), &e) {
                (Some(c), ms_codec::Error::IsShareNotSingleString { threshold, index })
                    if !index.eq_ignore_ascii_case(&'s') =>
                {
                    share = Some((*threshold, *index));
                    (c, None)
                }
                (Some(c), _) if !c.is_empty() => (c, Some(CliError::from(e))),
                _ => {
                    return Err(
                        crate::error::foreign_codex32(&original, &e).unwrap_or_else(|| e.into())
                    )
                }
            },
        };

    // The corrected ms1 is itself a valid decodable secret — hold it as Zeroizing.
    let (corrected_chunk, corrected_positions) =
        reconstruct_corrected(original.as_str(), &corrections);

    // ms1 is single-chunk → exactly one RepairDetail with `chunk_index = 0`.
    let report = RepairDetail {
        chunk_index: 0,
        original_chunk: Zeroizing::new(original.as_str().to_string()),
        corrected_chunk: corrected_chunk.clone(),
        corrected_positions,
    };

    // The serialized corrected chunk is stdout-bound (OOS-10 stdout-leak), but
    // hold the in-memory vec as Zeroizing too (defense-in-depth, slug #6/#8).
    let corrected_chunks: Zeroizing<Vec<String>> = Zeroizing::new(vec![(*corrected_chunk).clone()]);
    let reports = vec![report];

    // **RULED: `--out` receives the ARTIFACT LINE ALONE.** With `--out FILE` (DP2, DP3) the secret
    // is in the file and stdout carries nothing secret: no report and no corrected string in text
    // mode, and the public fields only under `--json`. The one stderr line says what was written.
    // It is the one verb that writes `--out` while exiting non-zero (20, VERIFY-ME) -- the file is
    // written all the same, because a correction the operator must confirm is still the artifact
    // they asked for. A corrected string that is not a card is shown, never filed: `--out` feeds an
    // engraver, so it is not written (exit-code spec decision 6).
    if let Some(path) = args.out.as_deref() {
        if not_a_card.is_none() {
            crate::out::write_artifact_for(
                path,
                &format!("{}\n", *corrected_chunk),
                "repair",
                args.replace,
            )?;
            eprintln!(
                "repair: wrote the private file. Corrected symbols: {}",
                reports[0].corrected_positions.len()
            );
        }
    }

    if args.json {
        emit_json(
            corrected_chunks.as_slice(),
            &reports,
            not_a_card.as_ref(),
            share,
            args.out.is_some(),
        )?;
    } else if args.out.is_none() {
        emit_text(corrected_chunks.as_slice(), &reports)?;
    }

    // D9: emit sensitive-secret stderr advisory (always — even pass-through
    // of a valid ms1 to stdout is sensitive material on stdout). Uses the
    // canonical OutputClass::PrivateKeyMaterial line (byte-identical to
    // mnemonic-toolkit's emit_output_class_advisory for PrivateKeyMaterial).
    if crate::out::stdout_carries_the_artifact(args.out.as_deref()) {
        emit_output_class_advisory(
            OutputClass::PrivateKeyMaterial,
            true,
            &mut std::io::stderr().lock(),
        );
    }

    // On a share these bits are random, and a string that is not a card has no meaning for them.
    if share.is_none() && not_a_card.is_none() {
        let bits = ms_codec::leftover_bits(&corrected_chunk)?;
        crate::advisory::warn_card_bits(&mut std::io::stderr().lock(), bits);
    }

    let any_correction = reports.iter().any(|r| !r.corrected_positions.is_empty());

    // Cycle F (`ms1-repair-demote-to-candidate`) Option B demotion: a touched
    // substitution correction is a VERIFY-ME candidate (16 + 4 = 20), never
    // a silent "recovered" — an ms1 is a single-string bearer secret
    // with no cross-chunk hash / internal redundancy, so the correction
    // cannot self-verify. The reason BODY mirrors the toolkit engine's ms1
    // `SetVerify::Unverified` reason text (prefixed `repair: ` here) (D27/D9 parity).
    // The UNVERIFIED line names what to do for this kind of result (spec 1.9, byte for byte).
    // R26, R27: a corrected card of an unread version or kind gets one line in place of the
    // UNVERIFIED and NOT-a-card lines.
    let unread = matches!(
        &not_a_card,
        Some(CliError::FormatViolation {
            underlying_kind: "UnknownVersion" | "UnknownKind",
            ..
        })
    );
    if let Some(e) = not_a_card.as_ref().filter(|_| unread) {
        eprintln!("repair: corrected, but {}", e.message());
    } else if any_correction {
        if not_a_card.is_some() {
            eprintln!("repair: correction UNVERIFIED \u{2014} do not use or engrave this result");
        } else if share.is_some() {
            // Recombining cannot verify the correction either: K shares always interpolate to
            // SOME secret, so the check is against a trusted policy.
            eprintln!(
                "repair: correction UNVERIFIED \u{2014} a corrected K-of-N share cannot be \
                 self-verified; recombine it with the other shares (ms combine) and confirm \
                 the recovered seed's address/xpub or the preimage's ms hashlock digest against \
                 a trusted policy before use; BIP-93 recommends confirming a corrected codex32 \
                 string"
            );
        } else if plate {
            eprintln!(
                "repair: correction UNVERIFIED \u{2014} use `ms hashlock --kind <KIND> --in FILE \
                 --no-engraving-card` with the hash type from your trusted wallet policy. \
                 Confirm the digest matches before use"
            );
        } else {
            eprintln!(
                "repair: correction UNVERIFIED \u{2014} a corrected seed card cannot be \
                 self-verified; confirm the derived address/xpub against a known-good \
                 copy before use; BIP-93 recommends confirming a corrected codex32 string"
            );
        }
    }
    if let Some((threshold, index)) = share {
        eprintln!(
            "repair: this is share '{index}' of a {threshold}-of-N set, not a single card; \
             recover the secret with `ms combine` and {threshold} shares"
        );
    }
    let mut bits = Bits::NONE;
    if any_correction {
        bits |= Bits::REPAIRED | Bits::UNVERIFIED;
    }
    if let Some(e) = not_a_card {
        if !unread {
            eprintln!(
                "repair: the corrected string is NOT an ms1 card this version decodes: {}",
                e.message()
            );
        }
        if e.may_be_newer() {
            eprintln!("{}", crate::error::NEWER_NOTE);
        }
        // Cause first, then its consequence for `--out`.
        if let Some(path) = args.out.as_deref() {
            let why = if unread {
                "this release does not read the corrected card"
            } else {
                "the corrected string is not a card"
            };
            eprintln!(
                "repair: {} was not written: {why}",
                crate::argv_guard::flag_path("--out", path)
            );
        }
        bits |= Bits::INVALID;
    }
    Ok(bits.to_exit_code())
}

/// The length of the run when the `?` of `s` are one unbroken run of 9 to 13: more than this
/// version fills (8), within what BIP-93 says the short codex32 code corrects when consecutive
/// (13; every ms1 card length is short).
pub(super) fn long_erasure_run(s: &str) -> Option<usize> {
    let first = s.find('?')?;
    let last = s.rfind('?')?;
    let run = &s.as_bytes()[first..=last];
    (run.iter().all(|&c| c == b'?') && (9..=13).contains(&run.len())).then_some(run.len())
}

pub(super) fn gap_message(n: usize) -> String {
    format!(
        "{n} unreadable characters in a row: this version of ms does not do this repair \
         (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 \
         codex32 can correct up to 13 unreadable characters in a row: keep it."
    )
}

/// The error for a string that was not corrected. A long run of `?` is not called
/// uncorrectable: the plate may still be recoverable. Kind and details are unchanged.
fn uncorrected_error(original: &str, e: ms_codec::Error) -> CliError {
    let mut out = CliError::from(e);
    if let Some(n) = long_erasure_run(original) {
        if let CliError::FormatViolation {
            underlying_kind: "TooManyErrors",
            message,
            ..
        } = &mut out
        {
            *message = gap_message(n);
        }
    }
    out
}

/// BCH correction alone, for a string `decode_with_correction` corrected and then refused at
/// decode: the codec's own `correct_codeword` (so the same case rule and corrector apply to a
/// share, to a single card and to a codex32 string of a length no card has, which is printed with
/// exit 22), without the decode. `None` when the string is refused or uncorrectable; an empty
/// vector when its checksum is already clean.
fn correct_only(s: &str) -> Option<Vec<CorrectionDetail>> {
    let (card, details) = ms_codec::correct_codeword(s).ok()?;
    drop(Zeroizing::new(card));
    Some(details)
}

/// Build the corrected ms1 string + `(position, was, now)` triples from
/// the `CorrectionDetail` vector emitted by `decode_with_correction`.
/// Re-encodes by substituting characters at the reported data-part
/// positions in the original string; ms-codec already verified
/// post-correction polymod, so the substituted string is a valid codeword.
fn reconstruct_corrected(
    original: &str,
    corrections: &[CorrectionDetail],
) -> (Zeroizing<String>, Vec<(usize, char, char)>) {
    // ms1 HRP + separator = "ms1" (3 chars). The data-part begins at byte
    // offset 3 in the lowercased input. `decode_with_correction` already
    // validated the HRP; this `rfind('1')` is a sanity check matching
    // mk-cli's `reconstruct_corrected` shape.
    let sep_pos = original
        .rfind('1')
        .expect("ms1 input passed BCH decode; must contain bech32 separator '1'");
    let (prefix, rest) = original.split_at(sep_pos);
    // Lowercase the data part for substitution (`decode_with_correction`
    // lowercases internally, so the `was`/`now` chars are lowercase).
    let mut data_chars: Vec<char> = rest[1..].chars().map(|c| c.to_ascii_lowercase()).collect();

    let mut corrected_positions: Vec<(usize, char, char)> = Vec::with_capacity(corrections.len());
    for c in corrections {
        // Defensive: ms-codec's `decode_with_correction` bounds-checks
        // before applying corrections (errors `TooManyErrors` otherwise),
        // so `c.position` is in-range. Mirror mk-cli's defensive pattern.
        if c.position < data_chars.len() {
            data_chars[c.position] = c.now;
        }
        corrected_positions.push((c.position, c.was, c.now));
    }

    let mut out: Zeroizing<String> =
        Zeroizing::new(String::with_capacity(prefix.len() + 1 + data_chars.len()));
    out.push_str(&prefix.to_ascii_lowercase());
    out.push('1');
    for c in &data_chars {
        out.push(*c);
    }

    (out, corrected_positions)
}

/// Text-form report: `# Repair report` header, per-chunk correction lines,
/// then corrected chunks one per line. Mirrors toolkit's
/// `cmd::repair::emit_repair_text` shape byte-exact (modulo the `ms1`-only
/// `kind_str`).
fn emit_text(corrected_chunks: &[String], reports: &[RepairDetail]) -> Result<()> {
    let any_correction = reports.iter().any(|r| !r.corrected_positions.is_empty());
    if any_correction {
        println!("# Repair report");
        for r in reports {
            if r.corrected_positions.is_empty() {
                continue;
            }
            let n = r.corrected_positions.len();
            let plural = if n == 1 { "correction" } else { "corrections" };
            let mut line = format!("#   ms1 chunk {}: {} {} at ", r.chunk_index, n, plural);
            for (i, (pos, was, now)) in r.corrected_positions.iter().enumerate() {
                if i > 0 {
                    line.push_str(", ");
                }
                // From 1, as a person counts; `--json` keeps the shared schema's count from 0.
                line.push_str(&format!("position {}: '{was}' -> '{now}'", pos + 1));
            }
            println!("{line}");
        }
        println!("#   Position 1 is the first character after \"ms1\".");
    }
    for chunk in corrected_chunks {
        println!("{chunk}");
    }
    Ok(())
}

// JSON envelope — schema MUST byte-match toolkit's standalone `RepairJson`
// at `mnemonic-toolkit/src/cmd/repair.rs` (D27 cross-CLI parser
// reuse). Field order is part of the schema (serde preserves struct field
// order in the default JSON serializer).
#[derive(Serialize)]
struct RepairJson<'a> {
    schema_version: &'static str,
    kind: &'static str,
    /// Cycle F (`ms1-repair-demote-to-candidate`) M1/M4 — `"blessed"` for a
    /// clean (0-correction) decode, `"candidate"` for a touched substitution
    /// correction. Fixed position right after `kind` — byte-matches the
    /// toolkit's `RepairJson.verdict` field order (D27/D9).
    verdict: &'static str,
    /// Present only when the corrected string does not decode (exit 22,
    /// decision 6): why it is not a card. Absent otherwise, so the 0 and 20
    /// envelopes are unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    not_a_card: Option<NotACardJson>,
    /// Present only for a distributed share (threshold 2-9): its threshold
    /// and index. Absent for a single card.
    #[serde(skip_serializing_if = "Option::is_none")]
    share: Option<ShareJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    corrected_chunks: Option<&'a [String]>,
    repairs: Vec<RepairJsonDetail<'a>>,
}

#[derive(Serialize)]
struct ShareJson {
    threshold: u32,
    index: String,
}

#[derive(Serialize)]
struct NotACardJson {
    kind: &'static str,
    message: String,
}

#[derive(Serialize)]
struct RepairJsonDetail<'a> {
    chunk_index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    original_chunk: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    corrected_chunk: Option<&'a str>,
    corrected_positions: Vec<RepairJsonPosition>,
}

#[derive(Serialize)]
struct RepairJsonPosition {
    position: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    now: Option<String>,
}

fn emit_json(
    corrected_chunks: &[String],
    reports: &[RepairDetail],
    not_a_card: Option<&CliError>,
    share: Option<(char, char)>,
    public_only: bool,
) -> Result<()> {
    // Spec 1.1 DP2: under `--out FILE` only positions are printed; the chunks, `was` and `now` are
    // secret-bearing and are in the file.
    let any_correction = reports.iter().any(|r| !r.corrected_positions.is_empty());
    let envelope = RepairJson {
        schema_version: "1",
        kind: "ms1",
        verdict: if any_correction {
            "candidate"
        } else {
            "blessed"
        },
        not_a_card: not_a_card.map(|e| NotACardJson {
            kind: e.kind(),
            message: e.message(),
        }),
        share: share.map(|(t, i)| ShareJson {
            threshold: t.to_digit(10).unwrap_or(0),
            index: i.to_ascii_lowercase().to_string(),
        }),
        corrected_chunks: (!public_only).then_some(corrected_chunks),
        repairs: reports
            .iter()
            // Mirror toolkit: only include entries for chunks that
            // actually had corrections applied.
            .filter(|r| !r.corrected_positions.is_empty())
            .map(|r| RepairJsonDetail {
                chunk_index: r.chunk_index,
                original_chunk: (!public_only).then(|| r.original_chunk.as_str()),
                corrected_chunk: (!public_only).then(|| r.corrected_chunk.as_str()),
                corrected_positions: r
                    .corrected_positions
                    .iter()
                    .map(|(p, w, n)| RepairJsonPosition {
                        position: *p,
                        was: (!public_only).then(|| w.to_string()),
                        now: (!public_only).then(|| n.to_string()),
                    })
                    .collect(),
            })
            .collect(),
    };
    // cycle-15 Lane M (slug #8, defense-in-depth): the serialized envelope
    // carries the corrected secret ms1 — scrub the buffer on drop.
    let body: Zeroizing<String> = Zeroizing::new(
        serde_json::to_string(&envelope)
            .map_err(|e| CliError::Internal(format!("repair JSON serialize: {e}")))?,
    );
    println!("{}", *body);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::correct_only;
    use ms_codec::{Payload, Tag};

    /// Flip symbol `i` of `s` (after `ms1`) to a different alphabet symbol.
    fn damage(s: &str, positions: &[usize]) -> String {
        let mut b: Vec<u8> = s.bytes().collect();
        for &i in positions {
            let at = 3 + i;
            b[at] = if b[at] == b'q' { b'p' } else { b'q' };
        }
        String::from_utf8(b).unwrap()
    }

    /// N2 drift guard: `correct_only` re-implements the codec's BCH steps, so
    /// on strings the codec corrects AND decodes it must report the same
    /// corrections, on clean strings none, and on uncorrectable ones fail too.
    #[test]
    fn correct_only_matches_decode_with_correction() {
        let mut checked = 0;
        for len in [16usize, 20, 24, 28, 32] {
            let entropy: Vec<u8> = (0..len as u8).map(|i| i.wrapping_mul(37)).collect();
            let card = ms_codec::encode(Tag::ENTR, &Payload::Entr(entropy)).unwrap();
            let n = card.len() - 3;
            for positions in [
                vec![],
                vec![0],
                vec![n - 1],
                vec![5, 9],
                vec![1, n / 2, n - 2],
                vec![2, 7, 11, n - 4],
            ] {
                let s = damage(&card, &positions);
                let (_t, _p, want) = ms_codec::decode_with_correction(&s)
                    .unwrap_or_else(|e| panic!("{positions:?}: {e:?}"));
                assert_eq!(want.len(), positions.len());
                assert_eq!(correct_only(&s), Some(want), "{len} B {positions:?}");
                // Upper case is the same string to both.
                let up = s.to_ascii_uppercase();
                let (_t, _p, want) = ms_codec::decode_with_correction(&up).unwrap();
                assert_eq!(correct_only(&up), Some(want));
                checked += 1;
            }
            // Beyond the correction bound both give up.
            let s = damage(&card, &[0, 3, 6, 9, 12, 15]);
            assert!(ms_codec::decode_with_correction(&s).is_err());
            assert_eq!(correct_only(&s), None, "{len} B, six errors");
        }
        assert_eq!(checked, 30);
    }
}
