# FIX-cc1205-ms-shares-hashlock: uniform share filler, durable create-new `--out`, count-only drain note, bip39 zeroize

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05. Small-fix track; this document is the whole change
description, the builder writes the code. Base: `origin/master` `b64848b` (ms-codec 0.10.2, ms-cli 0.23.0).
`git diff --stat 1b36de65 b64848b -- crates/` is empty, so every line the grading cites at `1b36de65` holds here.
Toolkit manual base: mnemonic-toolkit `origin/master` `36240d65`.

Binding source: `coordinator/agent-reports/grade-codex-constellation-1205.md` (rows ms#1, ms#2, ms#3, ms low-5;
"FIX documents" item 1; rulings R7 and R11). Background: `coordinator/agent-reports/triage-codex-constellation-ms-1205.md`
(items 1, 2, 3, section 4 item 5), whose RED tests are reused here under the grading's row ids.

| item | grading id | grade | gating | status at `b64848b` |
| --- | --- | --- | --- | --- |
| ms#1 | `cc1205-ms1-share-one-bit` | C, secret | no (alpha) | open: `crates/ms-codec/src/shares.rs:152-156@b64848b` |
| ms#3 | `cc1205-ms3-hashlock-random-no-fsync` | I, funds (R7) | **yes** | open: `crates/ms-cli/src/out.rs:147-161@b64848b` |
| ms#2 | `cc1205-ms2-drain-note-echoes-words` | M, secret | no | open: `crates/ms-cli/src/passphrase_input.rs:401-415@b64848b` |
| ms low-5 | `cc1205-ms4-bip39-zeroize-feature` | M, secret | no | open: `crates/ms-cli/Cargo.toml:30@b64848b` |

## 1. Today (read and run at `b64848b`)

- **ms#1.** `encode_shares` builds each of the `k-1` random defining shares as
  `Codex32String::from_seed(HRP, k, id, idx, filler)` with `filler` = `bytes.len()` random BYTES
  (`shares.rs:152-156`). `from_seed` zero-pads the last 5-bit character (`codex32/mod.rs:397-466`), so for every
  wire length whose bit count is not a multiple of 5 the last data character of a defining share takes only
  2, 4, 8 or 16 of 32 values, and an interpolated share's last character depends on the secret's last bits.
  BIP-93 (fetched from `bitcoin/bips` master 2026-12-05, sha256 `c847c6e513b64ee6ab10975690757d64a875f77c0e75866a86b733f3985784ec`, byte-identical to the grader's
  copy) l.324: "Choose the next ceil(''bitlength / 5'') characters uniformly at random"; l.344: shares for an
  existing secret "should be generated as described in the \"fresh secret\" section"; l.35: "any number of shares
  less than the threshold leaks no information about the secret". l.217 and l.226 make the pad bits arbitrary
  for decoders, so random pad bits in a share are valid BIP-93.
  Measured (RED row R1): 72 restricted symbols = the 9 padded wire lengths (entr 16/20/28/32, mnem 16/20/24/32,
  preimage 32; entr 24 and mnem 28 are 200 and 240 bits, no pad) × K 2..9.
- **ms#3.** `write_artifact_create_new` (`out.rs:125-162`) does `create_new` + `write_all` and returns `Ok(())`;
  no `sync_all` on the file or its directory. `hashlock --random --out` calls it (`cmd/hashlock.rs:434-443`)
  before anything is printed; `split --out` calls it through `write_shares` (`cmd/split.rs:164-173`, `:202-205`)
  before the JSON, text or labels. The overwrite path `write_artifact` goes through mnemonic-io-lib 0.1.3
  `write_private`, which syncs (control row R3c passes).
- **ms#2.** `drain_note` prints a header plus one masked line per discarded line (`passphrase_input.rs:401-415`,
  `masked_preview` `:417-433`, `neutralise` `:435-480`): every BIP-39 English word is at most 8 characters, so a
  pasted one-word-per-line seed is echoed whole. The toolkit already ships the pp-s2-4 form
  (`mnemonic-toolkit crates/mnemonic-toolkit/src/passphrase_input.rs:487-497@36240d65`), and its golden
  `tests/vectors/drain_preview.json` (sha256 `fbe8ae8183568c13c1665ad29b86ac79a60fa1c1d3828b382445de03ef520d70`) is the one this repo's copy
  (`crates/ms-cli/vectors/drain_preview.json`, sha256 `b55abcb7eea4cb72f76ca680b986432e2dd686a88a9a796f3d909a85f1a4fffd`) is meant to match byte for byte.
- **ms low-5.** `crates/ms-cli/Cargo.toml:30` is `bip39 = { version = "2", features = ["all-languages"] }`; without
  the `zeroize` feature `bip39::Mnemonic` is not `ZeroizeOnDrop` (RED row R5 is a compile error).

## 2. The change (production; the builder writes it)

**C1 (ms#1, `crates/ms-codec/src/shares.rs`, the defining-share loop).** For each defining share: `nsym =
ceil(8 × bytes.len() / 5)`; `filler` stays `Zeroizing<Vec<u8>>` (the `lint_zeroize_discipline` anchor
`let mut filler: Zeroizing<Vec<u8>>` must still match) but holds `nsym` random bytes from `getrandom::fill`; each
byte's low 5 bits pick one character of `CODEX32_ALPHABET` (5 of 8 uniform bits are uniform). The share body is
`HRP`, `1`, the threshold digit, the id, the share index character, then the `nsym` characters, built in a `String`
created with exact capacity (no regrowth, so no unscrubbed freed block), and passed to
`Codex32String::from_unchecksummed_string` (which scrubs its input and appends the checksum; correct on master
since 452e4da). The secret-at-S keeps `from_seed` (its pad bits are the payload's zero pad; the recovered secret
is unchanged). Nothing else in `encode_shares` changes; no API change. Measured: 233/233 ms-codec tests pass.

**C1b (secret S-I1, review r1):** `crates/ms-codec/src/codex32/mod.rs:408` `let mut ret = String::with_capacity(hrp.len() + 6 + (data.len() * 8 + 4) / 5);`
becomes `let mut ret = String::with_capacity(hrp.len() + 7 + (data.len() * 8 + 4) / 5 + 15);` (room for the header's seventh character and the long
checksum, so the string never regrows and frees no unscrubbed copy). No public-API RED row: the capacity is private. Evidence: review r1's probe
(`assert_eq!(ret.capacity(), cap0)` after the checksum) fails 5/5 in `--test round_trip` on the old line and passes 233/233 with C1b
(/scratch/cache/rvfix-ms-b/logs/PROBE-old.log, PROBE-fix.log). The 0.7.1 backport carries C1b too (same line at tag ms-codec-v0.7.0).

**C2 (ms#3, R7, `crates/ms-cli/src/out.rs` `write_artifact_create_new`).** After `write_all`: `f.sync_all()`, then
on Unix open the parent directory (`path.parent()`, or `.` when empty) and `sync_all()` it. Any error from the
write, the file sync, the directory open or the directory sync takes the existing path: remove the file this run
created (the existing `(dev, ino)`-guarded removal) and return `write_failure(path, &e, &Before::Absent)`.
`hashlock --random --out` and `split --out` both get it (one function). Nothing is printed before this returns,
so a failure prints no digest, no share, no label and no card.
On Apple targets std's `sync_all` is `F_FULLFSYNC`; follow mnemonic-io-lib's rule (`write.rs` `sync_temp` /
`full_sync_or_plain`): when it fails with ENOTSUP (45), run plain `fsync(2)` (`libc::fsync`, ms-cli already
depends on libc) and let that result stand; apply the rule to both syncs. Not run locally (no macOS here): the
macOS leg in section 9 is the evidence; if it fails on a sync with any other errno, STOP and report.

**C3 (ms#2, `crates/ms-cli/src/passphrase_input.rs`).** `drain_note` becomes the toolkit's body verbatim: count the
lines exactly as today (strip one trailing `\n`, split on `\n`) and return
`note: discarded {n} line(s) typed after the {noun} (not run, not used; not shown)\n`. Delete `masked_preview` and
`neutralise` (no other caller; clippy `-D warnings` would flag them dead). The doc comment becomes the toolkit's
(section 3.3). The comment at `:382` becomes `// F-687d / pp-s2-4: the line count only, none of the text.`

**C4 (ms low-5).** `crates/ms-cli/Cargo.toml:30` becomes
`bip39 = { version = "2", features = ["all-languages", "zeroize"] }`; `Cargo.lock` gains one line, ` "zeroize",`,
in the `bip39` package's `dependencies` (after ` "unicode-normalization",`), produced by `cargo metadata --offline`
(measured: that is the whole lock diff).

Scratch reference (evidence only, not normative): `/scratch/cache/cc1205-ms/scratch-all-final.diff` (sha256
`1c8580945a07923cf5cddfe664694fdeb3cc57d310d7ffbef99ff8930f1e6004`; C1, C2 without the Apple rule, C3, C4, the tests). The Apple rule in C2 is not in it.

## 3. Spec and doc delta (exact)

### 3.1 `design/SPEC_ms_hashlock.md` §4.1 (grading R7 text, verbatim)

After the paragraph ending at line 364 ("is read. `encode` and `repair` keep the 2026-08-26 semantics."), insert a
blank line and this paragraph:

> **Success, and the digest, are reported only after the file and its directory are synced. A failed sync removes
> the new file and exits with the write-failure code.** (cc1205 ms#3, R7; both `hashlock --random --out` and
> `split --out`; the write-failure code is 32, `ms: cannot write the output: FILE: <error>. Nothing was written.`)

(The bold sentence pair is R7's; the parenthesis is DECIDED D3.)

### 3.2 `design/SPEC_ms_v0_2_kofn.md:54`

The line keeps its two-space list indent. Old:
> 2. `k-1` random **defining shares** at distinct non-`s` indices, each `from_seed(HRP, k, id, Fe::<idx>, csprng_bytes)` with CSPRNG payload of the **same byte length** as the secret. **RNG = `getrandom` internally** (no injected-RNG param; `mk_codec::encode` precedent).

New:
> 2. `k-1` random **defining shares** at distinct non-`s` indices, each with the same `HRP`, `k` and `id` and a payload of `ceil(8·L/5)` characters (L = the secret's wire byte length) each drawn **uniformly at random** from the 32-character alphabet (BIP-93 l.324: the last character's pad bits are random too, never zero; cc1205 ms#1), checksummed by `from_unchecksummed_string`. **RNG = `getrandom` internally** (no injected-RNG param; `mk_codec::encode` precedent).

### 3.3 `crates/ms-cli/vectors/drain_preview.json` (the drain-note row)

Replaced by a byte-identical copy of `mnemonic-toolkit/crates/mnemonic-toolkit/tests/vectors/drain_preview.json@36240d65`
(sha256 `fbe8ae8183568c13c1665ad29b86ac79a60fa1c1d3828b382445de03ef520d70`; `cmp` of the result against the toolkit
file is part of the gate). Its rule changes from the four masked-preview rules (header, `(blank)`, 8-character head
with `…` and counts, `?` for controls) to the toolkit's one rule: "One line: the count of discarded lines and the
noun; nothing of the discarded text, no masked head, no word or character counts (pp-s2-4,
architect-secret-mn-decisions-1124 T6)." Every case's `note` becomes the one count line. The `drain_note` doc
comment is the toolkit's (`passphrase_input.rs:487-491@36240d65`) with "mnemonic-secret" replaced by
"mnemonic-toolkit":

> F-687d, as changed by pp-s2-4 (architect-secret-mn-decisions-1124 T6): the one-line note for input discarded
> after a terminal prompt. It states how many lines were discarded and shows none of their text: not a masked
> head, not a word or character count. Pinned by `drain_preview.json` (the same golden mnemonic-toolkit carries).

### 3.4 Holder-visible texts

| where | old | new |
| --- | --- | --- |
| stderr, after a terminal prompt with pending input (ms#2) | `note: discarded N line(s) typed after the passphrase (not run, not used):` then one masked line per discarded line | `note: discarded N line(s) typed after the passphrase (not run, not used; not shown)` (one line; the grading's text, copied from the toolkit) |
| stderr, `hashlock --random --out F` / `split --out F` when a sync fails (ms#3) | (no failure: exit 0, digest or shares printed, F may not be durable) | `ms: cannot write the output: F: <io error>. Nothing was written.` exit 32, stdout empty, F absent (existing `write_failure` text, now also reached by a failed sync) |

No `--help`, flag or JSON field changes; mnemonic-gui's ms schema mirror is untouched.

### 3.5 `CHANGELOG.md` (this repo's PR)

At the top of CHANGELOG.md, above `## ms-cli [0.23.0] — 2026-12-02`, add `## ms-codec [Unreleased]` and under it `### Security`:

> - **`encode_shares` draws every character of a random defining share uniformly** (cc1205 ms#1; BIP-93 "Choose
>   the next ceil(bitlength / 5) characters uniformly at random"). It drew random bytes and zero-padded the last
>   character, so for every secret whose bit length is not a multiple of 5 a distributed share's last character
>   carried information about the secret's last bits (measured: one interpolated share of a 2-of-3 split of 16
>   bytes of entropy revealed the last entropy bit). Shares made before this release still combine.

Then, below that ms-codec section and still above `## ms-cli [0.23.0]`, add `## ms-cli [Unreleased]`:

> ### Changed
> - **The discarded-input note shows none of the discarded text** (cc1205 ms#2; pp-s2-4, as in mnemonic-toolkit):
>   one line, `note: discarded N line(s) typed after the passphrase (not run, not used; not shown)`. The F-687d
>   masked preview is gone; `vectors/drain_preview.json` is byte-identical with the toolkit's again.
> ### Fixed
> - **`ms hashlock --random --out FILE` and `ms split --out FILE` sync FILE and its directory before they report
>   success** (cc1205 ms#3). The digest, the shares and the labels print only after both syncs; a failed sync
>   removes FILE and exits 32 with `ms: cannot write the output: FILE: <error>. Nothing was written.`
> - **`ms split` uses the fixed ms-codec `encode_shares`** (cc1205 ms#1; see ms-codec 0.10.3).
> ### Security
> - **bip39 is built with its `zeroize` feature** (cc1205 ms low-5): a dropped `bip39::Mnemonic` scrubs its word
>   indices.

The version bumps themselves (ms-codec 0.10.3, ms-cli 0.24.0 and its `ms-codec = "=0.10.3"` pin, README status
line) are the release-prep commit's, as in 874a955, not this PR's (DECIDED D6).

## 4. Lockstep: toolkit manual `docs/manual/src/40-cli-reference/43-ms.md` (mnemonic-toolkit `36240d65`; the builder opens the tk PR)

Four edits; each old text is unique in the file (grep count 1).

- **L44** (the `--out FILE` paragraph). Old fragment: `so they refuse an existing FILE (exit 8, naming it), and a
  failed write leaves nothing at FILE.` New: `so they refuse an existing FILE (exit 8, naming it), and a failed
  write leaves nothing at FILE. They report success, and `hashlock --random` prints its digest, only after FILE
  and its directory are synced to disk; a failed sync removes FILE and exits 32.`
- **L196** (`ms derive --passphrase`). Old fragment: `and any further pasted or typed-ahead lines are discarded,
  with a masked preview of each on stderr |` New: `and any further pasted or typed-ahead lines are discarded; one
  stderr line says how many, and shows none of their text |`
- **L245** (`ms split --out`). Old fragment: `is refused with exit 8 before the secret is read |` New: `is refused with
  exit 8 before the secret is read. Success is reported only after FILE and its directory are synced to disk; a
  failed sync removes FILE and exits 32 |`
- **L424** (`ms hashlock --out`). Old: `| `--out <FILE>` | write the preimage plate string here, owner-only (`0600`);
  never suppresses stdout |` New: `| `--out <FILE>` | write the preimage plate string here, owner-only (`0600`);
  never suppresses stdout. Under `--random`, the digest is printed only after FILE and its directory are synced to
  disk; a failed sync removes FILE, prints no digest and exits 32 |`

The tk PR runs the manual's own CI (`tests/lint.sh`, every job its paths trigger). No flag is added or removed, so
`flag-coverage` is unaffected.

## 5. RED rows (run on clean `b64848b` with only the tests added; then the scratch GREEN; both measured 2026-12-05)

Environment: `C/briefs/cargo-env-standard-1124.md` (cargo 1.85.0, `. ~/bin/jobserver-env && build-at-const-path`,
`CARGO_BUILD_JOBS=6`, `TMPDIR=/scratch/cache/tmp/cc1205-ms`, `env -u DISPLAY -u WAYLAND_DISPLAY`). Logs in
`/scratch/cache/cc1205-ms/logs/` (`RED1.log`, `RED23.log`, `RED5.log`, `GREEN.log`).

**R1** `cargo nextest run --locked -p ms-codec --test cc1205_ms1_share_one_bit --no-fail-fast`
- `cc1205_ms1_share_one_bit_every_filler_symbol_takes_all_32_values`: FAIL, `72 restricted symbols:` then
  `K=2 entr 16: data symbol 27 of 28 takes 2 values`, … `K=9 entr 28: data symbol 46 of 47 takes 4 values`.
- `cc1205_ms1_share_one_bit_interpolated_share_hides_the_final_bit`: FAIL,
  `final symbol is restricted: 2 / 2 values: {'3', 'q'} / {'p', 's'}`.
- Summary `2 tests run: 0 passed, 2 failed`. GREEN (C1): both PASS.

**R2/R3** `cargo nextest run --locked -p ms-cli --test cc1205_ms3_hashlock_fsync --bin ms --no-fail-fast -E 'test(/^cc1205_ms3_/) | test(/cc1205_ms2_/)'`
- `cc1205_ms2_drain_note_echoes_words_shows_the_count_only`: FAIL, `left: "note: discarded 3 line(s) typed after the
  passphrase (not run, not used):\n  zxqvsent… (1 word, 19 chars)\n  abandon\n  ability\n"`, `right: "note:
  discarded 3 line(s) typed after the passphrase (not run, not used; not shown)\n"`.
- `cc1205_ms3_hashlock_random_no_fsync_random_out_syncs_file_and_directory`: FAIL, `the file was never fsynced: ""`.
- `cc1205_ms3_hashlock_random_no_fsync_split_out_syncs_file_and_directory`: FAIL, `the file was never fsynced: ""`.
- `cc1205_ms3_hashlock_random_no_fsync_file_sync_failure_prints_no_digest`: FAIL, `left: Some(0)` `right: Some(32)`
  (stderr shows the run succeeded and printed the digest under each kind).
- `cc1205_ms3_hashlock_random_no_fsync_dir_sync_failure_prints_no_digest`: FAIL, `left: Some(0)` `right: Some(32)`.
- `cc1205_ms3_hashlock_random_no_fsync_split_sync_failure_prints_no_share`: FAIL, `left: Some(0)` `right: Some(32)`
  (stderr `share 1 of 3:`…).
- `cc1205_ms3_hashlock_random_no_fsync_control_hex_out_syncs`: PASS (control: the shim works).
- Summary `7 tests run: 1 passed, 6 failed`. GREEN (C2, C3): all 7 PASS.

**R5** `cargo nextest run --locked -p ms-cli --test cc1205_ms4_bip39_zeroize_feature`
- does not build: `error[E0277]: the trait bound `Mnemonic: ZeroizeOnDrop` is not satisfied`. GREEN (C4): PASS.

**Scratch GREEN, whole workspace** (C1-C4 + tests + section 6 changes):
`cargo nextest run --locked --workspace --no-fail-fast` → `977 tests run: 977 passed, 21 skipped` (10 cc1205 rows
PASS); `cargo clippy --locked --workspace --all-targets -- -D warnings` exit 0; `cargo +1.95.0 fmt --all -- --check`
exit 0. Then the scratch was removed (worktree clean at `b64848b`).

Statistical rows: R1's first row samples each data position at least 1024 times per (K, length); false-failure
bound per position `32·(31/32)^1024 < 2.5e-13`, over at most 55 positions × 88 cases `< 1.3e-9`. The second row's
bound (fewer than 28 of 32 values in 600 draws) is below 1e-9. Run time 3.6 s (idle) to 21 s (loaded host).

## 6. Tests that change (the grading's floor: f687)

| test | file:line @`b64848b` | change |
| --- | --- | --- |
| `pasted_and_typed_ahead_lines_are_drained_and_shown` | `crates/ms-cli/tests/f687_passphrase_channels.rs:638-707` | the tuple's fourth field is renamed `_masked_before` (unused); the expected text becomes `"{label} {lines} line(s) typed after the passphrase (not run, not used; not shown)\n"`; add, before the "never the seed's tail" check, `assert!(!r.stderr.contains("abandon"), …)` and `assert!(!r.stderr.contains("chars)"), …)` with the comment `// pp-s2-4 (cc1205 ms#2): nothing typed is shown, not even a masked head.` (as the toolkit's `cli_f687_passphrase_channels.rs:1701-1745@36240d65`). Measured: on C3 with the old test it FAILS at `:677`. |
| `drain_note_matches_the_shared_golden` | `crates/ms-cli/src/passphrase_input.rs:692-705` | code unchanged; its data (`vectors/drain_preview.json`) is replaced (section 3.3). Measured: on C3 with the old golden it FAILS (`left: "note: discarded 2 line(s) … (not run, not used; not shown)\n"`). |
| `every_canonical_zeroize_row_has_evidence_anchor` | `crates/ms-codec/tests/lint_zeroize_discipline.rs:122` | unchanged; stays green only because C1 keeps `let mut filler: Zeroizing<Vec<u8>>`. |

New test files (appendix A, verbatim): `crates/ms-codec/tests/cc1205_ms1_share_one_bit.rs`,
`crates/ms-cli/tests/cc1205_ms3_hashlock_fsync.rs` (Linux glibc only; needs `cc`, present on ubuntu-latest),
`crates/ms-cli/tests/cc1205_ms4_bip39_zeroize_feature.rs`; one new unit test inside `mod tests` of
`crates/ms-cli/src/passphrase_input.rs`, placed first (appendix A.4). No other test changed in the scratch run.

## 7. Coverage map (sentence -> rows)

| rule | rows |
| --- | --- |
| BIP-93 l.324: each share character uniform, K 2..9, every length (grading) | R1 `…every_filler_symbol_takes_all_32_values` |
| l.35: one sub-threshold share hides the secret's last bit | R1 `…interpolated_share_hides_the_final_bit` |
| shares still combine to the secret | R1 row 1 (`combine_shares` round trip on every call) + existing `combine_*` tests |
| R7: file and directory synced before success (`hashlock --random`, `split`) | R2 `…random_out_syncs…`, `…split_out_syncs…` |
| R7: failed sync removes F, exit 32, no digest | R2 `…file_sync_failure…`, `…dir_sync_failure…`, `…split_sync_failure…` |
| shim positive control | R2 `…control_hex_out_syncs` |
| drain note: count only, none of the text | R3 `cc1205_ms2_…`, f687 (changed), golden (replaced) |
| bip39 `zeroize` feature | R5 |

## 8. Review class

`C/scripts/review-class.sh` on the scratch head: **B** (`Cargo.lock`), C (`out.rs`, `passphrase_input.rs`,
`shares.rs`), D (tests, vectors, `Cargo.toml`); it prints "s1 Opus design/threat slice with executed probes; s2
Sonnet tests-can-fail against mutation-gate survivors". Class **B** (the grading's floor), overridden upward with
the **A** lens (DECIDED D7): the drain note and the sync-failure behaviour are holder-visible, and the script's A list
holds only mr paths. So s1 is Opus executed advice + design (run every changed text and the failure rows), s2 Sonnet
tests-can-fail.

## 9. Gate (the builder; once, to a file, then grep)

Every job of `.github/workflows/rust.yml` the change triggers, locally or green on the head: `fmt` (1.95.0),
`test-ms-codec` (nextest + doc tests), `clippy-ms-codec`, `test (ubuntu-latest)`, `clippy`, `test-release-mlock-einval`, `musl-check` (x86_64 and aarch64), `miri`, `history-purge`, `g6-invariant`, `freebsd-compile-gate`;
`fuzz-smoke.yml` and `vendor-freshness.yml` if their paths fire; plus `cmp crates/ms-cli/vectors/drain_preview.json`
against the toolkit file. The macOS leg (`test-nightly`, schedule or `workflow_dispatch` with `full=true` only)
must be green on the head before merge (DECIDED D2: C2's syncs are Apple-specific code). The tk manual PR runs its
own CI.

## 10. Release and pin notes (publishing is Brian's alone; this document names, never publishes)

1. **ms-codec 0.7.1** (R11), for the toolkit's `ms-codec = "0.7"`: from tag `ms-codec-v0.7.0` (tag object
   `cf544b3c`, commit `43ca9a61`). The builder prepares branch `backport/ms-codec-0.7.1` from `43ca9a61` and pushes
   it, unmerged and untagged (DECIDED D5). Its content: C1 (with the body's capacity raised by 15, see below), the
   one-line fix below, C1b (the same `from_seed` capacity line exists at the tag), the R1 test file without the preimage case (0.7.0 has no preimage kind; appendix A.1
   with that entry removed: `/scratch/cache/cc1205-ms/tests-saved/backport-0.7.1_cc1205_ms1_share_one_bit.rs`,
   sha256 `1f2d1d36eb24d3b11d9738c4f870c97b0082d04ab88365331f16e4e8e7390ebb`), ms-codec `version = "0.7.1"`, ms-cli's pin `=0.7.0` -> `=0.7.1` in that tree only (ms-cli
   is not released from it), the lock, and a `## ms-codec [0.7.1]` CHANGELOG entry with section 3.5's ms-codec text.
   **Measured on a scratch tree at `43ca9a61`:** C1 alone makes 15 tests fail with `InvalidChecksum`, because
   0.7.0's public `from_unchecksummed_string` (`codex32/mod.rs:171-195@43ca9a61`) omits
   `checksum.input_own_target()` (master fixed it in 452e4da, bh-ms-I2/I3, first in ms-codec 0.10.2). With that one
   line added after `checksum.input_data_str(real_string)?;`: `164 tests run: 163 passed, 1 failed`; the one
   failure, `parity_smoke_ms_against_toolkit_v0_22_1`, fails identically on the bare tag (it runs the installed
   `~/.cargo/bin/mnemonic`, which now exits 20 for an unverified repair): environmental, not this change. RED there:
   R1 FAILS with `64 restricted symbols` (8 padded lengths × 8 K). In 0.7.0 that ctor calls `reserve_exact(13 or
   15)` on its input, so the backport's body capacity is `HRP.len() + 7 + nsym + 15` to keep the share body from
   being reallocated unscrubbed. Scratch diff: `/scratch/cache/cc1205-ms/backport-0.7.1-shares.diff` (sha256
   `ef8d01540b5926a5e9895e19bc0bd001a1ce549346cb6333a17712c0b442e0e0`). Brian tags `ms-codec-v0.7.1` and publishes; then the toolkit's FIX_cc1205_tk_outputs_restore
   stage B runs `cargo update -p ms-codec`.
2. **ms-codec 0.10.3 and ms-cli 0.24.0** from master after this PR merges (release-prep commit; DECIDED D6). Brian
   publishes.

## 11. DECIDED (each one line of reason)

- **D1** Test function names carry the grading ids: `cc1205_ms1_share_one_bit_*`, `cc1205_ms3_hashlock_random_no_fsync_*`
  (the table id; R7's prose says `cc1205-ms3-hashlock-no-fsync`), `cc1205_ms2_drain_note_echoes_words_*`,
  `cc1205_ms4_bip39_zeroize_feature_*`. Reason: TRACE rows are the grading's ids.
- **D2** C2 applies mnemonic-io-lib's Apple ENOTSUP rule to both syncs, and the macOS leg gates the merge. Reason:
  family precedent for the same syscall; without it every `--out` on an SMB volume on macOS would now fail.
- **D3** The R7 paragraph gets a parenthesis naming both verbs, exit 32 and the existing failure line. Reason: R7
  says "the write-failure code"; the spec should state the number the holder sees.
- **D4** A directory that cannot be opened for reading (mode `-wx`) or whose filesystem refuses a directory sync now
  makes `hashlock --random --out` and `split --out` fail closed (exit 32, file removed), unlike mnemonic-io-lib, which
  ignores a directory-sync error. Reason: R7 says "any failure"; failing closed loses no preimage.
- **D5** The builder prepares the 0.7.1 backport branch; Brian tags and publishes. Reason: the commit needs the
  build gate; publishing stays Brian's.
- **D6** Versions: ms-codec 0.10.3 (no API change), ms-cli 0.24.0 (printed-text change; precedent: F-687d took
  0.20.0), bumped in release prep, not in this PR. Reason: repo precedent (874a955). Release prep renames them `## ms-codec [0.10.3] — <date>` and `## ms-cli [0.24.0] — <date>`, as f998b7c and 874a955 did.
- **D7** Review class B with the A lens. Reason: section 8.
- **D8** 0.7.1 also carries the one-line `input_own_target` fix in `from_unchecksummed_string`. Reason: without it
  the shares fix produces invalid shares (measured); it is the smallest change that makes the R11 fix work, and no
  consumer of 0.7 calls that ctor (grep of mnemonic-toolkit, mnemonic-engrave, mnemonic-refugium: none). 0.7.1 also
  carries C1b (review r1, secret S-I1): every ms1 encode through 0.7 reaches the same under-sized `from_seed` buffer.
- **D9** Manual wording of the four 43-ms.md edits (section 4); the CHANGELOG texts (section 3.5); the
  SPEC_ms_v0_2_kofn sentence (section 3.2). Reason: new wording beyond the grading's texts; listed as W rows below.

## 12. Proposed `design/WORDING_REVIEW.md` rows (mnemonic-refugium; listed, not committed)

### FIX cc1205 ms shares/hashlock (4 wordings, CC1205MS-W1..W4; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-12-05)

- **CC1205MS-W1** (toolkit manual 43-ms.md `--out FILE` paragraph; source: coordinator/agent-reports/grade-codex-constellation-1205.md R7, mnemonic-secret design/FIX_cc1205_ms_shares_hashlock.md section 4; status: PROPOSED): > They report success, and `hashlock --random` prints its digest, only after FILE and its directory are synced to disk; a failed sync removes FILE and exits 32.
- **CC1205MS-W2** (43-ms.md `ms derive --passphrase` row; source: grading ms#2, pp-s2-4; same FIX; status: PROPOSED): > and any further pasted or typed-ahead lines are discarded; one stderr line says how many, and shows none of their text
- **CC1205MS-W3** (43-ms.md `ms split --out` row; R7; same FIX; status: PROPOSED): > Success is reported only after FILE and its directory are synced to disk; a failed sync removes FILE and exits 32
- **CC1205MS-W4** (43-ms.md `ms hashlock --out` row; R7; same FIX; status: PROPOSED): > Under `--random`, the digest is printed only after FILE and its directory are synced to disk; a failed sync removes FILE, prints no digest and exits 32

## 13. Proposed FOLLOWUPS lines

None. (The grading's ms lines are being direct-pushed by the coordinator; this change closes no `owed-to-build` line.)

## Appendix A. New tests (verbatim, `cargo +1.95.0 fmt` clean)

### A.1 `crates/ms-codec/tests/cc1205_ms1_share_one_bit.rs`

```rust
//! cc1205 ms#1 (cc1205-ms1-share-one-bit): BIP-93 l.324 draws each of the
//! ceil(bitlength / 5) data characters of a random share "uniformly at
//! random". A share whose final symbol keeps zero pad bits lets a
//! sub-threshold set of shares learn bits of the secret (BIP-93 l.35).
//! Public API only. Statistical rows with a stated false-failure bound.
use ms_codec::{combine_shares, encode_shares, Payload, Tag, Threshold};
use std::collections::BTreeSet;

/// ms1 + threshold + 4-char id + share index.
const HEADER: usize = 9;
/// Short codex32 checksum (every ms payload here is under 81 characters).
const CHECKSUM: usize = 13;

/// Every payload kind and length `encode_shares` accepts: entr 16/20/24/28/32
/// (wire 17..33 bytes), mnem the same entropy lengths (wire 18..34), and the
/// 32-byte hashlock preimage (wire 33).
fn every_secret() -> Vec<(String, Tag, Payload)> {
    let mut v = Vec::new();
    for len in [16usize, 20, 24, 28, 32] {
        v.push((
            format!("entr {len}"),
            Tag::ENTR,
            Payload::Entr(vec![0xa5; len]),
        ));
        v.push((
            format!("mnem {len}"),
            Tag::ENTR,
            Payload::Mnem {
                language: 0,
                entropy: vec![0x5a; len],
            },
        ));
    }
    v.push((
        "preimage 32".to_string(),
        Tag::HASH,
        Payload::Preimage(zeroize::Zeroizing::new([0x3c; 32])),
    ));
    v
}

fn data_symbols(share: &str) -> Vec<char> {
    let c: Vec<char> = share.chars().collect();
    c[HEADER..c.len() - CHECKSUM].to_vec()
}

/// For every K in 2..=9 and every secret length, each data symbol of the
/// k-1 random defining shares takes all 32 values. Samples per position:
/// 1024 * (K-1) >= 1024. False-failure bound: per position
/// 32 * (31/32)^1024 < 2.5e-13; at most 55 positions x 88 cases: < 1.3e-9.
#[test]
fn cc1205_ms1_share_one_bit_every_filler_symbol_takes_all_32_values() {
    let mut failures = Vec::new();
    for k in 2u8..=9 {
        for (name, tag, secret) in every_secret() {
            let mut seen: Vec<BTreeSet<char>> = Vec::new();
            for _ in 0..1024 {
                let shares =
                    encode_shares(tag, Threshold::new(k).unwrap(), k as usize, &secret).unwrap();
                // The k-1 defining shares come first (shares.rs step 3); with
                // n = k the last share is the one interpolated share.
                for share in &shares[..k as usize - 1] {
                    let d = data_symbols(share);
                    if seen.is_empty() {
                        seen = vec![BTreeSet::new(); d.len()];
                    }
                    for (i, c) in d.into_iter().enumerate() {
                        seen[i].insert(c);
                    }
                }
                let (_, back) = combine_shares(&shares).unwrap();
                assert_eq!(back, secret, "K={k} {name}: round trip");
            }
            for (i, s) in seen.iter().enumerate() {
                if s.len() != 32 {
                    failures.push(format!(
                        "K={k} {name}: data symbol {i} of {} takes {} values",
                        seen.len(),
                        s.len()
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} restricted symbols:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn interpolated_final_symbols(last_byte: u8) -> BTreeSet<char> {
    let mut e = vec![0u8; 16];
    e[15] = last_byte;
    let mut set = BTreeSet::new();
    for _ in 0..600 {
        let shares = encode_shares(
            Tag::ENTR,
            Threshold::new(2).unwrap(),
            3,
            &Payload::Entr(e.clone()),
        )
        .unwrap();
        // shares[0] is the random defining share; shares[1] is interpolated.
        set.insert(*data_symbols(&shares[1]).last().unwrap());
    }
    set
}

/// The triage's row (K=2, 128-bit entropy): ONE interpolated share's final
/// symbol must not separate two secrets that differ only in the last bit.
/// False-failure bound: P(fewer than 28 of 32 values in 600 draws) < 1e-9.
#[test]
fn cc1205_ms1_share_one_bit_interpolated_share_hides_the_final_bit() {
    let a = interpolated_final_symbols(0x00);
    let b = interpolated_final_symbols(0x01);
    assert!(
        a.len() >= 28 && b.len() >= 28,
        "final symbol is restricted: {} / {} values: {a:?} / {b:?}",
        a.len(),
        b.len()
    );
    assert!(
        !a.is_disjoint(&b),
        "the final symbol separates the two secrets"
    );
}
```

### A.2 `crates/ms-cli/tests/cc1205_ms3_hashlock_fsync.rs`

```rust
//! cc1205 ms#3 (cc1205-ms3-hashlock-random-no-fsync; grading R7): the
//! create-new `--out` writer (`hashlock --random --out F`, `split --out F`)
//! reports success, and prints the digest, only after F and its directory are
//! synced; a failed sync removes F and exits with the write-failure code (32).
//! Public CLI. An LD_PRELOAD shim (built with `cc`) logs the target of every
//! fsync/fdatasync and, under FSYNC_FAIL, makes fsync return EIO: `all` fails
//! every fsync, `dir` only an fsync of a directory. Linux with glibc only (a static musl binary ignores LD_PRELOAD).
#![cfg(all(target_os = "linux", target_env = "gnu"))]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SHIM: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static void note(int fd, const char *what) {
  char l[64], t[4096]; snprintf(l, sizeof l, "/proc/self/fd/%d", fd);
  ssize_t n = readlink(l, t, sizeof t - 1); if (n < 0) return; t[n] = 0;
  const char *log = getenv("FSYNC_LOG"); if (!log) return;
  FILE *f = fopen(log, "a"); if (!f) return; fprintf(f, "%s %s\n", what, t); fclose(f);
}
static int fail(int fd) {
  const char *m = getenv("FSYNC_FAIL"); if (!m) return 0;
  if (strcmp(m, "all") == 0) return 1;
  struct stat st;
  return strcmp(m, "dir") == 0 && fstat(fd, &st) == 0 && S_ISDIR(st.st_mode);
}
int fsync(int fd) {
  static int (*r)(int); if (!r) r = dlsym(RTLD_NEXT, "fsync");
  note(fd, "fsync"); if (fail(fd)) { errno = EIO; return -1; } return r(fd);
}
int fdatasync(int fd) {
  static int (*r)(int); if (!r) r = dlsym(RTLD_NEXT, "fdatasync");
  note(fd, "fdatasync"); if (fail(fd)) { errno = EIO; return -1; } return r(fd);
}
"#;

const HEX32: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\n";
const HEX16: &str = "00000000000000000000000000000000\n";

struct Run {
    out: Output,
    log: String,
    dir: PathBuf,
    file: PathBuf,
    _tmp: tempfile::TempDir,
}

/// Runs `ms <args> <outdir>/<name>` under the shim, `stdin` on fd 0.
fn run(args: &[&str], name: &str, stdin: &str, fail: Option<&str>) -> Run {
    let tmp = tempfile::tempdir().unwrap();
    let c = tmp.path().join("shim.c");
    std::fs::write(&c, SHIM).unwrap();
    let so = tmp.path().join("shim.so");
    let st = Command::new("cc")
        .args(["-shared", "-fPIC", "-o"])
        .arg(&so)
        .arg(&c)
        .arg("-ldl")
        .status()
        .unwrap();
    assert!(st.success(), "cc failed");
    let log = tmp.path().join("log");
    let dir = tmp.path().join("outdir");
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join(name);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ms"));
    cmd.args(args)
        .arg(&file)
        .env("LD_PRELOAD", &so)
        .env("FSYNC_LOG", &log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(m) = fail {
        cmd.env("FSYNC_FAIL", m);
    }
    let mut ch = cmd.spawn().unwrap();
    ch.stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = ch.wait_with_output().unwrap();
    let log = std::fs::read_to_string(&log).unwrap_or_default();
    Run {
        out,
        log,
        dir,
        file,
        _tmp: tmp,
    }
}

fn synced(log: &str, p: &Path) -> bool {
    let p = p.to_string_lossy();
    log.lines()
        .any(|l| l.split_once(' ').is_some_and(|(_, t)| t == p))
}

fn assert_synced(r: &Run) {
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(0), "{err}");
    assert!(
        synced(&r.log, &r.file),
        "the file was never fsynced: {:?}",
        r.log
    );
    assert!(
        synced(&r.log, &r.dir),
        "the directory was never fsynced: {:?}",
        r.log
    );
}

/// Exit 32, the exact failure line, nothing on stdout, no file left.
fn assert_failed_closed(r: &Run) {
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(32), "stderr: {err}");
    assert_eq!(
        err,
        format!(
            "ms: cannot write the output: {}: Input/output error (os error 5). Nothing was written.\n",
            r.file.display()
        )
    );
    assert!(
        r.out.stdout.is_empty(),
        "stdout: {:?}",
        String::from_utf8_lossy(&r.out.stdout)
    );
    assert!(
        std::fs::symlink_metadata(&r.file).is_err(),
        "the file was left behind"
    );
}

const HASHLOCK_RANDOM: &[&str] = &["hashlock", "--random", "--no-engraving-card", "--out"];
const SPLIT: &[&str] = &["split", "--hex", "-", "-k", "2", "-n", "3", "--out"];

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_random_out_syncs_file_and_directory() {
    assert_synced(&run(HASHLOCK_RANDOM, "preimage.ms1", "", None));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_split_out_syncs_file_and_directory() {
    assert_synced(&run(SPLIT, "shares.txt", HEX16, None));
}

/// Control: the overwrite path (`--hex`, write_artifact -> mnemonic-io-lib)
/// already syncs, so the shim sees fsyncs.
#[test]
fn cc1205_ms3_hashlock_random_no_fsync_control_hex_out_syncs() {
    let r = run(
        &["hashlock", "--hex", "-", "--no-engraving-card", "--out"],
        "preimage.ms1",
        HEX32,
        None,
    );
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(0), "{err}");
    assert!(!r.log.is_empty(), "the shim saw no fsync");
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_file_sync_failure_prints_no_digest() {
    assert_failed_closed(&run(HASHLOCK_RANDOM, "preimage.ms1", "", Some("all")));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_dir_sync_failure_prints_no_digest() {
    assert_failed_closed(&run(HASHLOCK_RANDOM, "preimage.ms1", "", Some("dir")));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_split_sync_failure_prints_no_share() {
    assert_failed_closed(&run(SPLIT, "shares.txt", HEX16, Some("all")));
}
```

### A.3 `crates/ms-cli/tests/cc1205_ms4_bip39_zeroize_feature.rs`

```rust
//! cc1205 ms low-5 (cc1205-ms4-bip39-zeroize-feature): ms-cli builds bip39
//! with its `zeroize` feature, so a dropped `Mnemonic` scrubs its word indices.
//! Compile-time row: without the feature this file does not build.

fn needs_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}

#[test]
fn cc1205_ms4_bip39_zeroize_feature_mnemonic_is_zeroize_on_drop() {
    needs_zeroize_on_drop::<bip39::Mnemonic>();
}
```

### A.4 first test inside `mod tests` of `crates/ms-cli/src/passphrase_input.rs`

```rust
    /// cc1205 ms#2 (cc1205-ms2-drain-note-echoes-words): the note carries the
    /// line count and none of the discarded text (pp-s2-4).
    #[test]
    fn cc1205_ms2_drain_note_echoes_words_shows_the_count_only() {
        let note = super::drain_note("passphrase", b"zxqvsentinelwordone\nabandon\nability\n");
        assert_eq!(
            note,
            "note: discarded 3 line(s) typed after the passphrase (not run, not used; not shown)\n"
        );
    }
```
