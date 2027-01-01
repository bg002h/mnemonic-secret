# ms-cli

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

Companion CLI to the [`ms-codec`](https://crates.io/crates/ms-codec) library — encode BIP-39 entropy as `ms1` strings for steel-plate engraving, decode/inspect/verify the engraved strings, split a secret into K-of-N shares and combine them, back up a hashlock preimage, dump the SHA-pinned test-vector corpus, and BCH error-correct a damaged ms1 string.

`ms` keeps `encode`, `decode` and the ms1-only verbs `hashlock`, `split` and `combine`. Verbs that several formats share belong to the toolkit (`mnemonic`). `repair` moves first: `ms repair` is planned for removal, and `mnemonic repair --ms1 -` (paste the string, press Enter, then Ctrl-D) repairs an ms1 string today, a seed card and a hashlock preimage plate (`ms10hash…`) alike; confirm the digest of a repaired plate with `ms hashlock --kind <KIND> --in FILE --no-engraving-card`. `inspect`, `verify` and `derive` are candidates to move later. `vectors`, `gui-schema` and `gen-man` describe `ms` itself and stay. Full table: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

## Installation

```bash
cargo install --locked --git https://github.com/bg002h/mnemonic-secret --tag ms-cli-v0.29.0 ms-cli
```

This builds the tagged release from source. The crates.io copy (`cargo install ms-cli`) is ms-cli 0.14.0, which lacks every fix since; do not use it.

The installed binary is named `ms`.

## Quickstart

Use a trusted offline machine in private, with screen recording, logging and scrollback disabled. The terminal **shows seed input as you type**. End the input with Enter then Ctrl-D on Unix. Choose a new filename on protected storage in a directory only you can access. A card file is plaintext. Anyone with it can recover the underlying material.

```bash
# Enter the original mnemonic on stdin.
ms encode --phrase - --out card.ms1

# Enter the words independently a second time.
ms verify --in card.ms1 --phrase -

# Inspect the card, then recover the words on a private display.
ms inspect --in card.ms1
ms decode --in card.ms1
```

**Keep secrets out of command arguments.** The shell may save them before ms starts. Recognized literal ms1 cards and shares are accepted with a warning. Inline phrases, passphrases and hex are refused by default. The explicit `--allow-argv-secret` override exposes them. Prefer stdin or a protected input file.

### Output rules

- `encode`, `repair`, `decode`, `combine` and `hashlock` (non-random) write `--out FILE` owner-only (0600) and refuse an existing FILE (exit 8); `--replace` permits replacing it, including the target of a symlink, and prints `ms: replaced <path>` on stderr. `split` and `hashlock --random` always refuse an existing FILE: their output cannot be re-made.
- With `--out FILE` the secret goes to FILE only (`hashlock --emit-record` also prints the `phrase:` record, a secret, on the stderr card). Stdout keeps only public output: `--json` prints only public fields (every verb with `--out`), `repair` prints no report, and `decode` and `combine` print no secret line. A hashlock's public digest still goes to stdout.
- Shell redirection can create a file that other accounts can read. Use `--out FILE`, or encrypt the output directly. Keep temporary plaintext off persistent media where possible.
- Memory locking is best effort. The CLI attempts to lock completed input buffers through use, including normalized phrases, passphrases and share strings. It wipes these buffers before releasing their page locks. The initial read, earlier allocations, terminal history and copies made by other software are outside this guarantee.

## Engraving caveat

Label the backup **ms1** with its payload kind. Keep an ms-aware decoder offline. The format uses codex32 checksums and sharing with an ms-specific payload. Importing the raw payload as a BIP-93 master seed can lead to a different wallet.

A card encoded from `--hex` or from an English phrase (kind `entr`) does NOT carry the BIP-39 wordlist language. A card encoded from a non-English phrase (`ms encode --phrase - --language japanese`, say) is kind `mnem` and carries the language on the wire; `ms decode` reads it from the card, and a `--language` that disagrees is ignored with a note. For an `entr` card, `ms decode` defaults to `--language english` and says so on stdout (`language: english (12 words, default — verify against your records)`) and stderr. Record your wordlist language alongside the card either way. The BIP-39 passphrase is never on the card. The hazard is discussed in [`design/SPEC_ms_v0_1.md` §6.3](https://github.com/bg002h/mnemonic-secret/blob/master/design/SPEC_ms_v0_1.md) and [`design/SPEC_ms_mnem_wordlist_language.md`](https://github.com/bg002h/mnemonic-secret/blob/master/design/SPEC_ms_mnem_wordlist_language.md).

## K-of-N shares and hashlock preimages

```bash
# Split hex entropy into 3 shares, any 2 of which recover it. Each run draws a
# new share set; --out must not exist yet.
ms split --threshold 2 --shares 3 --hex - --out shares.txt

# Recombine: a file holding any 2 of the 3 share strings, one per line.
ms combine --in two-shares.txt

# A random hashlock preimage: the 32-byte secret goes to plate.ms1 (an
# ms10hash... plate string); stdout gets only the public `hash:` digest record.
ms hashlock --kind sha256 --random --out plate.ms1

# Re-derive the digest from the plate.
ms hashlock --kind sha256 --in plate.ms1
```

`ms split --phrase -` takes a phrase on stdin instead; a non-English phrase splits as a `mnem` share set, so the language survives. The whole share set is as secret as the seed. A hashlock preimage is not a seed: `ms decode` prints it as kind, hex and digest, never as words.

For automated `combine --json` phrase recovery check that `language_defaulted` is explicitly false before using the words. If true or absent, confirm the original language using independent records. For a language-free card use `combine --to ms1` and decode with the confirmed `--language`. Shares never include the BIP-39 passphrase.

## `ms repair` — BCH error correction

Use one letter case throughout. For known unreadable positions put one `?` per symbol after `ms1`, preserving the original length. Repair can fill up to eight such markers or handle up to four substitutions separately. It cannot infer missing positions. Every change needs independent confirmation.

```bash
# Repair a corrupted ms1 string (up to 4 single-character substitutions
# via BCH(93,80,8) t=4 capacity). broken.txt holds ms10entrsqqqqqqqqqqqzqqqqqqqqqqqqqqqqcj9sxraq34v7f.
ms repair --in broken.txt
# stdout:
#   # Repair report
#   #   ms1 chunk 0: 1 correction at position 17: 'z' -> 'q'
#   ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f   # corrected on last line
# stderr:
#   warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only
#   repair: correction UNVERIFIED — a corrected seed card cannot be self-verified; confirm the derived address/xpub against a known-good copy before use; BIP-93 recommends confirming a corrected codex32 string
# exit status: 20 (16 a correction was applied + 4 verify before trusting)

# Stdin via `-`:
ms repair --ms1 - < broken.txt

# JSON envelope (the D27 `RepairJson` shape of `mnemonic repair --json` /
# `mk repair --json` / `md repair --json`, plus a "verdict": "candidate"
# field that md's envelope does not carry):
ms repair --in broken.txt --json
```

The codes are the constellation's (see the legend at the end of `ms --help`):
1 to 63 are sums of 1 a check said no, 2 an input is invalid, 4 verify before
trusting, 8 refused, 16 a correction was applied, 32 a file or device failed;
64 is a bad command line and 101 an internal error.

| Exit | Meaning |
|---|---|
| `0` | valid input, no correction. |
| `20` | **`VERIFY-ME` Candidate** (16 + 4; Cycle F, `ms1-repair-demote-to-candidate` — a funds fix) — at least one corrected symbol. Check the UNVERIFIED advisory. A single ms1 has no oracle, so 16 never comes without 4. |
| `22` | a correction was applied, but the corrected string is not an ms1 card this version decodes (20 + 2): no file is written. |
| `2` | unrepairable (checksum recovery failed, a structural ms1 error before correction could run, or a clean string that is not a card), or empty input. Nothing is printed. |
| `8` | refused, for example an unsafe output destination or a prohibited secret argument. |
| `32` | a file failed: `--in` unreadable, `--out` unwritable, or stdout could not be written (added to the other bits: a lost report on a candidate is 52). |
| `64` | bad command line. |

**Confirm every exit-20 card before use.** Up to 4 substitutions are corrected back to the original string; beyond that a correction can still succeed and land on a different, valid card, and an ms1 string carries nothing else to catch it. Confirm the corrected card against an independent record: for a seed card, the derived address or xpub against a known-good copy; for a hashlock preimage card (`ms10hash…`), its hash against the hashlock it was made for.

`ms repair` wraps `ms_codec::decode_with_correction` (ms-codec v0.2.0+)
and shares the `RepairJson` envelope schema byte-exact with the other
three CLIs per plan D27 (cross-CLI parser reuse). Single-chunk by
codex32-spec design (HRP `ms` is always single-string `BCH(93,80,8)`);
no `--hrp` flag.

Repair reports can contain both the original and the corrected secret. Keep the report as private as the backup.

`ms repair` is the per-codec sibling of toolkit's `mnemonic repair`
(see `mnemonic-toolkit/docs/manual/src/40-cli-reference/41-mnemonic.md`
`## mnemonic repair`).

## Documentation

- [SPEC](https://github.com/bg002h/mnemonic-secret/blob/master/design/SPEC_ms_cli_v0_1.md) — full CLI surface specification.
- [`ms-codec`](https://crates.io/crates/ms-codec) — the underlying library.

## License

Dual-licensed, at your option, under the MIT License or the Unlicense (SPDX `MIT OR Unlicense`).
