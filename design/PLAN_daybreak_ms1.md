# PLAN: Daybreak ms-1 (MS-01..MS-18), slim plan, 2026-12-14

**Author:** Claude Sonnet 5.5 (`claude-sonnet-5-5`). **Spec:** `design/SPEC_daybreak_ms1.md` (GREEN after review round 3, c741fb0).
**Base (code):** `origin/master` 976f54b73d96b176d3bb40a17f38129275bb8a43; the spec PR changes no code, so the spec branch's code is the base.
**Versions:** ms-codec 0.10.3 -> 0.11.0, ms-cli 0.24.0 -> 0.25.0 (phase P8 names the bumps; nothing is tagged by the build).
**Companion files:** `design/PLAN_daybreak_ms1-coverage.tsv` (every normative sentence of spec sections 1-6 and 12 -> a row),
`scripts/plan-gate-daybreak-ms1.sh` (the gate; section "Gate" says what it does not cover).

Not this plan's: section 9 (tk-R, mnemonic-toolkit), section 10 (gui-R, mnemonic-gui), section 11 (records, direct-pushed after merge),
the engrave and refugium caller PRs of section 1.5 (me-1, mr-1). Owners: tk-R / gui-R / coordinator.

**TRACE rows: the Rule cell and its plan legs are binding.** A plan leg is a case the spec already decides on the sentence a TRACE row
quotes that the row's Rule cell does not pin; it is written after "plan leg:" with its fixture, command, decisive expected output, its
state at the RED, and the mutant it catches. The RED commit that writes or changes the row's test appends the leg to the row's TRACE
Rule cell in `design/SPEC_daybreak_ms1.md` section 7 (Quote cell unchanged). A plan row covers a sentence no TRACE row quotes.

## Conventions

- Rule for every phase: one RED commit (tests only; rewrites of the tests-that-change of the phase included; the RED commit is
  seen failing for the printed reason, or "passes on base" is stated for a guard row), then one GREEN commit (code, the suite green).
  A phase does not start until the previous GREEN commit passes `cargo nextest run --locked --workspace`.
- Compile-RED. A RED test that names an API the GREEN adds (P1: `into_entropy`, `into_preimage`, `LockedInput`; P2: `NoCardLength`, `encode_shares_with`) does not compile on base, and one test target that does not compile stops nextest from running any test of the workspace. So every RED command selects its targets (`-p <crate> --test <file>` for a tests/ file, `-p <crate> --lib` or `-p ms-cli --bin ms` for unit tests), as printed below, and the RED of a target holding such a test is its compile error (named in the row). A row whose own assertion compiles but shares a target with such a test (P1-01 with P1-02; P2-02, P2-12 with P2-18; P2-11 with the `error.rs` `NoCardLength` row) is shown failing for its stated reason once by hand, like a guard: in a scratch copy of the RED commit put the non-compiling tests under `#[cfg(any())]`, run the row's command, and paste the FAIL line in the build report. A command that mixes two crates is printed as one line per crate (P1-C1a/C1b/C2, P2-C1/C2, P2-D1/D2, P2-E1/E2, P4-B1/B2, P5-B1/B2), so that one crate's compile error does not stop the other crate's rows.
- Commands: `cargo nextest run --locked`, never `--release`. A test filter is a nextest `-E` expression;
  `binary_id(ms-cli::NAME)` is `crates/ms-cli/tests/NAME.rs`, `binary_id(ms-codec::NAME)` is `crates/ms-codec/tests/NAME.rs`,
  `binary_id(ms-cli::bin/ms)` is a unit test in `crates/ms-cli/src`, `binary_id(ms-codec)` is a unit test in `crates/ms-codec/src`.
- New test files: D = `crates/ms-cli/tests/daybreak.rs`, O = `crates/ms-cli/tests/decode_combine_out.rs`, K = `crates/ms-codec/tests/daybreak.rs`
  (spec section 7). A new test file is "RED by absence": the printed command matches no test on base: exit 4 (`error: no tests to run`) when its filter names a binary
  that exists, exit 94 (`error: operator didn't match any binary IDs`) when its filter names a binary that does not exist yet (the table at the end lists which).
- Fixtures: `<C>`, `<PH>`, `<JA>`, `<PL>` are the spec's. Test material goes in through stdin or `--in FILE` (the argv guard refuses a
  phrase or hex on argv); `tests/support/mod.rs` rewrites a `--phrase` invocation onto `-`, and a test whose subject is argv uses the override.
- "Base sees" is what the base binary printed for the row's command (checked by the gate stage `probes`).
- A guard row passes on base. It is written in the phase's RED commit anyway (it fails only against the named wrong implementation) and is
  marked GUARD. Each guard's mutant is applied by hand in a scratch copy once and the failure line is pasted in the build report.

## Phase list

| phase | scope | spec | TRACE rows | tags |
|---|---|---|---|---|
| P1 | owned secret buffers: redacted Debug, payload wiping, input pins | MS-04, MS-05, MS-06 (1.4-1.6) | T29, T30, T31 | none |
| P2 | codec errors: combine HRP, long HRP, mixed case, uncorrectable text, RNG, wrong-length text | MS-12, 13, 14, 15, 18 (1.12-1.15, 1.18) | T36-T39, T47, T65, T70-T72, T74 | none |
| P3 | printed texts: advisory, derive hint, language_defaulted, verify, passphrase note, split help, exit-status, checksum text | MS-01 DP1, MS-02, 07, 08, 10, 17, 1.19 | T01, T27, T32, T33, T35, T46, T48, T62-T64, T68, T69, T73, T75 | none |
| P4 | repair: advice per kind and `?` erasures | MS-09, MS-16 (1.9, 1.16) | T34, T40-T45, T66 | none |
| P5 | `--out FILE` on encode, split, repair, hashlock: BRIAN-1, DP2, DP3, Q2, `--replace` | MS-01 (1.1) | T02-T11, T49, T51, T52, T58-T61, T67 | none |
| P6 | `decode --out` and `combine --out` (DP5, BRIAN-4); gui schema 77 | MS-01 DP5 | T12-T26, T50, T53-T57 (and the T59, T67 extensions) | none |
| P7 | docs: ms-cli README, root README, ms-codec README, encode help, CLAUDE.md hazards | MS-03, MS-11, DP4 | T28 | none |
| P8 | version bumps, changelogs, whole-repo gate | MS-13 (spec 3 rows 13) | none | ms-codec 0.11.0, ms-cli 0.25.0 (named, not tagged) |

Order is the spec's section 8 suggestion, with MS-16 moved after the text phase (P4) so that every `?` row has its CLI text in one phase,
and the codec's `?` support lands with the CLI rows that exercise it (otherwise ms 0.24's `repair` would start filling `?` before its
UNVERIFIED advice exists).

---

## P1. Owned secret buffers (MS-04, MS-05, MS-06)

RED rows (all in a file that does not exist on base unless said):

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P1-01 | T29 | crates/ms-codec/tests/daybreak.rs | private_types_have_structural_debug_only | 0 | keeps `derive(Debug)` on `Payload` (prints `Entr([170, 170, ...])`), or redacts only Entr, or prints the length | absent; once written, base prints `Entr([170, 170, ...` for the Entr value and fails the `Payload { kind: Entr, bytes: "[REDACTED]" }` equality |
| P1-02 | T30 | crates/ms-codec/tests/daybreak.rs | transferring_mnemonic_entropy_preserves_the_wiping_allocation | 0 | `into_entropy` returns the bytes only (the patch's shape; drops the language byte), or copies the buffer (pointer changes), or `Some((bytes, Some(0)))` for Entr | absent; once written: E0599 `no method named into_entropy`/`into_preimage` on `Payload`, and no `ZeroizeOnDrop` impl |
| P1-03 | T31 | crates/ms-cli/src/parse.rs | normalized_buffers_own_their_page_guards_until_scrubbed | 0 | pins dropped before the scrub (field order), or the pin covers the pre-normalization allocation, or the pin is released at the end of `read_stdin` as at base | zero-match filter on base; once written: E0432/E0599 for `LockedInput` |
| P1-04 | plan | crates/ms-cli/src/parse.rs | read_stdin_strips_one_trailing_newline | 0 | strips all trailing newlines, or none, or strips `\r` alone, or the caller in passphrase_input.rs keeps its own strip as well (a passphrase `x\n\n` becomes `x`) | zero-match filter on base; once written: E0425 for `read_stdin_from` |

- Plan leg of T29 (row P1-01): the Mnem and Preimage values print `Payload { kind: Mnem, bytes: "[REDACTED]" }` and
  `Payload { kind: Preimage, bytes: "[REDACTED]" }`; the codex32 `Parts` Debug (`{:?}` and `{:#?}`) contains `data: "[REDACTED]"` and does not contain
  the data part's characters of the card it was parsed from. State at RED: fails on base (derive prints the bytes). Mutant: a Debug that redacts Entr only.
- Plan leg of T31 (row P1-03), `#[cfg(target_os = "linux")]`: under `#[cfg(test)]` `InputStorage::scrub_in_place` stores the `VmLck:` kB of `/proc/self/status` in a static `LOCKED_KB_AT_SCRUB` (initial `usize::MAX`). The test builds `LockedInput::new(Zeroizing::new(..))`, asserts its pin has `page_count > 0` (else it is skipped with a printed reason), reads `locked` = VmLck (> 0), DROPS the value (it never calls the scrub itself), and asserts `LOCKED_KB_AT_SCRUB == locked` and VmLck afterwards < `locked`. Nothing is added to `src/mlock.rs`. State at RED: E0432 (`LockedInput`). Mutant: no explicit `Drop` (the `pins` field drops first), or a `Drop` that clears `pins` before the scrub: the first assertion fails.
- Row P1-04 sentence: spec 1.6 "`read_stdin` strips one trailing newline" (input `a\n\n` gives `a\n`; `a\n` gives `a`; `a` gives `a`).

RED commands (run on base):
- CMD P1-A [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test daybreak -E 'binary_id(ms-codec::daybreak)'`
- CMD P1-B [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --bin ms -E 'binary_id(ms-cli::bin/ms) & (test(normalized_buffers_own_their_page_guards_until_scrubbed) | test(read_stdin_strips_one_trailing_newline))'`
- CMD P1-C1a [n=4]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test bip39_integration --test bip93_cross_format -E 'binary_id(ms-codec::bip39_integration) | binary_id(ms-codec::bip93_cross_format) & test(=bip93_vector_4_payload_round_trips_as_ms_codec_entr)'` (the three `into_entropy` round trips and the BIP-93 vector; once rewritten each target is compile-RED)
- CMD P1-C1b [n=1]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test lint_zeroize_discipline -E 'binary_id(ms-codec::lint_zeroize_discipline) & test(=every_canonical_zeroize_row_has_evidence_anchor)'` (the evidence-anchor lint; fails once the RED commit rewrites its evidence string, its own target compiles)
- CMD P1-C2 [n=2]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test lint_zeroize_discipline --test hashlock_other_verbs -E 'binary_id(ms-cli::lint_zeroize_discipline) & test(=every_canonical_zeroize_row_has_evidence_anchor) | binary_id(ms-cli::hashlock_other_verbs) & test(=unreachable_catch_all_count_is_pinned)'` (existing ms-cli tests rewritten in this RED commit: the evidence-anchor lint and the catch-all count pin, which falls from 4 to 3)

Tests that change here: `ms-codec/tests/bip39_integration.rs` (3 tests), `bip93_cross_format.rs::bip93_vector_4_payload_round_trips_as_ms_codec_entr`
(the `into_entropy` tuple), both `lint_zeroize_discipline.rs` (`ZEROIZE_ROWS`: the Payload row's evidence is the enum-level `zeroize::ZeroizeOnDrop` derive),
`ms-cli/tests/hashlock_other_verbs.rs::unreachable_catch_all_count_is_pinned` (the new pin is the count that remains once `decode.rs` and `payload_lang.rs`
use `into_entropy`: the patch leaves 3). The ms-cli migrations of `cmd/decode.rs`, `cmd/hashlock.rs`, `cmd/payload_lang.rs` ride the GREEN commit because
`ZeroizeOnDrop` on `Payload` makes every by-value match an E0509 in the same workspace; the GREEN commit also rewrites the parse.rs read-scope
comment ("SPEC §2 row 5") to the new lifetime (spec 1.6) and updates `design/SPEC_wave2_secret_hygiene_ms.md` only if the build is told to (not in this plan).

GREEN: `Payload` derives `zeroize::ZeroizeOnDrop`; redacted `Debug` on `Payload` and codex32 `Parts`; `into_entropy` and `into_preimage`; `LockedInput`; `read_stdin_passphrase`'s non-terminal branch returns the `read_stdin()` value without a second `strip_one_newline`, the terminal branch keeps it
(scrub, then unlock via the `pins` field, then free); `read_stdin` strips one newline; ms-cli callers migrated. Phase gate: `cargo nextest run --locked --workspace`
and `cargo test -p ms-codec --doc`.

## P2. Codec errors (MS-12, MS-13, MS-14, MS-15, MS-18, and the wrong-length text)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P2-01 | T36 | crates/ms-cli/tests/bughunt_t.rs | bughunt_ms_t3_combine_accepts_non_ms_hrp | 1 | HRP checked after interpolation, or only in the CLI, or the per-share notes dropped | `--run-ignored only`: FAIL at bughunt_t.rs:126 (base recovers, rc 0) |
| P2-02 | T36 leg | crates/ms-codec/tests/daybreak.rs | combine_shares_names_a_non_ms_hrp | 0 | the check in the CLI only (codec still interpolates) | absent; on base `combine_shares` returns the recovered payload |
| P2-03 | T37 | crates/ms-codec/tests/bughunt.rs | bughunt_ms_06_long_hrp_short_data_panics | 1 | catch_unwind around the parse, or an error carrying the whole string length 54 | `--run-ignored only`: FAIL, panicked at codex32/mod.rs:337:24 (twice) |
| P2-04 | T37 | crates/ms-cli/tests/daybreak.rs | inspect_long_hrp_short_data_is_exit_2 | 0 | maps the panic to exit 2; text says 54 instead of 13 | absent; base `ms inspect -` of the string: rc 101 |
| P2-05 | T65 | crates/ms-cli/tests/daybreak.rs | combine_long_hrp_short_data_is_exit_2 | 0 | same | absent; base `ms combine -`: rc 101 |
| P2-06 | T38 | crates/ms-codec/tests/bughunt.rs | bughunt_ms_x1_mixed_case_correction | 1 | lower-cases the input before correcting, or checks case only on a clean string | `--run-ignored only`: FAIL at bughunt.rs:199 |
| P2-07 | T38 | crates/ms-cli/tests/daybreak.rs | repair_refuses_mixed_case | 0 | corrects and prints (base rc 20); names the first upper-case letter instead of the first character differing from the first cased character | absent; base: rc 20, corrected string on stdout |
| P2-08 | T39 | crates/ms-cli/tests/bughunt.rs | bughunt_ms_08_cli_repair_message_claims_more_than_8 | 1 | keeps "more than 8"; text without the `?` clause | `--run-ignored only`: FAIL at bughunt.rs:330 |
| P2-09 | T39 | crates/ms-codec/tests/bughunt.rs | bughunt_ms_08_too_many_errors_bound_is_8 | 1 | same, in the codec Display | `--run-ignored only`: FAIL at bughunt.rs:155 (message contains "more than 8") |
| P2-10 | T47 | crates/ms-codec/src/shares.rs | failure_of_identifier_or_any_defining_share_is_an_error | 0 | maps only the identifier draw (the defining-share draws still panic), or maps any failure to another variant | zero-match filter on base; once written: the seam does not exist (E0425) |
| P2-11 | plan | crates/ms-cli/src/error.rs | randomness_unavailable_names_no_result_and_exits_32 | 0 | keeps the base sentence (`... no preimage was produced`), or exit 101 | zero-match filter; once written: base message is `the OS random source is unavailable; no preimage was produced` |
| P2-12 | plan | crates/ms-codec/tests/daybreak.rs | randomness_unavailable_display_is_the_shared_sentence | 0 | codec Display left at the base sentence | absent; base Display `the OS random source is unavailable; no preimage was produced` |
| P2-13 | T70 | crates/ms-cli/tests/daybreak.rs | repair_names_a_wrong_length | 0 | asks the length before correcting; counts bytes of a different string; JSON kind `TooManyErrors` | absent; base `ms repair --ms1 -` of the 51-character string: rc 2, `error: more than 8 errors; uncorrectable` |
| P2-14 | T71 | crates/ms-cli/tests/daybreak.rs | repair_wrong_length_lists_the_kinds_lengths | 0 | one fixed list for every kind, or the list of a hash card for a seed card | absent; base prints the uncorrectable text for both fixtures (rc 2) |
| P2-15 | T72 GUARD | crates/ms-cli/tests/daybreak.rs | prefix_substitution_on_a_mnem_card_still_repairs | 0 | asks the length first, so a prefix substitution that makes a right length look wrong stops repairing | passes on base (rc 20, last stdout line `<JA>`); the mutant is "length check before correction" |
| P2-16 | T74 GUARD (owed `ms-combine-note-nocardlength`) | crates/ms-cli/tests/daybreak.rs | combine_note_for_a_wrong_length_share | 0 | `note_failing_checksums` has no `NoCardLength` arm, so the note reads `is not an ms1 share string` | passes on base (the `TooManyErrors` arm prints the note); fails against base plus the codec change without the arm (shown by hand, see build report) |
| P2-17 | owed `ms1-w4-share-and-prefix-text-decided` (leg of T71) | crates/ms-cli/tests/daybreak.rs | repair_share_length_text_follows_the_list_it_reads | 0 | the 1.15 sentence read as "a share always keeps the 1.15 text" (a 49-character share would print it) | absent; base prints the uncorrectable text for both fixtures |
| P2-18 | T70 leg (codec) | crates/ms-codec/tests/daybreak.rs | correct_checksum_names_no_card_length | 0 | `TooManyErrors` kept; `allowed` list by the wrong prefix byte | absent; base `correct_checksum` returns `TooManyErrors { bound: 8 }` |

Plan legs, owed rows and the named RED rows:
- Owed `ms1-w4-share-and-prefix-text-decided` (row P2-17, a leg of T71; sentence "a share of any other length gets the text above with the ten lengths"):
  fixture 1 is the 50-character share `ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm` with its last character removed (49): `ms repair --ms1 -` gives
  rc 2, stdout empty, stderr == `error: 49 characters is not a length this card can have (50, 51, 56, 58, 62, 64, 69, 70, 75 or 77): a character is extra or missing (look for a correction mark)` + `\n`.
  Fixture 2 is the same share with one `q` appended (51): rc 2, stderr == the 1.15 text `error: uncorrectable: repair fixes up to 4 changed characters, or up to 8 characters marked '?' at known positions, not both` + `\n`.
  State at RED: base prints `error: more than 8 errors; uncorrectable` for both, so fixture 1 fails on the text and fixture 2 fails on the text. Mutant: the share kept on the 1.15 text at 49.
  Fixtures were checked on base to be uncorrectable (gate stage `probes`: rc 2 for both).
- Owed `ms-combine-note-nocardlength` (row P2-16, T74): the Rule cell is the test; it is a guard on base. The RED proof is the by-hand mutant (base plus a codec that returns
  `NoCardLength` and no combine arm): the note becomes `note: share 1 of 2 is not an ms1 share string`.
- Plan leg of T36 (P2-02): `combine_shares` of the two `xx` shares of the spec returns `Err(WrongHrp { got: "xx" })`; State at RED: base returns `Ok`. Mutant: check in the CLI only.
- Plan leg of T37 (in P2-04): with the 54-character string on stdin, `ms decode -`, `ms verify -`, `ms derive -`, `ms hashlock --kind sha256 --in -` exit 2 with stderr's last line
  `error: string length 54 not in v0.1 set [50, 56, 62, 69, 75]`, and `ms repair --ms1 -` exits 2 with `error: wrong HRP: got "laaa", expected "ms"`. State at RED: these pass on base; only the inspect line fails. Mutant: a fix that changes the shared parse error for every verb.
- Plan leg of T38 (in P2-07): `MS10ENTRsQQQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7P` (`<C>` upper-cased, its 9th character the `s` lower-cased, last character `P`): rc 2, stdout empty, stderr == `error: mixed case at character 's' (codex32 strings must be all-lower or all-upper)` + `\n`. State at RED: absent (base corrects it, rc 20). Mutant: names the first upper-case letter or the first lower-case one regardless of the first cased character.
- Plan leg of T39 (in P2-08): `ms repair --ms1 - --json` of the 5-substitution string: rc 2, stdout one line, `error.kind` `TooManyErrors`, `error.message` the 1.15 text without `error: `, `error.details` `{"bound":8}`. State at RED: base message differs. Mutant: details changed to 4.
- Plan leg of T70 (codec, row P2-18): `correct_checksum` and `decode_with_correction` of the 51-character string return `Err(NoCardLength { got: 51, allowed: [50, 56, 62, 69, 75] })`; of the `<JA>`-plus-`x` string (52) `allowed` is `[51, 58, 64, 70, 77]`; of the `<PL>`-plus-`x` string (76) `[75]`; of a 49-character share `[50, 51, 56, 58, 62, 64, 69, 70, 75, 77]`; of `<C>` with its 10th character set to `z` and its last character removed (49: a prefix that does not read) the same ten lengths. The Display of each equals the CLI text after `error: `. State at RED: absent; base returns `TooManyErrors`.
  Mutant: `allowed` taken from the string's length class instead of its kind.

RED commands:
- CMD P2-A [n=5]: `cargo nextest run --locked --no-fail-fast --run-ignored all -p ms-codec --test bughunt -E 'binary_id(ms-codec::bughunt) & (test(=bughunt_ms_06_long_hrp_short_data_panics) | test(=bughunt_ms_08_too_many_errors_bound_is_8) | test(=bughunt_ms_x1_mixed_case_correction) | test(=bughunt_ms_03_non_ascii_read_as_symbol) | test(=bughunt_ms_07_codec_non_alphabet_is_invalid_char))'`
- CMD P2-B [n=2]: `cargo nextest run --locked --no-fail-fast --run-ignored all -p ms-cli --test bughunt --test bughunt_t -E 'binary_id(ms-cli::bughunt) & test(=bughunt_ms_08_cli_repair_message_claims_more_than_8) | binary_id(ms-cli::bughunt_t) & test(=bughunt_ms_t3_combine_accepts_non_ms_hrp)'`
- CMD P2-C1 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test daybreak -E 'binary_id(ms-cli::daybreak)'`
- CMD P2-C2 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test daybreak -E 'binary_id(ms-codec::daybreak)'`
- CMD P2-D1 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-codec --lib -E 'binary_id(ms-codec) & (test(failure_of_identifier_or_any_defining_share_is_an_error))'`
- CMD P2-D2 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --bin ms -E 'binary_id(ms-cli::bin/ms) & test(randomness_unavailable_names_no_result_and_exits_32)'`
- CMD P2-E1 [n=1]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test bch_all_lengths -E 'binary_id(ms-codec::bch_all_lengths) & test(=raw_wrong_length_fails_closed_every_length)'`
- CMD P2-E2 [n=1]: `cargo nextest run --locked --no-fail-fast -p ms-cli --bin ms -E 'binary_id(ms-cli::bin/ms) & test(from_ms_codec_every_variant_has_its_class)'`

Tests that change here: the five ms-codec `bughunt.rs` rows above are un-ignored (06, 08, x1) or unchanged-but-rerun (03, 07; 07 changes in P4), the two CLI rows un-ignored with their assertion tightened to the exact T36 and T39 text (each keeps its existing fixture: `bughunt_ms_t3_combine_accepts_non_ms_hrp` keeps its two_of_two shares over stdin `-`, not the `--in s.txt` of T36's Rule cell);
`bch_all_lengths.rs::raw_wrong_length_fails_closed_every_length` also accepts `NoCardLength`; `src/error.rs` `from_ms_codec_every_variant_has_its_class` gains the `NoCardLength` row (exit 2; its RED is E0599 on the missing variant).
Note for 03: it is listed in spec section 4 without a new expectation; its expectation is the base one (`InvalidChar(c)` for U+0133 and U+0130), re-run on the P2 GREEN, because the wrong-length path must not answer first.

GREEN: `combine_shares` checks the HRP (`WrongHrp`) before interpolation; the `Parts` length guard (`InvalidLength(13)`); `correct_checksum` refuses mixed case first and returns
`NoCardLength { got, allowed }` (with `card_lengths`) instead of `TooManyErrors` when the length is in no list the kind reads; `TooManyErrors` Display is the 1.15 text; `encode_shares` draws through
a private seam and maps failures to `RandomnessUnavailable`; the CLI mapping (kind `NoCardLength`, `details {card_lengths, length}`, exit 2), the CLI RNG sentence, and the `NoCardLength` arm in `note_failing_checksums`.

## P3. Printed texts (DP1, MS-02, MS-07, MS-08, MS-10, MS-17, 1.19)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P3-01 | T01 | crates/ms-cli/tests/daybreak.rs | advisory_names_encryption_and_owner_only_file | 0 | prints `<P0>` on encode; prints the terminal text on a pipe; asks `IsTerminal` of stderr | absent; base last stderr line is `warning: ... — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')` |
| P3-02 | T68 | crates/ms-cli/tests/daybreak.rs | inspect_advisory_has_no_out_clause | 0 | inspect keeps `or rerun with --out FILE` | absent; base inspect prints the base text |
| P3-03 | T69 | crates/ms-cli/tests/daybreak.rs | terminal_advisory_names_the_screen | 0 | the terminal text never chosen (checks stdin), or one line for every case | absent; base on a pty prints the same base text as on a pipe |
| P3-04 | T27 | crates/ms-cli/tests/argv_remedy_runs.rs | the_phrase_stdin_trap_refuses_and_its_remedy_runs | 1 | the base hint (`on derive, stdin carries the ms1`) kept | rewritten in RED: FAIL, stderr is the base hint, not the 1.2 block |
| P3-05 | T32 | crates/ms-cli/tests/daybreak.rs | combine_json_language_defaulted_guards_the_phrase | 0 | key always true, or placed after `word_count`, or present for a Mnem set as true | absent; base JSON has no `language_defaulted` |
| P3-06 | T64 GUARD | crates/ms-cli/tests/daybreak.rs | language_defaulted_only_in_phrase_mode | 0 | key emitted under `--to entropy` or `--to ms1` | passes on base (no key); the mutant emits it always |
| P3-07 | T33 | crates/ms-cli/tests/daybreak.rs | verify_labels_a_mnem_card_with_its_language | 0 | label `mnem` with the language of the default; Entr card relabelled | absent; base prints `OK: valid v0.1 entr (12 words, 51 chars)` for `<JA>` |
| P3-08 | T62 | crates/ms-cli/tests/daybreak.rs | verify_json_message_names_mnem | 0 | message keeps `OK: `, or the old label | absent; base message `valid v0.1 entr (12 words, 51 chars)` |
| P3-09 | T35 | crates/ms-cli/tests/daybreak.rs | language_and_separate_passphrase_stay_visible | 0 | note printed twice, or only in text mode | absent; base prints no note |
| P3-10 | T63 | crates/ms-cli/tests/daybreak.rs | passphrase_note_places | 0 | note before the share labels; absent from one `--to` form | absent; base prints no note |
| P3-11 | T46 | crates/ms-cli/tests/daybreak.rs | split_help_states_the_k_bound | 0 | help keeps `2 ≤ K ≤ N ≤ 31` | absent; base help says `Bounds: 2 ≤ K ≤ N ≤ 31.` |
| P3-12 | T48 | crates/ms-cli/tests/daybreak.rs | exit_status_help_strings | 0 | combine keeps the old string; repair `about` first sentence missing | absent; base split help ends `8 refused (a secret on argv; --out exists or is stdout)` |
| P3-13 | T73 | crates/ms-cli/tests/daybreak.rs | checksum_error_points_to_repair | 0 | the suffix on the long code, or missing on decode | absent; base text has no `; ms repair --ms1 - may fix it` |
| P3-14 | T75 GUARD | crates/ms-cli/tests/daybreak.rs | long_code_checksum_error_names_no_repair | 0 | the suffix added to the long code | passes on base (the long-code text already has no suffix) |

- Plan leg of T01 (row P3-01): (a) with stdout redirected to a regular file, to `/dev/null`: `ms encode --phrase - < p.txt > out.txt` and `> /dev/null`: stderr's last line == `<P>`;
  (b) the same command with `TERM=dumb CI=true NO_COLOR=1 FORCE_TTY=1 MS_STDOUT_IS_TERMINAL=1 SCRIPT=1` in the environment: still `<P>`. State at RED: absent. Mutants: (a) a file read as a terminal; (b) an environment override. Spec: DP1 table "anything else (a pipe, a file, /dev/null)" and "No environment variable overrides the choice".
- Plan leg of T32 (row P3-05): `ms combine --help` contains the line `  ms combine --in shares.txt --json | jq -er 'select(.language_defaulted == false) | .phrase'`. State at RED: base shows `| jq .phrase`. Mutant: help unchanged.
- Plan leg of T35 (row P3-09): `ms combine --in s.txt --json` of an Entr set carries the Entr language note on stderr (the same sentence as text mode; text-mode base prints `note: these shares carry no wordlist language, so the phrase is shown in the default 'english'; ...`). State at RED: base JSON prints no such note. Mutant: note only in text mode.
- Derive WatchOnly ("for derive, whose WatchOnly line is unchanged"): row P3-02 covers inspect only. That derive keeps its WatchOnly line is a no-change statement, not a row; it is guarded by the existing derive tests, which the plan does not rewrite.

RED commands:
- CMD P3-A [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test daybreak -E 'binary_id(ms-cli::daybreak)'`
- CMD P3-B [n=4]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test argv_remedy_runs --test derive_origin_path_alias --test cli_output_class --test bughunt -E 'binary_id(ms-cli::argv_remedy_runs) & test(=the_phrase_stdin_trap_refuses_and_its_remedy_runs) | binary_id(ms-cli::derive_origin_path_alias) & test(=the_phrase_stdin_remedy_prints_origin_path) | binary_id(ms-cli::cli_output_class) & test(=byte_parity_advisory_lines) | binary_id(ms-cli::bughunt) & test(=bughunt_ms_04e_combine_to_entropy_entr_has_no_preimage_warning)'`
- CMD P3-C [n=172]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test cli_output_class --test ms_argv_accept_warn --test bughunt --test hashlock_outputs --test single_print --test stdio_contract -E 'binary_id(ms-cli::cli_output_class) | binary_id(ms-cli::ms_argv_accept_warn) | binary_id(ms-cli::bughunt) | binary_id(ms-cli::hashlock_outputs) | binary_id(ms-cli::single_print) | binary_id(ms-cli::stdio_contract)'` (172 listed, 168 run on base, 4 are `#[ignore]`d; the files whose advisory constant changes; the tests that use the constant FAIL, the others pass)

Tests that change here (advisory constants take `<P>`; inspect rows `<P0>`; each constant file rewritten in this RED commit): `cli_output_class.rs` (`PRIVATE_KEY_LINE`; `byte_parity_advisory_lines` pins all four lines; `ms_inspect_no_output_advisory` asserts a whole line == `<P0>`),
`ms_argv_accept_warn.rs` (`PRIVATE_WARN`; `argv_ms1_inspect_accepted_warned` takes `<P0>`), `bughunt.rs` (`PRIVATE_KEY_ADVISORY`; `bughunt_ms_04e...` gains the passphrase note as its first stderr line), `hashlock_outputs.rs` (`ADVISORY`),
`single_print.rs` (`WARNING`), `stdio_contract.rs` (`WARN`), `argv_remedy_runs.rs`, `derive_origin_path_alias.rs`. `bh1119_ms_docs.rs` waits for P7.
`tests/output_errors.rs::only_the_sink_names_stdout` is not edited and must stay green: `stdout_is_terminal()` is added in `src/sink.rs` (spec DP1).

GREEN: `advisory.rs` four lines and `offers_out_file`; `sink::stdout_is_terminal`; derive hint; `language_defaulted`; verify labels; passphrase note; split help; exit-status strings; `InvalidChecksum` text.
(The DP1 lines name `--out FILE` on decode and combine before P6 adds it; no tag exists until P8.)

## P4. Repair advice and `?` erasures (MS-09, MS-16)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P4-01 | T40 | crates/ms-codec/tests/bughunt_t.rs | bughunt_ms_t1_question_mark_erasure | 1 | erasure positions solved without the full checksum recheck | `--run-ignored only`: FAIL at bughunt_t.rs:55 |
| P4-02 | T40 | crates/ms-codec/tests/bughunt_t.rs | bughunt_ms_t1b_eight_erasures_recovered | 1 | solves at most 4 | `--run-ignored only`: FAIL at bughunt_t.rs:89 |
| P4-03 | T44 | crates/ms-codec/tests/daybreak.rs | erasures_are_explicit_even_when_the_missing_symbol_was_zero | 0 | treats a recovered symbol equal to `q` as "unchanged", or mixes erasures with a substitution | absent; base `correct_checksum` errors on `?` |
| P4-04 | T41 | crates/ms-cli/tests/daybreak.rs | missing_share_symbols_produce_an_unverified_candidate_only | 0 | exit 0 for a filled result | absent; base rc 2 `invalid character '?' (not in codex32 alphabet)` |
| P4-05 | T42 | crates/ms-cli/tests/daybreak.rs | eight_erasures_plus_one_substitution_is_never_exit_0 | 0 | solves for the erasures and ignores the substitution | absent; base rc 2, `error: invalid character '?' (not in codex32 alphabet)` |
| P4-06 | T43 | crates/ms-cli/tests/daybreak.rs | nine_erasures_or_wrong_length_is_uncorrectable | 0 | 9 erasures solved; the 49-character `?` string prints the 1.15 text | absent; base rc 2, `invalid character '?' (not in codex32 alphabet)` |
| P4-07 | T45 | crates/ms-cli/tests/daybreak.rs | strict_verbs_name_question_mark_as_invalid_character | 0 | the lowercase case still says `mixed case` (the base fault) | absent; base lowercase: `mixed case at character '?'`; uppercase already correct |
| P4-08 | T66 | crates/ms-cli/tests/daybreak.rs | uppercase_erasure_is_filled | 0 | an upper-case `?` string refused | absent; base rc 2 `invalid character '?' (not in codex32 alphabet)` |
| P4-09 | T34 | crates/ms-cli/tests/daybreak.rs | erasure_repair_is_unverified_and_advice_matches_kind | 0 | one advice for every kind | absent; base prints the seed-card line for a hash plate and an older share line |

- Plan leg of T43 (row P4-06): `m?10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` (a `?` in the HRP, 50 characters): rc 2, stderr == `error: wrong HRP: got "m?", expected "ms"` + `\n`;
  `ms?0entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` (a `?` in the separator): rc 2, stderr starts `error: wrong HRP: got "` (spec: "the codec's wrong-HRP text"; base prints `got "ms?0"`). State at RED: both pass on base (guard legs). Mutant: a `?` in `ms1` treated as an erasure.
- Plan leg of T41 (row P4-04): the text mode prints the corrected string as `'?' -> 'q'` per position (spec 1.16), exit 20, and the UNVERIFIED seed-card line; fixture the 8 `?` of the row. State at RED: absent.
- Plan leg of T34 (row P4-09): the not-a-card line of 1.9 is asserted byte for byte by `exit_codes_constellation.rs::repair_of_a_corrected_non_card_is_22` (edited here).

RED commands:
- CMD P4-A [n=2]: `cargo nextest run --locked --no-fail-fast --run-ignored all -p ms-codec --test bughunt_t -E 'binary_id(ms-codec::bughunt_t) & (test(=bughunt_ms_t1_question_mark_erasure) | test(=bughunt_ms_t1b_eight_erasures_recovered))'`
- CMD P4-B1 [n=1]: `cargo nextest run --locked --no-fail-fast -p ms-codec --test bughunt -E 'binary_id(ms-codec::bughunt) & test(=bughunt_ms_07_codec_non_alphabet_is_invalid_char)'`
- CMD P4-B2 [n=3]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test bughunt --test exit_codes_constellation -E 'binary_id(ms-cli::bughunt) & test(=bughunt_ms_07b_repair_names_char_as_typed) | binary_id(ms-cli::exit_codes_constellation) & (test(=repair_of_a_corrected_non_card_is_22) | test(=repair_of_a_share_plate_is_0_or_20))'`
- CMD P4-C [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test daybreak -E 'binary_id(ms-cli::daybreak) & test(=erasure_repair_is_unverified_and_advice_matches_kind)'`

Tests that change here: `ms-codec/tests/bughunt.rs::bughunt_ms_07_codec_non_alphabet_is_invalid_char` (the `?` row: `decode` is an error and `decode_with_correction` fills it, `was == '?'`; the other two rows keep `InvalidChar`),
`ms-cli/tests/bughunt.rs::bughunt_ms_07b_repair_names_char_as_typed` (its `?` row is replaced by a `!` row, the character the spec's 1.16 leaves as an ordinary invalid character; the expected text `invalid character '!' (not in codex32 alphabet)`),
`exit_codes_constellation.rs::repair_of_a_corrected_non_card_is_22` (the 1.9 not-a-card line) and `repair_of_a_share_plate_is_0_or_20` (the 1.9 share line).

GREEN: `correct_checksum`/`decode_with_correction` fill up to 8 `?` (`fill_erasures`, unique solution, full recheck), reported as `was '?'`; the CLI repair prints the four 1.9 advice lines per kind and refuses `?` plus a substitution; the strict-verb path names `?` as `invalid character '?' (not in codex32 alphabet)` in either case.

## P5. `--out FILE` on encode, split, repair, hashlock (BRIAN-1, DP2, DP3, Q2)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P5-01 | T02 | crates/ms-cli/tests/daybreak.rs | encode_out_json_prints_public_fields_only | 0 | `--json` prints `ms1` or `entropy_hex`; mode wider than 0600 | absent; base JSON carries `ms1` and `entropy_hex` |
| P5-02 | T03 | crates/ms-cli/tests/daybreak.rs | split_out_json_prints_no_shares | 0 | `shares` kept | absent; base JSON has `shares` |
| P5-03 | T04 | crates/ms-cli/tests/daybreak.rs | repair_out_json_prints_positions_only | 0 | `was`/`now` kept | absent; base JSON has `corrected_chunks` |
| P5-04 | T05 | crates/ms-cli/tests/daybreak.rs | hashlock_out_json_omits_the_preimage | 0 | `preimage_hex` kept | absent; base JSON has `preimage_hex` |
| P5-05 | T06 | crates/ms-cli/tests/daybreak.rs | repair_out_text_prints_no_report | 0 | report still printed; advisory still fires | absent; base stdout is the report and the corrected string |
| P5-06 | T07 | crates/ms-cli/tests/daybreak.rs | existing_out_is_refused_and_names_replace | 0 | overwrites (base); text without the verb | absent; base rc 0 and the file overwritten |
| P5-07 | T08 | crates/ms-cli/tests/daybreak.rs | replace_overwrites_with_the_replaced_line | 0 | `--replace` accepted but no `ms: replaced` line | absent; base rc 64 `unexpected argument` |
| P5-08 | T09 | crates/ms-cli/tests/daybreak.rs | replace_without_out_is_a_usage_error | 0 | exit 64 from clap with the wrong text | absent; base rc 64, clap text, not `error: --replace requires --out FILE` |
| P5-09 | T10 | crates/ms-cli/tests/daybreak.rs | random_preimages_never_offer_replacement_even_with_explicit_opt_in | 0 | `--random --replace` accepted without `--out`, or `r.ms1` written | absent; base rc 64 `unexpected argument` |
| P5-10 | T11 GUARD | crates/ms-cli/tests/daybreak.rs | also_print_secret_is_not_an_option | 0 | the patch's `--also-print-secret` flag taken | passes on base (rc 64) |
| P5-11 | T49 | crates/ms-cli/tests/stdio_contract.rs | stdio_r27_existing_out_refused_without_replace | 0 | existing file overwritten | zero-match filter; once written: base overwrites (row R27 exit 0) |
| P5-12 | T51 | crates/ms-cli/tests/daybreak.rs | hashlock_emit_record_out_json_keeps_the_record_on_the_card | 0 | record left in the JSON | absent; base JSON has `phrase_record` |
| P5-13 | T52 | crates/ms-cli/tests/daybreak.rs | hashlock_emit_record_without_card_and_out_file_is_usage | 0 | refusal text of the base (`in text mode the record goes on the card`) | absent; base rc 64 with the base text |
| P5-14 | T58 | crates/ms-cli/src/out.rs | exclusive_write_refuses_a_file_that_appeared_after_the_check | 0 | `write_artifact` (renames over the file) after an early check only | zero-match filter; once written it compiles (the function is `out::write_artifact_create_new`, out.rs:122) and FAILs on the text: base refuses with `... will not overwrite it (choose another file, or move the old one first)`, not the BRIAN-1 `... (choose another file, or add --replace to overwrite it)` |
| P5-15 | T59 | crates/ms-cli/tests/daybreak.rs | out_directory_socket_or_link_loop_is_a_write_failure | 0 | a directory or a loop named as existing (exit 8, names `--replace`) | absent; the encode legs without `--replace` pass on base, the `--replace` legs fail (rc 64) |
| P5-16 | T60 | crates/ms-cli/tests/daybreak.rs | out_fifo_is_a_stream_written_without_replace | 0 | `Path::exists` used (a FIFO refused, exit 8) | absent; the `--replace` leg fails on base (rc 64) |
| P5-17 | T61 GUARD | crates/ms-cli/tests/daybreak.rs | out_dev_null_is_not_an_existing_file | 0 | `/dev/null` refused as existing | passes on base (rc 32, `Operation not permitted (os error 1)`) |
| P5-18 | T67 (encode legs) | crates/ms-cli/tests/daybreak.rs | out_naming_stdout_fires_the_advisory | 0 | `/dev/stdout` treated as a file (no advisory), advisory twice | absent; base prints no advisory at all for `--out /dev/stdout` (stdout is the card only), so the legs fail on the missing advisory |
| P5-19 | plan (1.1 help texts) | crates/ms-cli/tests/daybreak.rs | out_and_replace_help_texts_are_exact | 0 | the patch's flag text, or `--replace` missing from a verb's help, or the encode and repair `--out` text on split | absent; base `ms encode --help` has no `--replace` and its `--out` text differs |
| P5-20 | plan (1.1 help texts) | crates/ms-cli/tests/daybreak.rs | hashlock_json_and_emit_record_help_texts_are_exact | 0 | `--json` help keeps "It carries the secret." alone; the `--emit-record` paragraph without the `--out FILE` clause | absent; base hashlock help has the base `--json` and `--emit-record` texts |
| P5-21 | plan GUARD (1.1 `--random` notice) | crates/ms-cli/tests/daybreak.rs | hashlock_random_json_out_prints_the_only_copy_notice | 0 | the notice dropped under `--json --out FILE` once the JSON carries only public fields (closes `ms-hashlock-random-json-only-copy`) | absent; the notice is already printed on base (rc 0), so the row passes once written and fails only against the wrong implementation |
| P5-22 | plan (section 4, interim) | crates/ms-cli/tests/gui_schema_emits_spec_v7_json.rs | the_schema_names_every_flag_p2_added_and_the_total_is_73 | 0 | `--replace` missing on one of encode, repair, hashlock, or on a verb that must not have it; `--also-print-secret` present | absent; base test is named `..._total_is_70` and asserts 70 entries (the renamed test fails against base's schema: 70 != 73) |

- Plan leg of T67 (row P5-18): stdout a pipe: `printf '%s\n' <C> | ms repair --ms1 - --out /dev/stdout`: rc 0, stdout == `<C>\n` (once: no report), stderr contains `<P>` exactly once; `ms split --phrase - -k 2 -n 3 --out /dev/stdout < p.txt`: rc 0, stdout has the 3 shares, stderr contains `<P>` exactly once; `printf '%064d\n' 0 | ms hashlock --hex - --kind sha256 --out /dev/stdout`: rc 0, stdout contains `<PL>`, stderr contains `<P>` exactly once. State at RED: repair prints `<C>` twice and the base advisory; hashlock prints no advisory and split is refused (rc 8, `the --out file already exists`) (base measured). Mutant: the stream rule applied to encode and combine only.
- Plan leg of T05 (row P5-04): the stderr card under `--out FILE --json` (no `--emit-record`): line 1 == `THE PREIMAGE -- the secret -- is in h.ms1, not on this card. The JSON on stdout carries only public fields.`, and a line ``preimage (hex):  not printed; `ms decode --in` on that file prints it``. State at RED: absent. Mutant: the text-mode line 1 (`stdout carries only the public digest.`).
- Plan leg of T51 (row P5-12): the notice `THIS RECORD CARRIES THE PHRASE. ...` still prints on the card (as at base). State at RED: absent; base prints it. Mutant: notice dropped with the JSON record.
- Plan leg of T07 (row P5-06): the refusal is exit 8 for a file at a dangling symlink name and for a hard link; a symlink to a regular file is refused too (spec *What exists*); in `--json` mode stdout is the `Refused` envelope only. State at RED: absent. Mutant: a dangling symlink treated as absent.
- Plan leg of T06 (row P5-05): `repair --out FILE` of a clean `<C>` prints `repair: wrote the private file. Corrected symbols: 0` and exits 0; of a non-card (exit 22) writes nothing, stdout empty, and the 1.9 not-a-card line prints. State at RED: absent. Mutant: the line only when n > 0.

RED commands:
- CMD P5-A [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test daybreak -E 'binary_id(ms-cli::daybreak)'`
- CMD P5-B1 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test stdio_contract -E 'binary_id(ms-cli::stdio_contract) & test(=stdio_r27_existing_out_refused_without_replace)'`
- CMD P5-B2 [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --bin ms -E 'binary_id(ms-cli::bin/ms) & test(exclusive_write_refuses_a_file_that_appeared_after_the_check)'`
- CMD P5-C [n=17]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test bh1119_ms_out_writes --test out_flag_private_write --test single_print --test hashlock_outputs --test hashlock_sources --test output_errors -E 'binary_id(ms-cli::bh1119_ms_out_writes) & (test(=o1_encode_failed_overwrite_keeps_previous_card) | test(=o2_hashlock_failed_overwrite_keeps_previous_plate) | test(=o3_repair_failed_overwrite_keeps_previous_card) | test(=o6_read_only_directory_refuses_and_keeps_file) | test(=o7_symlink_out_replaces_target_keeps_link) | test(=o16_text_encode_out_with_stdout_on_it_still_writes) | test(=o17_stderr_on_the_out_file_keeps_the_card) | test(=o21_json_out_with_piped_stdout_writes_both) | test(=o25_json_failed_overwrite_line_on_stderr_no_envelope)) | binary_id(ms-cli::out_flag_private_write) & (test(=an_existing_0644_target_is_tightened_to_0600_and_holds_the_new_artifact) | test(=out_overwrites_and_leaves_no_stale_tail) | test(=repair_out_holds_the_corrected_ms1_alone_and_stdout_is_empty)) | binary_id(ms-cli::single_print) & (test(=hashlock_out_and_json_print_the_preimage_once) | test(=hashlock_out_and_json_card_carries_no_form_of_the_preimage)) | binary_id(ms-cli::hashlock_outputs) & (test(=random_json_with_out_succeeds) | test(=the_moved_notices_keep_the_machine_output_contract)) | binary_id(ms-cli::hashlock_sources) & test(=random_out_refuses_to_overwrite_but_other_sources_overwrite) | binary_id(ms-cli::output_errors) & test(=full_stdout_after_an_out_file_exits_32_and_keeps_the_file)'` (17 on base: the renamed `repair_out_holds_the_corrected_ms1_alone_and_stdout_is_empty` is absent on base; in the RED commit 18 run)
- CMD P5-D [n=14]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test gui_schema_emits_spec_v7_json --test ms_argv_accept_warn --test f589_stdout_advisory --test f677_help_matches_behaviour --test split_out_refuses_existing --test bh1119_hashlock_emit_record --test stdio_contract -E 'binary_id(ms-cli::gui_schema_emits_spec_v7_json) & test(=the_schema_names_every_flag_p2_added_and_the_total_is_73) | binary_id(ms-cli::ms_argv_accept_warn) & test(=argv_ms1_hashlock_out_value_named_json) | binary_id(ms-cli::f589_stdout_advisory) & test(=the_stdout_advisory_fires_only_when_stdout_carries_material) | binary_id(ms-cli::f677_help_matches_behaviour) & test(=split_stdout_advisory_fires_only_when_stdout_carries_shares) | binary_id(ms-cli::split_out_refuses_existing) & test(=json_mode_refusal_is_the_refused_envelope) | binary_id(ms-cli::bh1119_hashlock_emit_record) & test(=bh1119_ms_i4_emit_record_no_card_out_refused_before_write) | binary_id(ms-cli::stdio_contract) & (test(/^stdio_r1[678]_/) | test(/^stdio_r2[0-5]_/))'` (rewritten tests that the P5 RED commit changes and no other command runs; the schema test is absent on base under its new name)

Tests that change here (rewrite in this RED commit; `--replace` added where the row overwrites; DP2 and DP3 shapes): `bh1119_ms_out_writes.rs` (nine tests; `o8_stdio_alias_onto_a_file_names_no_state` and `o20_fifo_out_written_directly` stay as at base), `out_flag_private_write.rs`
(`an_existing_0644_target_is_tightened_to_0600_and_holds_the_new_artifact`, `out_overwrites_and_leaves_no_stale_tail`, `repair_out_holds_the_corrected_ms1_alone_while_stdout_keeps_the_report` renamed `repair_out_holds_the_corrected_ms1_alone_and_stdout_is_empty`), `single_print.rs` (2), `hashlock_outputs.rs` (2), `hashlock_sources.rs::random_out_refuses_to_overwrite_but_other_sources_overwrite`,
`output_errors.rs::full_stdout_after_an_out_file_exits_32_and_keeps_the_file`, `exit_codes_constellation.rs` (done in P4), `ms_argv_accept_warn.rs::argv_ms1_hashlock_out_value_named_json`, `f589_stdout_advisory.rs::the_stdout_advisory_fires_only_when_stdout_carries_material`,
`f677_help_matches_behaviour.rs::split_stdout_advisory_fires_only_when_stdout_carries_shares`, `split_out_refuses_existing.rs::json_mode_refusal_is_the_refused_envelope`, `stdio_contract.rs` (rows R16-R18 and R20-R25 gain `--replace`; R24's expected output per spec section 6; row R27 added to `design/FIX_stdio_contract.rows.tsv`),
`bh1119_hashlock_emit_record.rs::bh1119_ms_i4_emit_record_no_card_out_refused_before_write` (the 1.1 DP2 `--out FILE` refusal text; the other `MSG` tests keep the base text),
`gui_schema_emits_spec_v7_json.rs` (the interim edit: `..._total_is_70` renamed `..._total_is_73`, asserting `--replace` on encode, repair and hashlock and on no other verb, and no `--also-print-secret`; the final rename to `_total_is_77` is in P6; the interim name is this plan's, because the spec's final name only holds once decode and combine have the flags).

GREEN: `--replace` and the existence rule in `out.rs`; the exclusive write (`write_artifact_create_new` gains a fourth parameter `offers_replace: bool`; `split` and `hashlock --random` pass false and keep the base text, the other verbs pass true; ruled by the coordinator 12-14 (round 3, Token economy 4)); public-only JSON; `repair --out` empty stdout and its stderr line; the hashlock card lines and the Q2 refusal; the order of checks of spec section 5 for these four verbs.

## P6. `decode --out` and `combine --out` (DP5, BRIAN-4)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P6-01 | T12 | crates/ms-cli/tests/decode_combine_out.rs | do1_text_out_writes_the_phrase_and_keeps_the_language_line | 0 | stdout still carries the phrase; the advisory fires | absent; base rc 64 `unexpected argument '--out'` |
| P6-02 | T13 | crates/ms-cli/tests/decode_combine_out.rs | do2_json_out_prints_public_fields_only | 0 | `phrase` or `entropy_hex` left in the JSON | absent |
| P6-03 | T14 | crates/ms-cli/tests/decode_combine_out.rs | do3_out_is_the_in_file | 0 | file truncated before the check | absent |
| P6-04 | T15 | crates/ms-cli/tests/decode_combine_out.rs | do4_out_is_stdin | 0 | the `--in` text printed for stdin; stdin not compared | absent |
| P6-05 | T16 | crates/ms-cli/tests/decode_combine_out.rs | do5_out_is_stdout | 0 | alias refusal skipped | absent |
| P6-06 | T17 | crates/ms-cli/tests/decode_combine_out.rs | do6_existing_out_is_refused_without_replace | 0 | A2's R3a overwrite kept | absent |
| P6-07 | T18 | crates/ms-cli/tests/decode_combine_out.rs | do7_preimage_card_out_holds_its_hex | 0 | the `preimage:` line stays on stdout | absent |
| P6-08 | T19 | crates/ms-cli/tests/decode_combine_out.rs | do8_failed_write_is_32_and_writes_nothing | 0 | exit 8 for a failed write | absent |
| P6-09 | T20 | crates/ms-cli/tests/decode_combine_out.rs | co1_phrase_out_keeps_language_and_kind | 0 | secret lines kept | absent |
| P6-10 | T21 | crates/ms-cli/tests/decode_combine_out.rs | co2_entropy_out_prints_nothing | 0 | entropy printed | absent |
| P6-11 | T22 | crates/ms-cli/tests/decode_combine_out.rs | co3_ms1_out_prints_nothing | 0 | ms1 printed | absent |
| P6-12 | T23 | crates/ms-cli/tests/decode_combine_out.rs | co4_json_out_prints_public_fields_only | 0 | `language_defaulted` on entropy/ms1 | absent |
| P6-13 | T24 | crates/ms-cli/tests/decode_combine_out.rs | co5_out_is_an_input | 0 | combine reads before the check | absent |
| P6-14 | T25 | crates/ms-cli/tests/decode_combine_out.rs | co6_stdout_alias_only_when_stdout_prints | 0 | alias refusal for `--to ms1` text | absent |
| P6-15 | T26 | crates/ms-cli/tests/decode_combine_out.rs | co7_out_dash_with_json_is_usage | 0 | `--out -` read as a file named `-` | absent; base rc 64 only because clap rejects `--out` (right code, wrong reason) |
| P6-16 | T50 | crates/ms-cli/tests/decode_combine_out.rs | do9_preimage_json_out_omits_the_hex | 0 | `preimage_hex` kept | absent |
| P6-17 | T53 | crates/ms-cli/tests/decode_combine_out.rs | do10_replace_overwrites_with_the_replaced_line | 0 | `--replace` writes without 0600 | absent |
| P6-18 | T54 | crates/ms-cli/tests/decode_combine_out.rs | co8_existing_out_is_refused_without_replace | 0 | refusal names `decode` | absent |
| P6-19 | T55 | crates/ms-cli/tests/decode_combine_out.rs | co9_replace_overwrites_with_the_replaced_line | 0 | `ms: replaced f` twice | absent |
| P6-20 | T56 | crates/ms-cli/tests/decode_combine_out.rs | do11_replace_requires_out_file | 0 | `--replace` without `--out` ignored | absent |
| P6-21 | T57 | crates/ms-cli/tests/decode_combine_out.rs | do12_replace_never_lifts_a_same_file_refusal | 0 | `--replace` lifts D6 | absent |
| P6-22 | plan (section 5) | crates/ms-cli/tests/decode_combine_out.rs | checks_run_in_the_documented_order | 0 | an input read before an existing-FILE refusal; usage after the alias refusal | absent |
| P6-23 | plan (1.1 DP5 help texts) | crates/ms-cli/tests/decode_combine_out.rs | decode_and_combine_out_and_replace_help_texts_are_exact | 0 | decode text on combine (FILE may not be "the input" vs "an input"), or the `--replace` text not byte for byte | absent; base decode help has no `--out` |
| P6-24 | plan (section 4, 3 row 4) | crates/ms-cli/tests/gui_schema_emits_spec_v7_json.rs | the_schema_names_every_flag_p2_added_and_the_total_is_77 | 0 | `--out` or `--replace` missing on decode or combine; the arithmetic message not updated (`--out x2`, `--replace x5`) | absent; the renamed test fails against the P5 schema (73 != 77) |

- Plan leg of T15 (row P6-04): `ms combine - --out s.txt < s.txt`: rc 8, stderr == the T15 text, `s.txt` unchanged (spec: "When ms reads stdin and stdin is the same file as --out", decode and combine). State at RED: absent. Mutant: stdin compared on decode only.
- Plan leg of T19 (row P6-08): `ms combine --in s.txt --out <file in an unwritable directory>`: rc 32, stdout empty, stderr starts `ms: cannot write the output: ` and ends `Nothing was written.` (skipped as euid 0, like `o6`). Mutant: combine exits 8.
- Plan leg of T26 (row P6-15): `ms decode --out - --json < c.ms1` and `ms combine --in s.txt --out - --json`: rc 64 and stdout the Usage envelope `{"schema_version":"1","error":{"kind":"Usage","message":"--out - and --json both write to stdout; give --out FILE, or leave out --out.","exit_code":64,"details":null}}` as `ms encode ... --out - --json` prints (base measured); and `ms decode --out - < c.ms1` (text) behaves as no `--out`: rc 0, stdout is what `ms decode < c.ms1` prints. State at RED: absent; base answers rc 64 from clap with its text on stderr and an empty stdout. Mutant: `--out -` writes a file named `-`.
- T25 (row P6-14) has no plan leg: its Rule cell pins the three redirect cases (`--to phrase --replace --out f > f` rc 8; `--to ms1 --replace --out f > f` rc 0; `--to ms1 --out f > f` rc 8 with f empty). Mutant: alias refusal for `--to ms1` text.
- Row P6-22 (spec section 5, no TRACE row quotes the order): (a) `ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --kind sha256 --out f < pp.txt > f` exits 64 with the DP2 `--emit-record has nowhere to print` text (usage before the alias refusal; the other order gives 8); (b) `ms decode --out f < f > f` (stdin, stdout and FILE one file) exits 8 with the stdout-alias text (alias before the same-file refusal); (c) `printf old > f; printf garbage | ms decode --out f` exits 8 with the BRIAN-1 text, not 2 (nothing is read before a refusal); the same for `ms combine --in missing.txt --out f` (exit 8, not 32). State at RED: absent.
- Extensions written in this RED commit to rows of P5: `out_directory_socket_or_link_loop_is_a_write_failure` gains the `ms decode --out dd < c.ms1` leg (rc 32); `out_naming_stdout_fires_the_advisory` gains the combine legs of T67 (`--to ms1 --out /dev/stdout`, `--to ms1 --replace --out f > f` with no advisory) and `ms decode --out /dev/stdout < c.ms1` (rc 0, stdout contains `<PH>`, `<P>` exactly once).

RED commands:
- CMD P6-A [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test decode_combine_out -E 'binary_id(ms-cli::decode_combine_out)'`
- CMD P6-B [n=0]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test out_flag_private_write --test gui_schema_emits_spec_v7_json -E 'binary_id(ms-cli::out_flag_private_write) & test(=out_is_on_the_artifact_verbs_and_decode_and_combine) | binary_id(ms-cli::gui_schema_emits_spec_v7_json) & test(=the_schema_names_every_flag_p2_added_and_the_total_is_77)'` (both names are new in the P6 RED commit: on base 0; in the RED commit 2, both FAIL)

Tests that change here: `gui_schema_emits_spec_v7_json.rs` (`..._total_is_73` renamed `..._total_is_77`; asserts `--replace` on encode, repair, hashlock, decode and combine and on no other verb; `--out` on decode and combine; the message's arithmetic gains `--out x2` and `--replace x5`),
`out_flag_private_write.rs::out_is_on_exactly_the_three_artifact_verbs` -> `out_is_on_the_artifact_verbs_and_decode_and_combine`.

GREEN: `--out`/`--replace` on decode and combine; one-line secret file; public-only JSON; the stdin same-file refusal; `ms: replaced`; the order of spec section 5 for both verbs; the gui schema entries (total 77).

## P7. Docs (MS-03, MS-11, DP4)

| Row | TRACE | File | Test | Base | Wrong implementation caught | RED on base |
|---|---|---|---|---|---|---|
| P7-01 | T28 | crates/ms-cli/tests/daybreak.rs | private_guidance_avoids_shell_file_examples | 0 | README keeps `< seed.txt` or `development build` | absent; base ms-cli README has 4 `seed.txt` lines |

- Plan leg of T28 (row P7-01): the ms-cli README "Output rules" bullets and the quickstart heading `## Quickstart` (not `## Quickstart for the development build`); the repair example's stderr advisory line is `<P>`; `ms encode --help` contains the MS-03 paragraph and the `--out` example line `  ms encode --in phrase.txt --out new-card.ms1  # the ms1 to a new owner-only file`; the ms-codec README headings `## Ownership and wiping`. State at RED: absent. Mutant: the patch's `development build` wording.

- CMD P7-A [n=1]: `cargo nextest run --locked --no-fail-fast -p ms-cli --test daybreak --test bh1119_ms_docs -E 'test(=private_guidance_avoids_shell_file_examples) | binary_id(ms-cli::bh1119_ms_docs) & test(=bh1119_ms_i8_readme_repair_example_matches_cli)'` (the README repair example test is rewritten here; `bh1119_ms_i8_readme_exit_table_documents_candidate_exit_20`, `bh1119_ms_i8_control_readme_json_example_is_candidate` and the ms-codec `bh1119_ms_docs` tests are not edited and must stay green).

Also here: the root `CLAUDE.md` hazard lines that the Daybreak changes make false ("Secret buffers (ms-codec)": the Entr and Mnem buffers are no longer plain unscrubbed `Vec`s once the payload wipes on drop) are rewritten by the build, with the toolkit manual lockstep (CLAUDE.md "Manual coverage") owed to tk-R: not this plan's: tk-R.

## P8. Version bumps and the whole-repo gate

COMMAND rows (run on base; the printed output is the RED):

| Row | Command | Base prints | After GREEN |
|---|---|---|---|
| P8-01 | `grep -m1 '^version' crates/ms-codec/Cargo.toml` | `version = "0.10.3"` | `version = "0.11.0"` |
| P8-02 | `grep -m1 '^version' crates/ms-cli/Cargo.toml` | `version = "0.24.0"` | `version = "0.25.0"` |
| P8-03 | `grep -n '^ms-codec = ' crates/ms-cli/Cargo.toml` | `ms-codec = { path = "../ms-codec", version = "=0.10.3" }` | `... version = "=0.11.0" }` |
| P8-04 | `grep -o -n -m1 'tag ms-cli-v[0-9.]*' crates/ms-cli/README.md` | `10:tag ms-cli-v0.24.0` | `10:tag ms-cli-v0.25.0` |
| P8-05 | `grep -o -n -m1 '^Status: ms-codec [0-9.]* / ms-cli [0-9.]*' README.md` | `5:Status: ms-codec 0.10.3 / ms-cli 0.24.0.` | `5:Status: ms-codec 0.11.0 / ms-cli 0.25.0.` |

GREEN: both crates' versions, the `=0.11.0` pin, root `README.md` line 5 (`Status: ms-codec 0.11.0 / ms-cli 0.25.0.`), `crates/ms-cli/README.md` line 10 (`--tag ms-cli-v0.25.0`; the tag is the coordinator's, set after merge), `Cargo.lock` (`cargo update -p ms-codec -p ms-cli --offline` style, `--locked` afterwards), both CHANGELOGs (breaking-change rows of spec section 3), `design/FOLLOWUPS.md` closures are NOT in this PR (direct-pushed after merge; spec section 11).
Nothing is tagged: tags `ms-codec-v0.11.0` and `ms-cli-v0.25.0` are the coordinator's.

Whole-repo gate (the build runs it once to a file and greps it; every CI job of `.github/workflows/rust.yml` is covered locally or green on the head; `test-release-mlock-einval` (`cargo test --release -p ms-cli --bin ms mlock::tests::g2_3`), `freebsd-compile-gate` (`cargo check --target x86_64-unknown-freebsd -p ms-cli`) and `musl-check` are green on the head only): `cargo fmt --all -- --check` (CI uses `cargo +1.95.0 fmt`),
`cargo nextest run --locked --workspace`, `cargo test -p ms-codec --doc`, `cargo clippy -p ms-codec --all-targets -- -D warnings`, `cargo clippy --all-targets -p ms-cli -- -D warnings`,
`bash ci/docs-only.test.sh`, `bash ci/bh1119-doc-lint.test.sh`, `cd design && sha256sum -c display-grouping-vectors.tsv.sha256`, `cargo test -p ms-cli --test history_purge -- --include-ignored`,
`cargo test -p ms-cli --test the_decline -- --include-ignored`, the G6 job against a toolkit tree at its master (`git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin master && git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add --detach <build dir>/tk origin/master`, then `SIBLING_REPO_PATH=<build dir>/tk cargo test --locked -p ms-cli --test mlock_g6_invariant -- --include-ignored`; `src/mlock.rs` is not edited by this plan), `MNEMONIC_TEST_MLOCK_FAIL_MODE=eperm cargo test --locked -p ms-cli --bin ms mlock::tests::g2_1 -- --include-ignored` (and `=einval` `g2_3`, `=off` `g2_4`), `cargo test -p ms-codec --locked --test hashlock_repro -- --exact hashlock_repro_three_ways`, `sha256sum --check --strict ci/shared-ci.sha256`, `bash ci/code-docs-check.test.sh`, `bash ci/code-docs-check.sh`, the nightly and miri jobs, and `bash scripts/spec-gate-daybreak-ms1.sh` with its `--self-test`. The toolkit `manual` job and the gui schema mirror are tk-R and gui-R.

---

## The printed RED commands, as run on base (2026-12-14, Sonnet 5.5)

Every `- CMD` line above was run as printed on the base tree (`scripts/plan-gate-daybreak-ms1.sh filters` also checks its match count). Five outcomes occur:

| outcome on base | commands | meaning |
|---|---|---|
| exit 94, `error: operator didn't match any binary IDs` / `failed to parse filterset` | P1-A, P2-C1, P2-C2, P3-A, P4-C, P5-A, P6-A | RED by absence: the new test file (`daybreak.rs`, `decode_combine_out.rs`) does not exist; once the RED commit creates it, the same command prints `FAIL` for each of its rows (guard rows `PASS`), or, for a target that holds a Compile-RED test, the compile error (Conventions) |
| exit 4, `error: no tests to run` (`0 tests run, N skipped`) | P1-B, P2-D1, P2-D2, P5-B1, P5-B2, P6-B | RED by absence: the unit tests (or the renamed tests) are new |
| exit 100, tests `FAIL` | P2-A (06 `codex32/mod.rs:337:24` panic then `bughunt.rs:128`; 08 `bughunt.rs:155`; x1 `bughunt.rs:199`: 3 failed; 03 and 07 pass, they are re-run only), P2-B (2 failed: `bughunt.rs:330`, `bughunt_t.rs:126`), P4-A (2 failed: `bughunt_t.rs:55`, `bughunt_t.rs:89`) | the seven un-ignored tests fail on base as spec section 4 says |
| exit 0, all pass | P1-C1a (4), P1-C1b (1), P1-C2 (2), P2-E1 (1), P2-E2 (1), P3-B (4), P3-C (168 run), P4-B1 (1), P4-B2 (3), P5-C (17), P5-D (14) | these run EXISTING tests that the RED commit rewrites. On base they pass; they have no failing output to paste until the RED commit rewrites them. The row's "RED on base" text is the failure the rewritten assertion produces; the build pastes the real output in its RED commit message and the plan gate cannot show it |
| exit 101, cargo `error: no test target named daybreak` | P7-A | its `--test daybreak` target exists from the P2 RED commit on (P7 runs after P2); its `bh1119_ms_docs` half passes on base (1 test), checked by running that half alone (`-p ms-cli --test bh1119_ms_docs`), since the printed P7-A stops at the missing target |

The T74 guard (P2-16), by-hand mutant: a scratch worktree at base with `note_failing_checksums`'s `TooManyErrors` arm (`crates/ms-cli/src/cmd/combine.rs:243`) renamed to `WrongHrp` (so a codec that returns another variant falls to `Err(_)`), and a 2-of-3 split of `<PH>` with the first share's last character removed beside a whole share: base prints `note: share 1 of 2 does not pass its checksum, with more errors than `ms repair` can correct`; the mutant prints `note: share 1 of 2 is not an ms1 share string`. The T74 test asserts the first and the absence of the second.

---

## Tests that change (spec section 4), by file, phase and rule

Rule for every row: rewrite in the RED commit of the phase named; a test is deleted only when a named new test replaces it (none is deleted here: `out_is_on_exactly_the_three_artifact_verbs`,
`repair_out_holds_the_corrected_ms1_alone_while_stdout_keeps_the_report` and `..._total_is_70` are renamed, not deleted); goldens are re-blessed only where they changed, in their own commit.

| File | Tests | Phase |
|---|---|---|
| crates/ms-cli/tests/bughunt_t.rs | `bughunt_ms_t3_combine_accepts_non_ms_hrp` (un-ignore) | P2 |
| crates/ms-cli/tests/bughunt.rs | `bughunt_ms_08_cli_repair_message_claims_more_than_8` (un-ignore) P2; `bughunt_ms_04e_combine_to_entropy_entr_has_no_preimage_warning` P3; `bughunt_ms_07b_repair_names_char_as_typed` P4 | P2, P3, P4 |
| crates/ms-codec/tests/bughunt.rs | `bughunt_ms_06_long_hrp_short_data_panics`, `bughunt_ms_08_too_many_errors_bound_is_8`, `bughunt_ms_x1_mixed_case_correction` (un-ignore) and `bughunt_ms_03_non_ascii_read_as_symbol` (re-run) P2; `bughunt_ms_07_codec_non_alphabet_is_invalid_char` P4 | P2, P4 |
| crates/ms-codec/tests/bughunt_t.rs | `bughunt_ms_t1_question_mark_erasure`, `bughunt_ms_t1b_eight_erasures_recovered` (un-ignore) | P4 |
| crates/ms-cli/tests/gui_schema_emits_spec_v7_json.rs | `the_schema_names_every_flag_p2_added_and_the_total_is_70` -> `..._total_is_73` (P5, row P5-22) -> `..._total_is_77` (P6, row P6-24) | P5, P6 |
| crates/ms-cli/tests/bh1119_ms_out_writes.rs | `o1_encode_failed_overwrite_keeps_previous_card`, `o2_hashlock_failed_overwrite_keeps_previous_plate`, `o3_repair_failed_overwrite_keeps_previous_card`, `o6_read_only_directory_refuses_and_keeps_file`, `o7_symlink_out_replaces_target_keeps_link`, `o16_text_encode_out_with_stdout_on_it_still_writes`, `o17_stderr_on_the_out_file_keeps_the_card`, `o21_json_out_with_piped_stdout_writes_both`, `o25_json_failed_overwrite_line_on_stderr_no_envelope`; `o8_stdio_alias_onto_a_file_names_no_state` and `o20_fifo_out_written_directly` unchanged | P5 |
| crates/ms-cli/tests/out_flag_private_write.rs | `an_existing_0644_target_is_tightened_to_0600_and_holds_the_new_artifact`, `out_overwrites_and_leaves_no_stale_tail`, `repair_out_holds_the_corrected_ms1_alone_while_stdout_keeps_the_report` (P5); `out_is_on_exactly_the_three_artifact_verbs` (P6) | P5, P6 |
| crates/ms-cli/tests/single_print.rs | `hashlock_out_and_json_print_the_preimage_once`, `hashlock_out_and_json_card_carries_no_form_of_the_preimage`; the `WARNING` constant in P3 | P3, P5 |
| crates/ms-cli/tests/hashlock_outputs.rs | `random_json_with_out_succeeds`, `the_moved_notices_keep_the_machine_output_contract`; the `ADVISORY` constant in P3 | P3, P5 |
| crates/ms-cli/tests/hashlock_sources.rs | `random_out_refuses_to_overwrite_but_other_sources_overwrite` | P5 |
| crates/ms-cli/tests/output_errors.rs | `full_stdout_after_an_out_file_exits_32_and_keeps_the_file` | P5 |
| crates/ms-cli/tests/exit_codes_constellation.rs | `repair_of_a_corrected_non_card_is_22`, `repair_of_a_share_plate_is_0_or_20` | P4 |
| crates/ms-cli/tests/ms_argv_accept_warn.rs | `argv_ms1_hashlock_out_value_named_json` (P5); `PRIVATE_WARN`, `argv_ms1_inspect_accepted_warned` (P3) | P3, P5 |
| crates/ms-cli/tests/argv_remedy_runs.rs | `the_phrase_stdin_trap_refuses_and_its_remedy_runs` | P3 |
| crates/ms-cli/tests/derive_origin_path_alias.rs | `the_phrase_stdin_remedy_prints_origin_path` | P3 |
| crates/ms-cli/tests/cli_output_class.rs | `byte_parity_advisory_lines`, `ms_inspect_no_output_advisory`, `PRIVATE_KEY_LINE` | P3 |
| crates/ms-cli/tests/bh1119_ms_docs.rs | the README repair example | P7 |
| crates/ms-codec/tests/bch_all_lengths.rs | `raw_wrong_length_fails_closed_every_length` also accepts `NoCardLength` | P2 |
| crates/ms-cli/src/error.rs | `from_ms_codec_every_variant_has_its_class` gains the `NoCardLength` row (exit 2) | P2 |
| crates/ms-cli/tests/f589_stdout_advisory.rs | `the_stdout_advisory_fires_only_when_stdout_carries_material` | P5 |
| crates/ms-cli/tests/f677_help_matches_behaviour.rs | `split_stdout_advisory_fires_only_when_stdout_carries_shares` | P5 |
| crates/ms-cli/tests/split_out_refuses_existing.rs | `json_mode_refusal_is_the_refused_envelope` | P5 |
| crates/ms-cli/tests/stdio_contract.rs | R16-R18, R20-R25 gain `--replace`; R24 per spec section 6; `WARN` (P3); rows file `design/FIX_stdio_contract.rows.tsv` | P3, P5 |
| crates/ms-cli/tests/lint_zeroize_discipline.rs and crates/ms-codec/tests/lint_zeroize_discipline.rs | `ZEROIZE_ROWS`: the Payload row's evidence | P1 |
| crates/ms-cli/tests/hashlock_other_verbs.rs | `unreachable_catch_all_count_is_pinned` | P1 |
| crates/ms-codec/tests/bip39_integration.rs | `bip39_12_word_round_trip_english`, `bip39_24_word_round_trip_english`, `bip39_random_entropy_round_trips_at_all_word_counts` | P1 |
| crates/ms-codec/tests/bip93_cross_format.rs | `bip93_vector_4_payload_round_trips_as_ms_codec_entr` | P1 |
| crates/ms-cli/tests/bh1119_hashlock_emit_record.rs | `bh1119_ms_i4_emit_record_no_card_out_refused_before_write` | P5 |

---

## Test seams

- **stdout is a terminal or a pipe.** The code asks `std::io::IsTerminal` of fd 1 in `src/sink.rs::stdout_is_terminal()` only (`output_errors.rs::only_the_sink_names_stdout` keeps it so).
  Pipe: `std::process::Command::output()` (the default for every test). A file: `Stdio::from(File)`. `/dev/null`: `Stdio::null()`. A terminal: util-linux `script -qec "<command>" /dev/null` (spec T69),
  `#[cfg(target_os = "linux")]`, `\r` stripped from its output; the test is skipped with a printed reason where `script` is not on `PATH`. No environment variable reaches the choice (leg of T01).
- **OS RNG failure.** No test makes the kernel's `getrandom` fail. ms-codec: `encode_shares` is a thin wrapper over a private `encode_shares_with` that takes the fill function; the unit test in `shares.rs`
  (T47) injects a failing fill at the identifier draw and at each defining-share draw (k = 3). ms-cli: a unit test on the `CliError` mapping of `ms_codec::Error::RandomnessUnavailable` (row P2-11) and a codec Display test (P2-12) pin the shared sentence and exit 32.
  The CLI path end to end under a failing `getrandom` (including `hashlock --random`) is not driven by any test.
- **`--out FILE`.** A `tempfile::tempdir()` per test, `current_dir` set to it, relative names in the commands (they print as given). Mode via `std::os::unix::fs::PermissionsExt`. A symlink via `std::os::unix::fs::symlink`
  (a loop: `symlink("dl", "dl")`; a dangling link: a link to a missing name); a directory via `create_dir`; a Unix socket by binding `std::os::unix::net::UnixListener` and keeping it alive for the run; a FIFO via `libc::mkfifo` with a
  reader thread (as `o20_fifo_out_written_directly`); a read-only directory by mode 0500 (skipped as euid 0, as `o6`). `/dev/stdout` with stdout a pipe is the stream case (T67); `> f` redirect cases use `Stdio::from(File)` for stdout.
  The stdin same-file case uses `Stdio::from(File::open(f))` for stdin. A race (a file that appears between the early check and the write) is T58's unit test on the exclusive-write function, not a process test.
- **`mlock`.** T31 reads the existing process-static helpers of `src/mlock.rs` (`attempts_for_test`, `failure_count_for_test`, `page_size_for_test`) and, for the T31 ordering leg, the kernel's `VmLck` of `/proc/self/status` recorded at the scrub (run under nextest: process-wide `VmLck` is only deterministic with one process per test) (no new item in `src/mlock.rs`: it must stay byte-equal to the toolkit's, G6).
  It does not need `RLIMIT_MEMLOCK` to be raised: when the pin fails (page_count 0) the ordering test is skipped with a printed reason; the patch's address assertions still run.
- **stdin in a unit test.** `read_stdin()` becomes a thin wrapper over `read_stdin_from(r: &mut impl Read, is_terminal: bool) -> Result<LockedInput>`; P1-04 calls it with `std::io::Cursor` over `a\n\n` (gives `a\n`), `a\n` (`a`), `a` (`a`), `a\r\n` (`a`). The end-to-end guard is the existing `bh1125_passphrase_control_char.rs` (`TREZOR\n\n` keeps its fingerprint), which must stay green.
- **Fixtures and stdin.** All secrets in tests are signet-only test material (`<PH>`, the zero card). Every command that takes a phrase or hex reads it from stdin or `--in FILE`.
- **Existing `ms-cli` tests that spawn `ms`** use `assert_cmd` or `Command::new(env!("CARGO_BIN_EXE_ms"))`; nothing in this plan reaches a network, a cookie or a real wallet.

---

## Gate

`scripts/plan-gate-daybreak-ms1.sh <stage>` (stages: `filters`, `rows`, `coverage`, `trace`, `changes`, `probes`, `spec`, `all`; no stage or an unknown stage exits 2; `all` runs and prints every stage).
It runs on the base commit's code (a detached worktree under the gate cache), so it keeps its meaning while the build changes the branch.
It does NOT cover: that a printed expected failing output (other than the `probes` it runs) is what the real RED prints; that a test written to a row's description fails for the described reason; the guard rows' mutants;
the spec-sentence-to-row mapping beyond "the quote occurs and the row exists"; wording quality; and anything in section 9 or 10 of the spec.
