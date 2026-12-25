//! `ms` — engrave-friendly BIP-39 entropy backups (the `ms1` format).
//!
//! Companion CLI to the `ms-codec` library. See `design/SPEC_ms_cli_v0_1.md`
//! for the full surface specification.

#![allow(missing_docs)] // ms-cli is binary-only; field-level docs are pretty but not load-bearing for a non-published lib API. Mirror md-cli precedent at crates/md-cli/src/main.rs:1.

// First, so its print macros shadow std's in every module below.
#[macro_use]
mod sink;

mod advisory;
mod argv_guard;
mod bip39_friendly;
mod clap_text;
mod cmd;
mod codex32_friendly;
mod error;
mod exit_code;
mod format;
mod hashlock_phrase;
mod language;
// Inline copy of mnemonic-toolkit's mlock module per SPEC §5 + §6 G6.
// Test helpers (failure_count_for_test, first_errno_for_test, etc.) are
// part of the verbatim diff manifest; they're unused in ms-cli's binary
// context (no integration tests reach them yet) but kept to preserve
// byte-equality with the toolkit's source under G6 normalization.
#[allow(dead_code)]
mod mlock;
mod out;
mod parse;
mod passphrase_input;
mod process_hardening;
mod zero_free;

use std::io::Write;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

use error::{CliError, Result};
use format::{ErrorBodyJson, ErrorEnvelopeJson};

/// Top-level `after_help` footer (renders on both `ms -h` and `ms --help`).
/// Mirror of the `mnemonic` CLI footer: points users who hold the entropy
/// (an ms1 backup / seed words) but have lost the BIP-39 passphrase at
/// btcrecover. A BIP-39 passphrase has no internal verifier, so it cannot
/// be brute-forced from the entropy alone — correctness is only definable
/// against a known address/xpub/master-fingerprint (external-derivation
/// oracle, which `ms` does not perform — `ms` only encodes/decodes
/// entropy). Date-stamped per the 2026-05-25 recon decision; guarded by
/// `tests/cli_help_pointer.rs` and mirrored in the constellation manual at
/// `mnemonic-toolkit/docs/manual/src/40-cli-reference/43-ms.md`.
const PASSPHRASE_RECOVERY_HELP: &str = "\
RECOVERING A FORGOTTEN BIP-39 PASSPHRASE:
  If you have your entropy (your ms1 backup or seed words) but not the
  BIP-39 passphrase (the optional \"25th word\"), it cannot be
  brute-forced from the entropy alone. An external open-source tool can:
  btcrecover searches passphrase candidates and confirms each by deriving
  an address / xpub / master-fingerprint at common default paths and
  matching a value you already know.
    btcrecover (maintained):  https://github.com/3rdIteration/btcrecover
    original:                 https://github.com/gurnec/btcrecover
  Pointer current as of 2026-05-25. Run untrusted recovery tools
  offline, on an air-gapped machine.";

#[derive(Parser, Debug)]
#[command(
    name = "ms",
    version,
    about = "ms — engrave-friendly BIP-39 entropy backups (the ms1 format)",
    // The exit-status legend comes last (exit-code spec R11).
    after_help = format!("{PASSPHRASE_RECOVERY_HELP}\n\n{}", exit_code::HELP_LEGEND)
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// One `Exit status:` line per verb (exit-code spec R11; the root legend
/// names the bits). Shown by both `-h` and `--help`.
const EXIT_SEED_READER: &str = "Exit status: 0 done; 2 invalid input (bad checksum, length, phrase or hex; empty input); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.";
/// The same, for the verbs that also write an `--out` file.
const EXIT_SEED_WRITER: &str = "Exit status: 0 done; 2 invalid input (bad checksum, length, phrase or hex; empty input); 8 refused (unsafe argument or output, including --out naming the --in file); 32 an I/O failure (added to the code); 64 a bad command line.";
const EXIT_HASHLOCK: &str = "Exit status: 0 done; 2 invalid input (bad hex, phrase or ms1; empty input); 8 refused (unsafe argument or output, including --out naming the --in file, or a digest-shaped phrase); 32 an I/O failure (added to the code); 64 a bad command line (sources, flag gates).";
const EXIT_INSPECT: &str = "Exit status: 0 the string would decode (or the share would combine); 2 would not decode, or would not combine (the report is printed); 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
const EXIT_VERIFY: &str = "Exit status: 0 valid (and the phrase matches); 1 the phrase does not match; 2 invalid input; 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.";
const EXIT_PRINTER: &str =
    "Exit status: 0 done; 32 an I/O failure (stdout or --out); 64 a bad command line.";
const EXIT_REPAIR: &str = "Exit status: 0 already valid; 20 corrected (16 repaired + 4 verify before use); 22 corrected, but not a card or share (--out not written); 2 uncorrectable, mixed case, or not a card or share; 8 refused (unsafe argument or output, including --out naming the --in file); 32 an I/O failure, added to the code, e.g. 52 for a lost corrected report; 64 a bad command line.";
const EXIT_SPLIT: &str = "Exit status: 0 done; 2 invalid input; 8 refused (unsafe argument or output, including --out naming the --in file); 32 an I/O failure (added to the code); 64 a bad command line (K or N out of range).";
const EXIT_COMBINE: &str = "Exit status: 0 recovered; 2 invalid shares (bad checksum, the secret share, an inconsistent set, too few); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.";

#[derive(Subcommand, Debug)]
enum Command {
    /// Derive the master fingerprint (+ account xpub with --origin-path) — read-only public derivation.
    #[command(after_help = EXIT_SEED_READER)]
    Derive(cmd::derive::DeriveArgs),

    /// Encode a BIP-39 mnemonic (or hex entropy) as an ms1 string for engraving.
    #[command(
        after_help = EXIT_SEED_WRITER,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms encode --in phrase.txt                     # ms1 on stdout; word count etc. on stderr\n  ms encode --in phrase.txt --group-size 5      # the ms1 in groups of 5, for hand engraving\n  ms encode --phrase - < phrase.txt             # the phrase on stdin\n  ms encode --hex - --no-engraving-card < entropy.hex\n  ms encode --in phrase.txt --out new-card.ms1  # the ms1 to a new owner-only file\n  ms encode --in phrase.txt --json | jq .ms1\n\nKeep secrets off the command line. Phrases and hex are refused unless\n--allow-argv-secret is given (argv is visible to `ps` and lands in shell\nhistory). Use --in FILE, or `-` for stdin.", EXIT_SEED_WRITER)
    )]
    Encode(cmd::encode::EncodeArgs),

    /// Decode an ms1 string back to its BIP-39 mnemonic and entropy bytes.
    #[command(
        after_help = EXIT_SEED_WRITER,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms decode --in card.ms1\n  ms decode - < card.ms1\n  ms decode --in card.ms1 --language french\n  ms decode --in card.ms1 --json | jq .phrase", EXIT_SEED_WRITER)
    )]
    Decode(cmd::decode::DecodeArgs),

    /// Derive a hashlock preimage from a phrase (or take one), print the `hash:` record, and back the preimage up as an ms1 plate string.
    #[command(
        after_help = EXIT_HASHLOCK,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms hashlock --kind sha256 --hashlock-phrase-stdin < phrase.txt\n  ms hashlock --kind ripemd160 --hashlock-phrase-stdin < phrase.txt\n  ms hashlock --kind sha256 --hashlock-phrase-stdin --method sha256 < phrase.txt\n  ms hashlock --kind sha256 --random --out preimage.txt\n  ms hashlock --kind sha256 --random-phrase --out preimage.txt\n\nTHE --kind IS IN EVERY LINE ON PURPOSE (F-553). Omitting it is legal and\nlists all four digests on stderr -- but STDOUT carries the sha256 record,\nand stdout is what a pipe consumes. An operator whose wallet is ripemd160\nfollowing a taught one-liner without --kind packs a sha256 payload.", EXIT_HASHLOCK)
    )]
    Hashlock(cmd::hashlock::HashlockArgs),

    /// Inspect an ms1 string's structural fields and decoder verdict.
    #[command(
        after_help = EXIT_INSPECT,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms inspect --in card.ms1          # verdict + fields\n  ms inspect --in card.ms1 --json   # structured output for tooling\n  ms inspect - < typed-back.txt     # a card typed back in its grouped form", EXIT_INSPECT)
    )]
    Inspect(cmd::inspect::InspectArgs),

    /// Verify an ms1 string is valid (and optionally round-trips against a phrase).
    #[command(
        after_help = EXIT_VERIFY,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms verify --in card.ms1                                # exit 0 = valid v0.1\n  ms verify --in card.ms1 --phrase - < phrase.txt        # round-trip; exit 1 on mismatch\n  ms verify --in card.ms1 --phrase - --json < phrase.txt # structured outcome", EXIT_VERIFY)
    )]
    Verify(cmd::verify::VerifyArgs),

    /// Print the SHA-pinned v0.1 test-vector corpus as JSON.
    #[command(
        after_help = EXIT_PRINTER,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms vectors                # embedded JSON\n  ms vectors --pretty       # indented JSON\n  ms vectors | jq '.[0]'    # filter via jq", EXIT_PRINTER)
    )]
    Vectors(cmd::vectors::VectorsArgs),

    /// Emit a SPEC §7 JSON description of this CLI's flag surface (for `mnemonic-gui`).
    ///
    /// Consumed by the `mnemonic-gui` schema-mirror CI gate (v0.2+).
    /// Intentionally lossy: complex GUI `FlagKind` variants map to
    /// `"text"` upstream and are hand-overridden in the GUI schema
    /// file after JSON-bootstrap import. See `bg002h/mnemonic-gui`
    /// `FOLLOWUPS.md` entry `mnemonic-gui-schema-mirror`.
    #[command(
        name = "gui-schema",
        after_help = EXIT_PRINTER,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms gui-schema | jq .version             # always 1\n  ms gui-schema | jq '.subcommands[].name' # list subcommands\n  ms gui-schema | jq '.subcommands[] | select(.name == \"encode\").flags'", EXIT_PRINTER)
    )]
    GuiSchema,

    /// Generate roff man pages (one per subcommand) into a directory.
    ///
    /// Emits `ms.1` plus `ms-<sub>.1` for each subcommand, clap-generated
    /// from this binary's own command tree (binary-faithful by construction).
    /// `scripts/install.sh` invokes this post-`cargo install` to drop pages
    /// into the user manpath; the man set also ships as the `ms-man.tar.gz`
    /// release asset on each `ms-cli-v*` tag.
    #[command(
        name = "gen-man",
        after_help = EXIT_PRINTER,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms gen-man --out ./man         # write ms.1, ms-encode.1, … into ./man\n  ms gen-man --out \"${XDG_DATA_HOME:-$HOME/.local/share}/man/man1\"   # user manpath", EXIT_PRINTER)
    )]
    GenMan(cmd::gen_man::GenManArgs),

    /// Repair an ms1 string via BCH error correction (exit 20 = corrected, VERIFY before use).
    ///
    /// Type ? for each character after ms1 that you cannot read (up to 8, and then every other
    /// character must be right), or let repair fix up to 4 changed characters. Keep the original
    /// length and use one case throughout. With --out FILE, stdout carries no corrected string and
    /// no report. Exit 20 (16 corrected +
    /// 4 unverified) on correction-applied (a corrected ms1 is an UNVERIFIED
    /// candidate that cannot self-verify; confirm independently before use; D26);
    /// exit 0 if input was already valid; exit 2 if BCH-uncorrectable
    /// (`TooManyErrors`) or the input is neither an ms1 card nor a K-of-N
    /// share; 22 (20 + 2) if a correction was applied but the corrected string
    /// is neither. A share repairs like a card (0 or 20).
    #[command(
        after_help = EXIT_REPAIR,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms repair --in broken.txt                    # text-form report on stdout\n  ms repair --ms1 - < broken.txt               # read the ms1 from stdin\n  ms repair --in broken.txt --json             # JSON envelope on stdout\n  ms repair --in broken.txt --out repaired.ms1 # the repaired ms1 alone, to an owner-only file", EXIT_REPAIR)
    )]
    Repair(cmd::repair::RepairArgs),

    /// Split a secret (mnemonic / hex entropy) into N codex32 K-of-N shares.
    ///
    /// Any K of the N shares recombine to the original via `ms combine`. The
    /// whole N-share SET is secret-equivalent (a stderr `PrivateKeyMaterial`
    /// advisory is emitted). A non-English `--phrase` splits as a `mnem`
    /// share-set so the wordlist language survives the split. Bounds: 2 ≤ K ≤ 9 and K ≤ N ≤ 31.
    #[command(
        after_help = EXIT_SPLIT,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms split --in phrase.txt -k 2 -n 3\n  ms split --hex - -k 3 -n 5 < entropy.hex\n  ms split --in phrase.txt -k 2 -n 3 --out shares.txt   # one share per line, owner-only\n  ms split --language japanese --in phrase-ja.txt -k 2 -n 3 --json | jq .shares", EXIT_SPLIT)
    )]
    Split(cmd::split::SplitArgs),

    /// Recombine K-of-N codex32 shares (from `ms split`) into the original secret.
    ///
    /// Supply K (or more) distributed shares with distinct indices. The recovered
    /// secret is emitted per `--to` (default `phrase`; also `entropy` / `ms1`).
    /// The secret-at-`s` share is NEVER a valid input. Recovered output is
    /// private key material (a stderr advisory is emitted).
    #[command(
        after_help = EXIT_COMBINE,
        after_long_help = format!("{}\n\n{}", "EXAMPLES:\n  ms combine --in shares.txt                # recover the BIP-39 phrase (one share per line)\n  ms combine - < shares.txt                 # the same shares on stdin\n  ms combine --in shares.txt --to ms1       # recover a single ms1 string\n  ms combine --in shares.txt --to entropy   # recover raw entropy hex\n  ms combine --in shares.txt --json | jq -er 'select(.language_defaulted == false) | .phrase'", EXIT_COMBINE)
    )]
    Combine(cmd::combine::CombineArgs),
}

/// Architect T2 (tk/ms ZeroFree allocator): every block the process frees is
/// zeroed first, so freed copies of secrets (clap's `OsString`s, plain
/// `String`s) do not stay in freed memory.
#[global_allocator]
static ALLOC: zero_free::ZeroFree<std::alloc::System> = zero_free::ZeroFree(std::alloc::System);

fn main() -> ExitCode {
    // Deny other-UID reads of /proc/$PID/{mem,environ,...} + core dumps (not cmdline).
    process_hardening::set_non_dumpable();

    // §6d, AND THE ORDERING IS THE FIX. This must decide before
    // `Cli::try_parse()` below: clap names the offending VALUE in its error for
    // every shape with no declared flag to blame, so a guard placed one line
    // lower has already lost -- it would put the material in a SECOND public
    // place while refusing it. `ms encode --nosuchflag --phrase <seed>` is the
    // invocation that tells the two apart.
    //
    // A refusal is exit 8, REFUSED (the exit-code spec's R2: this guard runs
    // before the parser, so a secret on argv plus a bad flag is 8, not 64).
    // F-687 fold 1 (review N1): `std::env::args()` PANICS (exit 101) on a
    // non-UTF-8 argument. Refuse it as a usage error instead, naming only the
    // position -- the bytes may be a secret, so they are never echoed.
    let argv: Vec<String> = match std::env::args_os()
        .enumerate()
        .map(|(i, a)| a.into_string().map_err(|_| i))
        .collect::<std::result::Result<Vec<String>, usize>>()
    {
        Ok(v) => v,
        Err(i) => {
            eprintln!(
                "error: argument {i} on argv (0 is `ms` itself) is not valid UTF-8; \
                 refused (the value is not shown)"
            );
            return ExitCode::from(exit_code::USAGE);
        }
    };
    // `--allow-argv-secret` is a CHANNEL, not a flag: its own parse happens
    // here too, or it could not be honoured without parsing the very argv the
    // guard exists to protect. When it applies, `decide` hands back a
    // SUBSTITUTED argv -- the override token dropped, each admitted value
    // replaced by `-` -- and seeds the material into a side channel the intake
    // helpers consult before stdin.
    let parse_argv: Vec<String> = match argv_guard::decide(&argv) {
        argv_guard::Decision::Refuse(msg) => {
            // An ms1 token in a call refused for another token: warned as not
            // taken, ahead of that refusal, which carries the one purge block.
            eprint!("{}", argv_guard::ended_block(&argv, false));
            eprintln!("ms: {msg}");
            return ExitCode::from(exit_code::REFUSED);
        }
        argv_guard::Decision::Usage(msg) => {
            eprint!("{}", argv_guard::ended_block(&argv, true));
            eprintln!("error: {msg}");
            return ExitCode::from(exit_code::USAGE);
        }
        argv_guard::Decision::Proceed(v) => v,
    };

    // `try_parse_from`, in two steps, so the guard can ask which argument each
    // ms1 token was bound to. Its warning comes before anything else the call
    // prints, including clap's own error or help.
    let parsed = Cli::command()
        .try_get_matches_from(&parse_argv)
        .and_then(|m| Cli::from_arg_matches(&m).map(|cli| (cli, m)));
    let cli = match parsed {
        Ok((cli, m)) => {
            argv_guard::announce(Some(&m));
            cli
        }
        Err(e) => {
            argv_guard::announce(None);
            // Clap returns Err for two non-error terminations: --version
            // (ErrorKind::DisplayVersion) and --help (ErrorKind::DisplayHelp).
            // Output is on stdout and the canonical Unix exit is 0. The
            // catch-all 64 below preserves SPEC §6's carve-out for *real*
            // parse errors (overrides clap's default of 2 to keep 2
            // reserved for ms1 format violations).
            // --help and --version go to stdout under the same write-error
            // rule as the verbs (`sink`); a parse error goes to stderr, in
            // `clap_text`'s words, which never print an argument's text
            // (MSE-W1): whatever the guard above does not classify, clap
            // rejects without printing it back.
            if e.use_stderr() {
                // A position counts the argv as typed. When the guard
                // substituted (an override or an ms1 token), the argv clap
                // parsed is not that argv, so no position is given.
                let typed: &[String] = if parse_argv == argv { &argv } else { &[] };
                eprint!("{}", clap_text::clap_error_text(&Cli::command(), &e, typed));
            } else if !sink::read_only() {
                if let Err(w) = e.print() {
                    sink::failed(&w);
                }
            }
            return match e.kind() {
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                    ExitCode::from(sink::exit_code(exit_code::OK))
                }
                _ => ExitCode::from(exit_code::USAGE),
            };
        }
    };

    let json_mode = is_json_mode(&cli.command);

    let result: Result<u8> = match cli.command {
        Command::Derive(args) => cmd::derive::run(args),
        Command::Encode(args) => cmd::encode::run(args),
        Command::Decode(args) => cmd::decode::run(args),
        Command::Hashlock(args) => cmd::hashlock::run(args),
        Command::Inspect(args) => cmd::inspect::run(args),
        Command::Verify(args) => cmd::verify::run(args),
        Command::Vectors(args) => cmd::vectors::run(args),
        Command::GuiSchema => cmd::gui_schema::run(),
        Command::GenMan(args) => cmd::gen_man::run(args),
        Command::Repair(args) => cmd::repair::run(args),
        Command::Split(args) => cmd::split::run(args),
        Command::Combine(args) => cmd::combine::run(args),
    };

    let code = match result {
        Ok(code) => code,
        Err(e) => {
            emit_error(&e, json_mode);
            e.exit_code()
        }
    };

    // Cycle B SPEC §2 row 3 + §6 G2.5 — emit a 2-line stderr summary iff
    // any pin_pages_for call soft-failed during this invocation. No-op
    // when failure_count == 0. Runs on both Ok and Err paths.
    mlock::report_at_exit();

    ExitCode::from(sink::exit_code(code))
}

fn is_json_mode(cmd: &Command) -> bool {
    match cmd {
        Command::Derive(a) => a.json,
        Command::Encode(a) => a.json,
        Command::Decode(a) => a.json,
        Command::Hashlock(a) => a.json,
        Command::Inspect(a) => a.json,
        Command::Verify(a) => a.json,
        Command::Vectors(_) => false, // vectors output is always JSON-shaped
        Command::GuiSchema => false,  // gui-schema output is always JSON-shaped
        Command::GenMan(_) => false,  // gen-man writes files; no JSON error envelope
        Command::Repair(a) => a.json,
        Command::Split(a) => a.json,
        Command::Combine(a) => a.json,
    }
}

fn emit_error(e: &CliError, json_mode: bool) {
    if json_mode && !e.stderr_only() {
        // JSON-mode errors go to stdout (one stream) per SPEC §6.3.
        let envelope = ErrorEnvelopeJson {
            schema_version: "1",
            error: ErrorBodyJson {
                kind: e.kind(),
                message: e.message(),
                exit_code: e.exit_code(),
                details: e.details(),
            },
        };
        let s = serde_json::to_string(&envelope).expect("error envelope serializes");
        println!("{}", s);
    } else {
        // Text-mode errors, and the two `stderr_only` errors in both modes (a failed
        // `--out` write; `--out` being standard output), go to stderr.
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr, "{}", e).ok();
    }
}

/// The binary's allocator row (architect T2): this test binary is built from
/// this file, so a plain `Vec` goes through the installed global allocator.
/// The freed block is read back through `/proc/self/mem` (a file read, not a
/// Rust read of freed memory), with a live guard block after it so it stays a
/// heap chunk; bytes `[32, N)` are checked, clear of glibc's free-list words.
/// Linux only (`/proc`). Runs on glibc only, because musl's allocator may
/// return the freed page to the system (reading it then fails) and the byte
/// offsets are glibc's; `ZeroFree` itself is covered on every target by
/// `zero_free.rs`'s tests.
/// Row ms-zf-musl-install-unchecked: the read-back row below runs on glibc only, so the
/// declaration itself is pinned on every target.
#[cfg(test)]
mod zero_free_declared_tests {
    #[test]
    fn zf_main_declares_the_global_allocator() {
        let _: &super::zero_free::ZeroFree<std::alloc::System> = &super::ALLOC;
        let attr = concat!(
            "#[global_",
            "allocator]\nstatic ALLOC: zero_free::ZeroFree<std::alloc::System>"
        );
        assert!(include_str!("main.rs").contains(attr));
    }
}

#[cfg(all(test, target_os = "linux", target_env = "gnu"))]
mod zero_free_main_tests {
    use std::fs::File;
    use std::hint::black_box;
    use std::os::unix::fs::FileExt;

    const N: usize = 4096;
    const MARK: u8 = 0xA5;

    /// A block the binary frees holds none of its bytes past glibc's words.
    #[test]
    fn zf_main_installs_zero_free() {
        let mem = File::open("/proc/self/mem").unwrap();
        let block = black_box(vec![MARK; N]);
        let guard = black_box(vec![1u8; 64]);
        let addr = block.as_ptr() as usize;
        drop(block);
        let mut buf = [0u8; N];
        mem.read_exact_at(&mut buf, addr as u64).unwrap();
        drop(guard);
        let left = buf[32..].iter().filter(|&&b| b == MARK).count();
        assert_eq!(left, 0, "freed block keeps {left} marker bytes");
    }
}
