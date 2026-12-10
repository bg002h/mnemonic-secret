//! `ms decode` — recover a BIP-39 mnemonic from an ms1 string.
//!
//! Realizes SPEC §2.2 (full command surface), §5.2 (--json schema),
//! §6.3 (default-language hazard surfacing on stdout AND stderr).

use std::io::Write;

use bip39::{Language, Mnemonic};
use clap::Args;
use ms_codec::Payload;
use serde_json::to_string;

use crate::advisory::{emit_output_class_advisory, OutputClass};
use crate::error::Result;
use crate::format::DecodeJson;
use crate::language::CliLanguage;
use crate::parse::{read_input, Source};

/// `ms decode` arguments.
#[derive(Args, Debug)]
pub struct DecodeArgs {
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

    /// ms1 string to decode. Use `-` or omit to read from stdin.
    pub ms1: Option<String>,

    /// Read the ms1 string from FILE instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// The private channel that frees stdin: argv is public (/proc, `ps`, shell
    /// history), and before P2 `-` was the only alternative, so two private
    /// values could not be supplied in one invocation.
    #[arg(long = "in", value_name = "FILE", conflicts_with = "ms1")]
    pub in_path: Option<std::path::PathBuf>,

    /// BIP-39 wordlist for the recovered phrase. Default `english`.
    /// SPEC §6.3: when defaulted, both stderr AND the stdout language
    /// line carry an explicit "DEFAULT" annotation.
    #[arg(long)]
    pub language: Option<CliLanguage>,

    /// Emit a single JSON object on stdout instead of labeled-block text.
    #[arg(long)]
    pub json: bool,
}

/// Run `ms decode`.
pub fn run(args: DecodeArgs) -> Result<u8> {
    use zeroize::Zeroizing;
    // Note: `ms1` is the codex32 string, not directly secret-bearing,
    // but it's encrypted-form-equivalent (an attacker with this string
    // can recover the entropy). Wrap defensively.
    let ms1: Zeroizing<String> = Zeroizing::new(read_input(
        Source::new(args.ms1.as_deref(), args.in_path.as_deref())
            .on(crate::argv_guard::CH_POSITIONAL)
            .verb("decode"),
    )?);

    let (cli_lang, defaulted) = match args.language {
        Some(l) => (l, false),
        None => (CliLanguage::English, true),
    };

    let (_tag, payload) = ms_codec::decode(&ms1)?;
    // SPEC v0.9.0 §1 item 2 — wrap the entropy Vec at the consumer
    // boundary per `payload.rs` caller-wrap contract.
    //
    // For Payload::Mnem the wire language byte is authoritative: if the user
    // passed --language AND it disagrees with the wire, the wire wins and we
    // print a stderr note (exit 0). "Explicitly passed" is detectable because
    // args.language is Option<CliLanguage> — Some means user-set, None means
    // defaulted.
    //
    // Two-step: borrow first to compute language + emit warning, then consume
    // to extract entropy. The standalone typed binding `let entropy:
    // Zeroizing<Vec<u8>>` is the greppable discipline anchor required by the
    // `lint_zeroize_discipline` test (every_canonical_zeroize_row_has_evidence_anchor).
    let (effective_lang, effective_lang_defaulted) = match &payload {
        Payload::Entr(_) => (cli_lang, defaulted),
        Payload::Mnem {
            language: wire_code,
            ..
        } => {
            let wire_cli_lang = CliLanguage::from_code(*wire_code).unwrap_or(CliLanguage::English);
            // Wire wins; warn only if user EXPLICITLY supplied --language that disagrees.
            if !defaulted && wire_cli_lang != cli_lang {
                let mut stderr = std::io::stderr().lock();
                writeln!(
                    stderr,
                    "note: this ms1 carries wordlist language '{}'; ignoring --language {}",
                    wire_cli_lang.as_str(),
                    cli_lang.as_str()
                )
                .ok();
            }
            (wire_cli_lang, false)
        }
        // A preimage is rendered by `emit_preimage`, never as words, and the
        // verb RETURNS here: the second match below (entropy extraction) is
        // never reached for this kind and keeps its catch-all (SPEC_ms_hashlock §5).
        Payload::Preimage(x) => return emit_preimage(x, args.json),
        // ms_codec::Payload is #[non_exhaustive]; guard against future variants.
        _ => unreachable!("ms-codec decode returned unknown Payload variant"),
    };
    let entropy: Zeroizing<Vec<u8>> = match payload {
        Payload::Entr(b) => Zeroizing::new(b),
        Payload::Mnem { entropy, .. } => Zeroizing::new(entropy),
        _ => unreachable!("ms-codec decode returned unknown Payload variant"),
    };

    let lang: Language = effective_lang.into();
    // SAFETY: third-party-blocked — `bip39::Mnemonic` has no Drop+Zeroize;
    // FOLLOWUP `rust-bip39-mnemonic-zeroize-upstream`.
    let mnemonic = Mnemonic::from_entropy_in(lang, &entropy[..])
        .expect("ms-codec validates entropy length; from_entropy_in cannot fail");
    let phrase: Zeroizing<String> = Zeroizing::new(mnemonic.to_string());
    let word_count = phrase.split_whitespace().count();

    if args.json {
        emit_json(
            &entropy[..],
            &phrase,
            effective_lang.as_str(),
            word_count,
            effective_lang_defaulted,
        )?;
    } else {
        emit_text(
            &entropy[..],
            &phrase,
            effective_lang.as_str(),
            word_count,
            effective_lang_defaulted,
        )?;
    }
    emit_output_class_advisory(
        OutputClass::PrivateKeyMaterial,
        &mut std::io::stderr().lock(),
    );
    Ok(0)
}

fn emit_json(
    entropy: &[u8],
    phrase: &str,
    language: &str,
    word_count: usize,
    language_defaulted: bool,
) -> Result<()> {
    let json = DecodeJson {
        schema_version: "1",
        entropy_hex: hex::encode(entropy),
        phrase: phrase.to_string(),
        language,
        word_count,
        language_defaulted,
    };
    // cycle-15 Lane M (slug #8, defense-in-depth): the serialized JSON carries
    // the entropy hex + phrase — scrub the buffer on drop.
    let s: zeroize::Zeroizing<String> = zeroize::Zeroizing::new(
        to_string(&json).expect("decode json serialization always succeeds"),
    );
    println!("{}", *s);
    Ok(())
}

fn emit_text(
    entropy: &[u8],
    phrase: &str,
    language: &str,
    word_count: usize,
    language_defaulted: bool,
) -> Result<()> {
    println!("entropy: {}", hex::encode(entropy));
    println!("phrase: {}", phrase);
    if language_defaulted {
        println!(
            "language: {} ({} words, default — verify against your records)",
            language, word_count
        );
        let mut stderr = std::io::stderr().lock();
        writeln!(
            stderr,
            "note: --language defaulted to '{}'; if your wallet was created with a different wordlist, decode with --language <lang>.",
            language
        )
        .ok();
    } else {
        println!("language: {} ({} words)", language, word_count);
    }
    Ok(())
}

/// Render a preimage: kind, hex, digest. NEVER words -- a preimage is not
/// entropy, and a 24-word rendering would be a seed nobody holds
/// (SPEC_ms_hashlock §5).
pub(crate) fn emit_preimage(x: &[u8; 32], json: bool) -> crate::error::Result<u8> {
    use ms_codec::hashlock::HashKind;
    use std::io::Write;
    // EVERY KIND'S DIGEST, NOT sha256's ALONE (F-534).
    //
    // This printed one `digest:` line, computed with digest_sha256, under a
    // label that names no function. With four hash kinds in the world that is
    // the silence SPEC_hashlock_kinds §13.4 forbids next door: an operator
    // verifying a PLATE through `ms decode` got an answer for sha256 with
    // nothing saying a choice had been made for them.
    //
    // The shape is `ms hashlock`'s own, deliberately -- it already prints all
    // four when no `--kind` is given, "a plate cut before this existed carries
    // no kind, and a lookup beats an impossible check". A preimage ms1 carries
    // no kind either, by construction, so the lookup is the only honest answer
    // here and there is no `--kind` to add: the four lines ARE the answer.
    let by_kind: Vec<(&'static str, String)> = HashKind::ALL
        .iter()
        .map(|k| (k.token(), hex::encode(k.digest(x).as_slice())))
        .collect();
    let hx = hex::encode(x);
    let mut out = crate::sink::Out;
    if json {
        let digests: serde_json::Map<String, serde_json::Value> = by_kind
            .iter()
            .map(|(t, d)| ((*t).to_string(), serde_json::Value::from(d.as_str())))
            .collect();
        // `digest` IS RETAINED and still sha256, because a consumer parsing
        // this object predates the other three kinds and removing the key
        // would break it for a reason it cannot see. `digests_by_kind` is the
        // key that answers the real question, named as `ms hashlock` names it.
        let hh = by_kind[0].1.clone();
        writeln!(
            out,
            "{}",
            serde_json::json!({
                "kind": "preimage",
                "preimage_hex": hx,
                "digest": hh,
                "digest_kind": "sha256",
                "digests_by_kind": digests,
            })
        )
        .ok();
    } else {
        writeln!(
            out,
            "kind:      preimage (hashlock, 32 bytes / 64 hex characters)"
        )
        .ok();
        writeln!(out, "preimage:  {hx}").ok();
        // A preimage ms1 carries NO kind, so this cannot say which digest the
        // operator's wallet commits to -- it says all four and lets them look
        // theirs up. The bare `digest:` label it replaced implied an answer.
        writeln!(out, "digests:").ok();
        for (token, d) in &by_kind {
            writeln!(out, "  {token:<10} {d}").ok();
        }
        writeln!(
            out,
            "           (a preimage carries no hash kind; match the one your wallet uses)"
        )
        .ok();
    }
    let mut err = std::io::stderr().lock();
    crate::advisory::emit_output_class_advisory(
        crate::advisory::OutputClass::PrivateKeyMaterial,
        &mut err,
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    // Decode logic is mostly delegation to ms-codec + bip39; integration tests
    // (Phase 4) cover the stdout/stderr formatting end-to-end. No unit tests
    // here — would just be re-tests of bip39's own `from_entropy_in`.
}
