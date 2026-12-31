//! `ms verify` — exit-code-only validity (and optional --phrase round-trip).
//!
//! Realizes SPEC §2.4 (full command), §2.4.1 (locked validation order:
//! decode -> exit on failure -> parse phrase -> compare -> exit), §6 exit
//! codes 0 (valid) / 2 (an invalid input, a future format included) /
//! 1 (round-trip mismatch).

use bip39::{Language, Mnemonic};
use clap::Args;
use serde_json::to_string;

use crate::error::{CliError, Result};
use crate::format::VerifySuccessJson;
use crate::language::CliLanguage;
use crate::parse::{read_input, read_phrase_input, Source};

/// `ms verify` arguments.
#[derive(Args, Debug)]
pub struct VerifyArgs {
    /// Proceed even though secret material is on the command line.
    ///
    /// Other programs can read a command line while `ms` runs (`ps`, /proc), and the shell
    /// keeps it in its history. For a single-user air-gapped box, or an amnesic Tails session.
    // Read off raw argv by the guard, before clap; never consulted after parsing.
    #[arg(long)]
    pub allow_argv_secret: bool,

    /// ms1 string to verify. Use `-` or omit to read from stdin.
    pub ms1: Option<String>,

    /// Read the ms1 string from FILE instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// A named file leaves stdin free for a second private value. The command line is public
    /// (/proc, `ps`, shell history).
    #[arg(long = "in", value_name = "FILE", conflicts_with = "ms1")]
    pub in_path: Option<std::path::PathBuf>,

    /// Original BIP-39 phrase to round-trip-check against the decoded entropy.
    /// When supplied, exit 1 on mismatch. Use `-` to read phrase from stdin.
    #[arg(long)]
    pub phrase: Option<String>,

    /// BIP-39 wordlist for --phrase. For a mnem ms1 the wire language byte is
    /// authoritative; --language is advisory-only (a disagreement prints a
    /// stderr note). Omitted ⇒ english default for entr cards.
    #[arg(long)]
    pub language: Option<CliLanguage>,

    /// Emit success JSON on stdout.
    #[arg(long)]
    pub json: bool,
}

/// Run `ms verify` per SPEC §2.4.1 validation order.
pub fn run(mut args: VerifyArgs) -> Result<u8> {
    use zeroize::Zeroizing;
    // SPEC v0.9.0 §1 item 2 — consume + immediately wrap the clap-owned
    // secret-bearing `phrase` field at `run()` entry. clap-derive does not
    // natively emit `Zeroizing<String>`; `mem::take` empties the slot and
    // moves the captured String into a scrub-on-drop wrapper.
    let phrase_arg: Option<Zeroizing<String>> =
        std::mem::take(&mut args.phrase).map(Zeroizing::new);

    // Step 1: read ms1 input. Concurrent-stdin guard: if both ms1 and --phrase
    // resolve to stdin, exit immediately (clap can't catch this).
    let ms1_src = Source::new(args.ms1.as_deref(), args.in_path.as_deref())
        .on(crate::argv_guard::CH_POSITIONAL)
        .verb("verify");
    // F-679: ask the phrase's Source, not the literal `-`, which the override
    // also produces for an admitted `--phrase <p>`.
    let phrase_reads_stdin = phrase_arg.as_deref().is_some_and(|p| {
        Source::new(Some(p.as_str()), None)
            .on("--phrase")
            .reads_stdin()
    });
    // `--in /dev/stdin` (any path that is fd 0) is the same stream as `--phrase -`.
    let ms1_reads_stdin = ms1_src.reads_stdin()
        || args
            .in_path
            .as_deref()
            .is_some_and(crate::passphrase_input::path_is_stdin);
    if ms1_reads_stdin && phrase_reads_stdin {
        // Two readers on one stdin: the command line alone is wrong (64).
        return Err(CliError::Usage(
            "cannot read both ms1 and --phrase from stdin".into(),
        ));
    }
    let ms1: crate::parse::LockedInput = read_input(ms1_src)?;

    // --language is advisory-only for a mnem ms1 (the wire byte wins). Option
    // type ⇒ omission is distinguishable from explicit `--language english`, so a
    // bare verify of a non-English card emits NO spurious disagreement note.
    let (cli_lang, defaulted) = match args.language {
        Some(l) => (l, false),
        None => (CliLanguage::English, true),
    };

    // Step 2: decode the ms1 string. On failure, dispatch per §6.1.1 — phrase
    // is NEVER parsed in this branch. Every `Err` (a future format included)
    // goes through `From<ms_codec::Error>`; ONLY the `Ok((tag,payload))` arm is routed
    // through the helper, which honors the WIRE language byte for Payload::Mnem
    // (H5) and carries the #[non_exhaustive] guard + disagreement note.
    let mut stderr = std::io::stderr().lock();
    let is_mnem;
    let (entropy_recovered, effective_lang, _effective_lang_defaulted): (
        Zeroizing<Vec<u8>>,
        CliLanguage,
        bool,
    ) = match crate::error::decode_card(&ms1) {
        Ok((_tag, payload)) => {
            if phrase_arg.is_some()
                && matches!(&payload, ms_codec::Payload::Entr(_))
                && cli_lang != CliLanguage::English
            {
                use std::io::Write as _;
                let name = cli_lang.as_str();
                let _ = writeln!(
                    stderr,
                    "note: this card records no language: only the entropy was compared, reading the phrase with the {name} word list. The same entropy under another word list is a different wallet, and `ms decode` uses english unless given --language {name}."
                );
            }
            is_mnem = matches!(&payload, ms_codec::Payload::Mnem { .. });
            crate::cmd::payload_lang::payload_entropy_and_language(
                payload,
                cli_lang,
                defaulted,
                &mut stderr,
            )?
        }
        // A future format is an input this version cannot use: exit 2 like any
        // other, with the error line naming the tag (exit-code spec R5: the
        // message agrees with the code, so no "OK" line).
        Err(e) => return Err(e),
    };
    crate::advisory::warn_card_bits(&mut stderr, ms_codec::leftover_bits(&ms1)?);
    drop(stderr);
    // Typed rebind = the `lint_zeroize_discipline` evidence anchor for verify's
    // entropy local (every_canonical_zeroize_row_has_evidence_anchor).
    let entropy: Zeroizing<Vec<u8>> = entropy_recovered;

    // Step 3: parse --phrase if present.
    let phrase_supplied: Option<crate::parse::LockedInput> = match phrase_arg.as_ref() {
        Some(p) => Some(read_phrase_input(
            Source::new(Some(p.as_str()), None)
                .on("--phrase")
                .verb("verify"),
        )?),
        None => None,
    };

    // Step 4: compare or exit-0 quick.
    // SAFETY: third-party-blocked — `bip39::Mnemonic` has no Drop+Zeroize;
    // FOLLOWUP `rust-bip39-mnemonic-zeroize-upstream`. Lifetimes are bounded
    // here: supplied_mnemonic + derived_mnemonic both drop at end of arm.
    if let Some(supplied) = phrase_supplied {
        // H5: both the supplied phrase and the derived mnemonic are parsed/built
        // under the EFFECTIVE (wire) language — verify's job is "does this phrase
        // reproduce this card?", and the card's language is ground truth. A
        // different-language phrase fails `parse_in` (Bip39) or mismatches
        // (VerifyPhraseMismatch) — a true negative, never a false GREEN.
        let lang: Language = effective_lang.into();
        let supplied_mnemonic = Mnemonic::parse_in(lang, supplied.as_str()).map_err(|e| {
            if let Some(i) = super::encode::capital_word(&e, lang, supplied.as_str()) {
                return CliError::Bip39Capital(i);
            }
            match e {
                // The card names the word list, so `--language` is no way out.
                bip39::Error::UnknownWord(i) if is_mnem => CliError::Bip39CardLanguage {
                    word: i + 1,
                    language: effective_lang.as_str(),
                },
                e => CliError::Bip39(e),
            }
        })?;
        let derived_mnemonic = Mnemonic::from_entropy_in(lang, &entropy[..])
            .expect("ms-codec validates entropy length");
        // The success-log path wraps the derived phrase before passing to
        // emit_round_trip_ok; the comparison itself uses String temporaries.
        let supplied_str: Zeroizing<String> = Zeroizing::new(supplied_mnemonic.to_string());
        let derived_str: Zeroizing<String> = Zeroizing::new(derived_mnemonic.to_string());
        if *supplied_str == *derived_str {
            emit_round_trip_ok(&derived_mnemonic, effective_lang.as_str(), args.json)?;
            return Ok(0);
        } else {
            return Err(CliError::VerifyPhraseMismatch);
        }
    }

    // No --phrase: simple validity OK.
    let word_count = entropy.len() * 3 / 4;
    let str_len = ms1.len();
    emit_simple_ok(
        word_count,
        str_len,
        is_mnem.then_some(effective_lang.as_str()),
        args.json,
    )?;
    Ok(0)
}

/// `wire_language` is `Some` for a Mnem card: the label names the language the card carries.
fn emit_simple_ok(
    word_count: usize,
    str_len: usize,
    wire_language: Option<&str>,
    json: bool,
) -> Result<()> {
    let label = match wire_language {
        Some(lang) => format!("mnem ({lang})"),
        None => "v0.1 entr".to_owned(),
    };
    if json {
        let j = VerifySuccessJson {
            schema_version: "1",
            status: "valid",
            message: &format!("valid {label} ({} words, {} chars)", word_count, str_len),
        };
        println!("{}", to_string(&j).expect("verify json"));
    } else {
        println!(
            "OK: valid {label} ({} words, {} chars)",
            word_count, str_len
        );
    }
    Ok(())
}

fn emit_round_trip_ok(_mnemonic: &Mnemonic, language: &str, json: bool) -> Result<()> {
    use zeroize::Zeroizing;
    // cycle-15 Lane M (slug #9): the phrase materialized for the word count is
    // the full secret mnemonic — scrub the temp on drop.
    let wc_src: Zeroizing<String> = Zeroizing::new(_mnemonic.to_string());
    let word_count = wc_src.split_whitespace().count();
    if json {
        let j = VerifySuccessJson {
            schema_version: "1",
            status: "round-trip-ok",
            message: &format!(
                "round-trip valid ({} words, language={})",
                word_count, language
            ),
        };
        println!("{}", to_string(&j).expect("verify json"));
    } else {
        println!(
            "OK: round-trip valid ({} words, language={})",
            word_count, language
        );
    }
    Ok(())
}
