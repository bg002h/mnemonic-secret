//! `ms inspect` — structural validity report for an ms1 string.
//!
//! Realizes SPEC §2.3 (verdict-first + structured fields), §2.3.1 (inspect()
//! BIP-93 parse failure handled per §6 standard error path), §5.3 (--json
//! schema), audit C3/I5 (would_decode + failure_reasons).

use clap::Args;
use ms_codec::consts::{
    MNEM_LANGUAGE_NAMES, RESERVED_NOT_EMITTED_V01, TAG_ENTR, TAG_HASH, VALID_ENTR_LENGTHS,
    VALID_MNEM_STR_LENGTHS, VALID_PREIMAGE_STR_LENGTHS, VALID_STR_LENGTHS,
};
use ms_codec::{InspectKind, InspectReport};
use serde_json::to_string;
use zeroize::Zeroizing;

use crate::advisory::{emit_output_class_advisory, warn_card_bits, OutputClass};
use crate::error::{CliError, Result};
use crate::exit_code;
use crate::format::{InspectJson, InspectReportJson};
use crate::parse::{read_input, Source};

/// `ms inspect` arguments.
#[derive(Args, Debug)]
pub struct InspectArgs {
    /// Proceed even though secret material is on the command line.
    ///
    /// Other programs can read a command line while `ms` runs (`ps`, /proc), and the shell
    /// keeps it in its history. For a single-user air-gapped box, or an amnesic Tails session.
    // Read off raw argv by the guard, before clap; never consulted after parsing.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// ms1 string to inspect. Use `-` or omit to read from stdin.
    pub ms1: Option<String>,

    /// Read the ms1 string from FILE instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// A named file leaves stdin free for a second private value. The command line is public
    /// (/proc, `ps`, shell history).
    #[arg(long = "in", value_name = "FILE", conflicts_with = "ms1")]
    pub in_path: Option<std::path::PathBuf>,

    /// Emit JSON instead of text verdict + fields.
    #[arg(long)]
    pub json: bool,
}

/// Run `ms inspect`. Lenient: prints the whole report even when the string
/// would fail decoder rules, and then exits 2, INVALID (exit-code spec R5,
/// decision 8). If BIP-93 parse itself fails, treats the error per §6.
pub fn run(args: InspectArgs) -> Result<u8> {
    // cycle-15 Lane M (slug #5): the ms1 intake IS secret material (BIP-39
    // entropy) — scrub it on drop. `inspect()` borrows `&str` (Deref).
    let ms1: crate::parse::LockedInput = read_input(
        Source::new(args.ms1.as_deref(), args.in_path.as_deref())
            .on(crate::argv_guard::CH_POSITIONAL)
            .verb("inspect"),
    )?;
    let report = ms_codec::inspect(&ms1)?; // §2.3.1: failures return CliError::Codex32 here.

    // A threshold ∈ 2..=9 string is one share of a K-of-N share-set (checked
    // for index `s` and for a string length no ms1 secret has) — a
    // first-class read, NOT a malformed v0.1 single-string. Report it as such
    // (kind: share, threshold/id/index) and SKIP the v0.1 rule-walk: a
    // distributed share's data()[0] is an interpolated value, not a payload
    // prefix, so prefix_byte / payload_bytes / the entr/mnem kind are garbage.
    if is_share(&report) {
        if args.json {
            emit_share_json(&report, ms1.len())?;
        } else {
            emit_share_text(&report, ms1.len());
        }
        return Ok(if share_reasons(&report, ms1.len()).is_empty() {
            exit_code::OK
        } else {
            exit_code::INVALID
        });
    }

    let (would_decode, reasons) = analyze(&report, ms1.len());
    // Only a card that this `ms` reads is judged by its left-over bits.
    if would_decode {
        warn_card_bits(&mut std::io::stderr().lock(), report.leftover_bits);
    } else if let Err(e) = ms_codec::decode(&ms1) {
        if let Some(foreign) = crate::error::foreign_codex32(&ms1, &e) {
            eprintln!("note: {}", foreign.message());
        } else if CliError::from(e).may_be_newer() {
            eprintln!("{}", crate::error::NEWER_NOTE);
        }
    }

    if args.json {
        emit_json(&report, would_decode, &reasons)?;
    } else {
        emit_text(&report, would_decode, &reasons);
    }
    // The report prints `payload_bytes` (BIP-39 entropy / a hashlock preimage),
    // unless the payload is one this `ms` does not read.
    if payload_is_read(&report) {
        emit_output_class_advisory(
            OutputClass::PrivateKeyMaterial,
            false,
            &mut std::io::stderr().lock(),
        );
    }
    Ok(if would_decode {
        exit_code::OK
    } else {
        exit_code::INVALID
    })
}

/// Does this `ms` read the payload: an id it knows, and a version and kind it
/// knows? A payload that is not read is never printed, only its length.
fn payload_is_read(report: &InspectReport) -> bool {
    let tag = *report.tag.as_bytes();
    report.hrp == "ms"
        && (tag == TAG_ENTR || tag == TAG_HASH)
        && report.kind != InspectKind::Unknown
}

/// True iff the inspected string is one share of a K-of-N set: the codex32
/// threshold field is a share threshold (`2..=9`). Threshold `0` is the v0.1
/// single-string; `1` is invalid-per-codex32 (never constructible).
fn is_share(report: &InspectReport) -> bool {
    (2..=9).contains(&report.threshold)
}

/// True iff a share-threshold string sits at index `s`: the secret itself,
/// which `ms combine` refuses (`SecretShareSuppliedToCombine`). The report's
/// fields are canonical lowercase, so an all-uppercase `S` is caught too.
fn is_secret_share(report: &InspectReport) -> bool {
    report.share_index == 's'
}

/// Failure reasons for a lone K-of-N share, in the order `ms combine` checks
/// them: the prefix (as [`analyze`] rule 2), the index-`s` refusal, then the
/// string length (a share's data length equals the secret's, so a length
/// outside the union of every ms1 secret length cannot be recombined into a
/// valid payload).
fn share_reasons(report: &InspectReport, str_len: usize) -> Vec<&'static str> {
    let mut reasons: Vec<&'static str> = Vec::new();
    if report.hrp != "ms" {
        reasons.push("wrong-hrp");
    }
    if is_secret_share(report) {
        reasons.push("share-index-secret");
    }
    if !VALID_STR_LENGTHS.contains(&str_len)
        && !VALID_MNEM_STR_LENGTHS.contains(&str_len)
        && !VALID_PREIMAGE_STR_LENGTHS.contains(&str_len)
    {
        reasons.push("unexpected-string-length");
    }
    reasons
}

/// Text report for a lone K-of-N share. Reports kind/threshold/id/index +
/// "would combine (needs k)", or `FAIL: would NOT combine` when the share's
/// prefix is not `ms`, it is at index `s`, or its string length is not that of
/// any ms1 secret. Suppresses
/// prefix_byte / payload_bytes / the entr/mnem kind — a distributed share's
/// data()[0] is interpolated, not a payload-kind prefix.
fn emit_share_text(report: &InspectReport, str_len: usize) {
    let reasons = share_reasons(report, str_len);
    if !reasons.is_empty() {
        println!("FAIL: would NOT combine");
        for r in &reasons {
            println!("    reason: {} ({})", r, reason_text(r));
        }
    } else {
        println!(
            "OK: K-of-N share (would combine: needs {} shares)",
            report.threshold
        );
    }
    println!();
    println!("hrp: {}", report.hrp);
    println!("threshold: {}", report.threshold);
    println!(
        "id: {}",
        std::str::from_utf8(report.tag.as_bytes()).unwrap_or("<non-utf8>")
    );
    println!("index: {}", report.share_index);
    println!("checksum_valid: {}", report.checksum_valid);
    println!("kind: share");
}

/// JSON report for a lone K-of-N share. `would_decode` carries the "would
/// combine" semantics: true for a distributed share, false for a share of
/// another prefix (reason `wrong-hrp`), the secret at index `s` (reason
/// `share-index-secret`) or a share whose string length is not that of any ms1
/// secret (reason `unexpected-string-length`). The garbage
/// prefix_byte / payload_bytes_hex / entr-mnem kind are omitted.
fn emit_share_json(report: &InspectReport, str_len: usize) -> Result<()> {
    let reasons = share_reasons(report, str_len);
    let ok = reasons.is_empty();
    let json = serde_json::json!({
        "schema_version": "1",
        "report": {
            "hrp": report.hrp,
            "threshold": report.threshold,
            "tag": std::str::from_utf8(report.tag.as_bytes()).unwrap_or("<non-utf8>"),
            "share_index": report.share_index.to_string(),
            "checksum_valid": report.checksum_valid,
            "kind": "share",
        },
        "would_decode": ok,
        "would_combine": ok,
        "failure_reasons": reasons,
    });
    println!(
        "{}",
        serde_json::to_string(&json).expect("inspect share json serializes")
    );
    Ok(())
}

/// Re-walk SPEC §4 rules against the InspectReport's fields.
/// Returns `(would_decode, failure_reasons)` where reasons are pushed in
/// ASCENDING SPEC §4 rule order: 2, 3, 4, 6/7, 8, 9, 10.
fn analyze(report: &InspectReport, str_len: usize) -> (bool, Vec<&'static str>) {
    let mut reasons: Vec<&'static str> = Vec::new();
    let tag_bytes = *report.tag.as_bytes();

    // Rule 2: HRP == "ms".
    if report.hrp != "ms" {
        reasons.push("wrong-hrp");
    }
    // Rule 3: threshold == 0.
    if report.threshold != 0 {
        reasons.push("threshold-not-zero");
    }
    // Rule 4: share-index == 's'.
    if report.share_index != 's' {
        reasons.push("share-index-not-secret");
    }
    // Rules 6 + 7 are mutually exclusive (per `RESERVED_NOT_EMITTED_V01` vs `TAG_ENTR`).
    // Push rule 6 BEFORE rule 7 in ascending order if applicable; in our v0.1
    // shape only one of {entr accept-set, reserved-not-emitted, unknown}
    // applies, so at most one of these two reasons fires.
    if tag_bytes != TAG_ENTR && tag_bytes != TAG_HASH {
        if RESERVED_NOT_EMITTED_V01.contains(&tag_bytes) {
            // Rule 7: tag is reserved-not-emitted in v0.1.
            // (Pushed after rule 6 logically — but only one of {6, 7} fires
            // because RESERVED_NOT_EMITTED_V01 ∩ accept-set = ∅, and a tag
            // either IS reserved or it's unknown.)
            reasons.push("reserved-tag-not-emitted");
        } else {
            // Rule 6: tag not in accept set.
            reasons.push("unknown-tag");
        }
    }
    // Rule 6b (SPEC_ms_hashlock §1 rule 2): a single's id must name the kind
    // its prefix byte carries. Checked for EVERY recognised kind, not inside
    // one arm, because the failure this guards is exactly the mismatch.
    let expected_tag = match report.kind {
        InspectKind::Entr | InspectKind::Mnem => Some(TAG_ENTR),
        InspectKind::Preimage => Some(TAG_HASH),
        _ => None,
    };
    if let Some(expected) = expected_tag {
        if (tag_bytes == TAG_ENTR || tag_bytes == TAG_HASH) && tag_bytes != expected {
            reasons.push("tag-kind-mismatch");
        }
    }
    // Rule 8: prefix byte must be a recognised kind (0x00 = entr, 0x02 = mnem).
    // Only flag non-zero-prefix if the kind is Unknown (not a recognised v0.2 type).
    if report.kind == InspectKind::Unknown {
        reasons.push("non-zero-prefix");
    }
    // Rule 9: total string length must be in the valid set for the detected kind.
    let valid_lengths: &[usize] = match report.kind {
        InspectKind::Mnem => VALID_MNEM_STR_LENGTHS,
        InspectKind::Preimage => VALID_PREIMAGE_STR_LENGTHS,
        _ => VALID_STR_LENGTHS,
    };
    if !valid_lengths.contains(&str_len) {
        reasons.push("unexpected-string-length");
    }
    // Rule 10: payload length matches the expected set for the detected kind.
    // - entr: payload = entropy bytes ∈ {16,20,24,28,32}
    // - mnem: payload = [lang_byte][entropy] = entropy_len + 1 ∈ {17,21,25,29,33}
    match report.kind {
        InspectKind::Entr if tag_bytes == TAG_ENTR => {
            if !VALID_ENTR_LENGTHS.contains(&report.payload_bytes.len()) {
                reasons.push("payload-length-mismatch");
            }
        }
        InspectKind::Preimage => {
            if report.payload_bytes.len() != 32 {
                reasons.push("payload-length-mismatch");
            }
        }
        InspectKind::Mnem => {
            // The codec's `Payload::validate` refuses a language code it does
            // not know (`MnemUnknownLanguage`, checked before the length), so
            // `decode` would refuse this string: say so (FIX_bughunt_ms T2).
            if report
                .language
                .is_some_and(|code| MNEM_LANGUAGE_NAMES.get(code as usize).is_none())
            {
                reasons.push("mnem-unknown-language");
            }
            // payload_bytes = [lang_byte, entropy...]; valid if len - 1 ∈ VALID_ENTR_LENGTHS.
            let entropy_len = report.payload_bytes.len().saturating_sub(1);
            if !VALID_ENTR_LENGTHS.contains(&entropy_len) {
                reasons.push("payload-length-mismatch");
            }
        }
        _ => {}
    }

    (reasons.is_empty(), reasons)
}

fn reason_text(tag: &'static str) -> &'static str {
    match tag {
        "unexpected-string-length" => {
            "string length not in valid set for this kind ([50,56,62,69,75] entr / [51,58,64,70,77] mnem / [75] preimage)"
        }
        "wrong-hrp" => "HRP is not \"ms\"",
        "threshold-not-zero" => "threshold not 0 (v0.1 is single-string only)",
        "share-index-not-secret" => "share-index not 's' (BIP-93 requires 's' for threshold=0)",
        "share-index-secret" => {
            "share-index 's' is the secret itself, not a distributed share; ms combine refuses it"
        }
        "reserved-tag-not-emitted" => "tag is planned but not yet supported by this ms",
        "unknown-tag" => "tag not in the accept set (entr, hash)",
        "tag-kind-mismatch" => "the id names a different kind than the prefix byte carries",
        "non-zero-prefix" => "prefix byte is not a recognised kind (0x00=entr, 0x02=mnem, 0x03=preimage)",
        "mnem-unknown-language" => {
            "unknown mnem wordlist-language code; known codes are 0-9"
        }
        "payload-length-mismatch" => {
            "payload length not valid for kind (entr: [16,20,24,28,32] B; mnem: [17,21,25,29,33] B)"
        }
        _ => "<unknown reason>",
    }
}

fn emit_text(report: &InspectReport, would_decode: bool, reasons: &[&'static str]) {
    if would_decode {
        let version = match report.kind {
            InspectKind::Mnem => "v0.2",
            InspectKind::Preimage => "v0.8",
            _ => "v0.1",
        };
        println!("OK: would decode {}", version);
    } else {
        println!("FAIL: would NOT decode v0.1");
        let tag = *report.tag.as_bytes();
        let ours = tag == TAG_ENTR || tag == TAG_HASH;
        for r in reasons {
            // R3, R22: an unread version or kind is named with the codec's sentence.
            if *r == "non-zero-prefix" && ours {
                let got = report.prefix_byte;
                let e = if got >> 3 != 0 {
                    ms_codec::Error::UnknownVersion { got: got >> 3 }
                } else {
                    ms_codec::Error::UnknownKind { got: got & 7 }
                };
                println!("    reason: {r} ({e})");
            } else {
                println!("    reason: {} ({})", r, reason_text(r));
            }
        }
    }
    println!();
    println!("hrp: {}", report.hrp);
    println!("threshold: {}", report.threshold);
    println!(
        "tag: {}",
        std::str::from_utf8(report.tag.as_bytes()).unwrap_or("<non-utf8>")
    );
    println!("share_index: {}", report.share_index);
    println!("prefix_byte: 0x{:02x}", report.prefix_byte);
    if payload_is_read(report) {
        println!("payload_bytes: {}", hex::encode(&report.payload_bytes));
    } else {
        println!(
            "payload_bytes: {} bytes (not printed: this ms does not read this payload)",
            report.payload_bytes.len()
        );
    }
    println!("checksum_valid: {}", report.checksum_valid);
    println!("kind: {}", report.kind.as_str());
    if let Some(lang_code) = report.language {
        let name = MNEM_LANGUAGE_NAMES
            .get(lang_code as usize)
            .copied()
            .unwrap_or("unknown");
        println!("language: {}", name);
    }
}

fn emit_json(report: &InspectReport, would_decode: bool, reasons: &[&'static str]) -> Result<()> {
    let language_name: Option<String> = report.language.map(|code| {
        MNEM_LANGUAGE_NAMES
            .get(code as usize)
            .copied()
            .unwrap_or("unknown")
            .to_string()
    });
    let json = InspectJson {
        schema_version: "1",
        report: InspectReportJson {
            hrp: report.hrp.clone(),
            threshold: report.threshold,
            tag: std::str::from_utf8(report.tag.as_bytes())
                .unwrap_or("<non-utf8>")
                .to_string(),
            share_index: report.share_index,
            prefix_byte: report.prefix_byte,
            payload_bytes_hex: payload_is_read(report).then(|| hex::encode(&report.payload_bytes)),
            payload_length: (!payload_is_read(report)).then_some(report.payload_bytes.len()),
            checksum_valid: report.checksum_valid,
            kind: report.kind.as_str().to_string(),
            language: language_name,
            leftover_bits_zero: would_decode.then_some(report.leftover_bits == 0),
        },
        would_decode,
        failure_reasons: reasons.to_vec(),
    };
    // cycle-15 Lane M (slug #8, defense-in-depth): the serialized JSON carries
    // `payload_bytes_hex` (the entropy) — scrub the buffer on drop.
    let s: Zeroizing<String> =
        Zeroizing::new(to_string(&json).expect("inspect json always serializes"));
    println!("{}", *s);
    Ok(())
}
