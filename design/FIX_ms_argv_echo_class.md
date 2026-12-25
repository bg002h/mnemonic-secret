# FIX: `ms` never prints back the text of an argument it rejected (argv echo class, secret row ms-clap-error-argv-echo-class)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08. Track: small fix (this document, then one build PR, plus its
toolkit manual PR). Class: **A** by judgement (§8). Base: mnemonic-secret origin/master
`9009cd234626f3b3ed8b11017a431bf05d3e2122`; toolkit origin/master `3c0d2abe`. Source that binds: the coordinator's
architect ruling `agent-reports/architect-tools-clap-echo-1208.md` (coordinator repo; its ms parts: "Ruling" 1-3 and 5,
Q1 ms sites, Q2 ms tests and prior rulings (1), (3), (4), Q3 ms rows), and its logs in
`/scratch/cache/arch-tools-clapecho/logs/` (below `L/`). The ruling is the fix, and its patch is the code:
`L/ms-clapecho.patch`, sha256 `d1d00fb3901bb1b16c7ffb42aee59bbf43886c4e8f4be02b1a09d92a7e4fdae2` (matches
`L/patch-sha256.txt`; 23 files, +566/-88). The base has not moved since the patch was made: `git apply --check` of the
patch on 9009cd2 exits 0. Nothing here goes beyond the ruling; the points marked DECIDED are the architect's, each with
its reason. md is not in this document (its own full-track design); mk has its own FIX document.

## 1. The defect (every cite file:line@9009cd2)

`ms` prints argument text back in errors, so a secret typed in the wrong place (a phrase as a verb, a phrase as a flag
value, a path that is really a phrase) reaches the terminal, scrollback and any captured log. The argv guard
(`crates/ms-cli/src/argv_guard.rs`) refuses only what it classifies; everything else reaches one of these sites:
- `crates/ms-cli/src/main.rs:285-297`: clap's own error (`e.print()`), e.g. `error: unrecognized subcommand
  'zqhunter2abandon'`, `error: unexpected argument '--<text>' found`, `error: invalid value '<text>' for '--network
  <NETWORK>'`.
- `crates/ms-cli/src/argv_guard.rs:740-743` (`flag_path`): every `--in P` / `--out P` message prints the path as typed
  (`failed to read --in P`, `--out P already exists; …`, `--out P and standard output are the same file …`, `the input
  is empty (--in P)`, `cannot read from both --in P and the argument channel …`, `--in P held no shares …`, `repair:
  --out P was not written …`; callers parse.rs:75,91,128, cmd/combine.rs:85,98, out.rs:92,103, cmd/repair.rs:281).
- `crates/ms-cli/src/out.rs:64-82` (`write_failure`): `ms: cannot write the output: P: <error>. P is unchanged.`
- `crates/ms-cli/src/format.rs:68-70` (`parse_separator`) and `crates/ms-cli/src/cmd/hashlock.rs:151-160`
  (`parse_kind`): the value parser's reason quotes the value (`invalid separator "<text>"`, `unknown hash kind "<text>"`).
- `crates/ms-cli/src/cmd/encode.rs:362-366`: the `--in` hex note's sentence names the path (`If P holds hex entropy`).

Measured (L/ms-red-noecho.log, the §5 test file on the base): 105 of 105 phrase-shaped rows and 504 of 504 random rows
print the argument back.

## 2. Behaviour (normative texts are the spec delta §3 and the wording rows §10; all are the patch's printed texts)

1. **A clap parse error** goes through the new `crates/ms-cli/src/clap_text.rs` (`clap_error_text`, the me MBG-W7 /
   toolkit `clap_error_text` family): the kind, `at position <i>` (argv as typed, `ms` is 0), only declared names; a
   typed value is `(not echoed)`; a parser's fixed reason survives only as a `clap_text::Reason` that never quotes the
   value; clap's tip only when it names declared names; clap's Usage line and footer kept. MissingRequiredArgument and
   ArgumentConflict keep clap's own text (grammar only). Exit 64 unchanged. When the argv guard substituted the argv (an
   override or an ms1 token), no position is given (`error: unexpected argument (not echoed)`): positions would count a
   different argv than the one typed. The guard's own refusals (exit 8) and texts are unchanged. (MSE-W1.)

   The position is that of the token clap rejected: `argv_position` re-parses the shortest prefix of the argv that clap rejects with the same kind and the same quoted texts, so a token that repeats an earlier one (`ms vectors vectors`, `--shares 3 3`) is named at its own place, not at the first copy (FIX review I1; code and row: `design/FIX_ms_argv_echo_class.I1.patch`, applied after the architect patch).
2. **A file is named by its flag**: `flag_path` returns `the --in file` / `the --out file` (a warned value keeps its
   warned name). The state sentence becomes `. It is unchanged.` (MSE-W2.)
3. **A value parser's reason does not quote the value**: `invalid separator; expected \`space\` (or the literal " ")`,
   `unknown hash kind: expected sha256, hash256, ripemd160 or hash160 (lowercase; case is rejected, never folded)`.
   (MSE-W3.)
4. `sink.rs`'s `eprint!` macro is now used (main's clap path), so it can no longer reach std's.

Holder-visible texts that change (old -> new; `P` is the path as typed):

| site | old | new |
|---|---|---|
| clap, unknown verb | `error: unrecognized subcommand 'X'` | `error: unrecognized subcommand at position 1 (not echoed)` |
| clap, unknown flag | `error: unexpected argument '--X' found` | `error: unexpected argument at position <i> (not echoed)` |
| clap, a flag that another verb declares (`ms derive --out=x`) | (the same) | `error: unexpected argument '--out' found` (the declared name is kept; no position) |
| clap, bad value | `error: invalid value 'X' for '--network <NETWORK>'` | `error: invalid value for '--network <NETWORK>' at position 3 (not echoed)` |
| --separator | `… invalid separator "X"; expected …` | `… (not echoed): invalid separator; expected \`space\` (or the literal " ")` |
| --kind | `… unknown hash kind "X": expected …` | `… (not echoed): unknown hash kind: expected sha256, hash256, ripemd160 or hash160 (lowercase; case is rejected, never folded)` |
| --in read | `error: failed to read --in P: <io error>` | `error: failed to read the --in file: <io error>` |
| --in empty | `the input is empty (--in P)` | `the input is empty (the --in file)` |
| --in + argument | `cannot read from both --in P and the argument channel …` | `cannot read from both the --in file and the argument channel …` |
| combine --in | `cannot read shares from both --in P …` / `--in P held no shares …` | `… the --in file …` / `the --in file held no shares …` |
| --out write | `ms: cannot write the output: P: <error>. P is unchanged.` | `ms: cannot write the output: the --out file: <error>. It is unchanged.` |
| --out exists | `error: --out P already exists; …` | `error: the --out file already exists; …` |
| --out = stdout | `error: --out P and standard output are the same file …` | `error: the --out file and standard output are the same file …` |
| repair --out | `repair: --out P was not written: …` | `repair: the --out file was not written: …` |
| encode hex note | `If P holds hex entropy, use the hex channel:` | `If the --in file holds hex entropy, use the hex channel:` |

Kept on purpose (DECIDED by the architect, ruling 2: "The path is kept only in a success line naming a file the tool
wrote and in a printed command that must run as printed"):
- **DECIDED** (architect): the encode hex note's printed command `ms encode --hex - < '<path>'` keeps the path, because
  it must run as printed (a warned `--in` value still prints the placeholder, as today). These are the 25 remaining
  rows of the architect's help-derived probe (architect Q3 table).
- **DECIDED** (architect): hashlock's success line `written to <FILE>` (cmd/hashlock.rs:540,609,611) keeps the path:
  it names a file `ms` wrote.
- **DECIDED** (architect, ruling 5): values already parsed as their public type and single-character diagnostics are out
  of the class.

Usability lost (L/usability.md): the typed word, an undeclared flag's spelling, a bad value, a path as typed. Kept:
position, tip, usage, flag name, fixed reason, `[possible values: …]`, every exit code (doc rows: 61, 0 rc or stdout
diffs; L/doc-compare-ms.txt).

## 3. Spec delta (`design/SPEC_ms_cli_v0_1.md`)

One sentence changes, at `design/SPEC_ms_cli_v0_1.md:588@9009cd2` (the patch's own hunk; no other SPEC_ms* sentence
quotes a changed text: grep of design/SPEC_*.md, MIGRATION.md and README.md for the old texts finds only this line).

OLD:

> Two errors are printed on stderr in both modes and never as an envelope. A failed `--out` write prints `ms: cannot write the output: <FILE>: <error>`, followed by `. <FILE> is unchanged.` (its bytes; io-lib may have set its mode to 0600) or `. Nothing was written.` when a second look at FILE confirms it, and exits 32 (the constellation's failed-write contract, T6; IO). `--out` naming the same file as standard output prints `error: --out <FILE> and standard output are the same file ...` and exits 8 (REFUSED): stdout is FILE, so an envelope would be written into it.

NEW:

> Two errors are printed on stderr in both modes and never as an envelope. A failed `--out` write prints `ms: cannot write the output: the --out file: <error>`, followed by `. It is unchanged.` (its bytes; io-lib may have set its mode to 0600) or `. Nothing was written.` when a second look at FILE confirms it, and exits 32 (the constellation's failed-write contract, T6; IO). `--out` naming the same file as standard output prints `error: the --out file and standard output are the same file ...` and exits 8 (REFUSED): stdout is FILE, so an envelope would be written into it. No error prints a path or any other argument's text: clap's errors name an argument by its position, with "(not echoed)" (MSE-W1), a file is named by its flag (MSE-W2), and a value parser's reason is kept only when it does not quote the value (MSE-W3; architect tools-clap-echo-1208).

Not changed (DECIDED, coordinator Q2): `design/SPEC_ms_v0_2_kofn.md:85` and toolkit `43-ms.md:44` ("refused …, naming it") stay true: the refusal names the file as "the --out file". CHANGELOG: `CHANGELOG.md`, under `## ms-cli [Unreleased]` (coordinator Q1), add a `### Changed` heading and the bullet: `- **Usage and file errors no longer print argument text** (MSE-W1..W3). A usage error names the argument's position, not its text; a file error names the file by its flag. Exit codes are unchanged.`

Prior rulings this changes (architect Q2; each superseded by the architect's ruling for the texts above):
- (1) ms R8-5 (`agent-reports/architect-secmn-stops-ms-1206.md:85`, "r8_5 is a control: an ordinary path is still
  shown") and `in_flag_six_verbs` ("the refusal must name the path it could not read"): the path is no longer shown.
- (3) bh1119 out-writes `<FILE>: <error>` / `<FILE> is unchanged.` (`design/FIX_bughunt1119_ms_out_writes.md:53,63,95,96`,
  architect 1124 s2): now `the --out file: <error>` / `It is unchanged.`
- (4) `design/FIX_ms_argv_1130.md:206-212` clap texts after guard substitution (`error: unexpected argument '-' found`,
  `invalid value '-' for '--account <ACCOUNT>'`, `unrecognized subcommand '-'`): now position-free `(not echoed)` texts.

## 4. Lockstep: toolkit manual (`mnemonic-toolkit`, `docs/manual/src/40-cli-reference/43-ms.md`, master `3c0d2abe`)

The OLD text is verbatim at 43-ms.md:933@3c0d2abe (checked: `grep -F` count 1, line 933; toolkit origin/master has not
moved since the architect's check). It is the last sentence of line 933. Exact old/new from L/manual-lockstep.md:

OLD:

> A write error on an `--out` file prints `ms: cannot write the output: <FILE>: <error>` and exits 32; the line ends `. <FILE> is unchanged.` or `. Nothing was written.` when ms can see that is so.

NEW:

> A write error on an `--out` file prints `ms: cannot write the output: the --out file: <error>` and exits 32; the line ends `. It is unchanged.` or `. Nothing was written.` when ms can see that is so. An error names a file by its flag and never prints the text of an argument it rejected (`error: unrecognized subcommand at position 1 (not echoed)`).

No other line of 43-ms.md quotes a changed text (architect's grep list in L/manual-lockstep.md:21-23; re-checked here
for `are the same file`, `already exists`, `holds hex entropy`, `failed to read`, `the input is empty`: :803 only, the pair above). The builder opens the
toolkit PR beside the ms PR. No flag changes, so mnemonic-gui's ms schema mirror does not change. Consumers: no match of
the old texts in mnemonic-toolkit, mnemonic-gui or refugium-wallet (architect Q2).

Second pair (FIX review I2; old text `grep -c -F` = 1 at 3c0d2abe): OLD (43-ms.md:803, a substring) `` or empty input (`error: the input is empty (stdin)`, or `(--in FILE)`). `` NEW `` or empty input (`error: the input is empty (stdin)`, or `(the --in file)`). ``.

## 5. RED rows (`crates/ms-cli/tests/no_argv_echo.rs`, new, 3 tests; names are the rows)

Command for each: `cargo nextest run --locked -p ms-cli --test no_argv_echo <name>`. Results cited from the architect's
runs (base 9009cd2 with the test file added: L/ms-red-noecho.log; patched tree: L/ms-green-noecho.log); not re-run.

| row | what it pins | RED on 9009cd2 | GREEN on the patch |
|---|---|---|---|
| `an_error_names_the_position_or_the_flag_and_never_the_text` | 9 exact rows (below) | FAIL at its first row: left `"error: unrecognized subcommand 'zqhunter2abandon'\n\nUsage: ms <COMMAND>\n\nFor more information, try '--help'.\n"`, right `"error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: ms <COMMAND>\n\nFor more information, try '--help'.\n"` (log :23-24) | PASS |
| `phrase_shaped_arguments_are_never_printed_back_in_any_slot` | 5 phrase forms x 21 slots = 105 rows: no echo (the whole token, or any 12 characters of it in a row, case-insensitive), rc != 0, no file written | FAIL `105 of 105 rows` (log :43), e.g. `ms {T} … rc Some(64), echoed true … error: unrecognized subcommand 'abnadon abandon …` | PASS |
| `no_argument_ms_rejects_is_printed_back` | 24 xorshift tokens (seed `0x1208c1a9ec41`) x 21 slots = 504 rows, same checks | FAIL `seed 0x1208c1a9ec41: 504 of 504 rows` (log :167) | PASS |
| `a_repeated_token_is_named_at_its_own_position` (FIX review I1; in `FIX_ms_argv_echo_class.I1.patch`) | first stderr line: `vectors vectors` -> position 2; `split --threshold 2 2` -> 4; `encode --separator space --hex - space` -> 6; `help help help` -> `unrecognized subcommand at position 3`; control `derive --network mainnet --account zz derive` -> `invalid value for '--account <ACCOUNT>' at position 5 (not echoed): invalid digit found in string` | FAIL on the architect patch: left `position 1`, right `position 2` (reviewer, /scratch/cache/rv-ms-clapecho/red.log) | PASS (workspace 1007 passed, 21 skipped; green.log) |

RED summary line: `Summary [ 0.713s] 3 tests run: 0 passed, 3 failed, 0 skipped`. GREEN: `3 tests run: 3 passed, 0
skipped`.

The exact rows of `an_error_names_the_position_or_the_flag_and_never_the_text` (stderr in full; `F` is
`\nFor more information, try '--help'.\n`):

| argv | rc | stderr |
|---|---|---|
| `zqhunter2abandon` | 64 | `error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: ms <COMMAND>\n` + F |
| `aba aba aba aba aba aba aba aba aba aba aba abo` (one argument) | 64 | the same |
| `decod` | 64 | `error: unrecognized subcommand at position 1 (not echoed)\n\n  tip: some similar subcommands exist: 'encode', 'decode'\n\nUsage: ms <COMMAND>\n` + F |
| `derive --network zqhunter2` | 64 | `error: invalid value for '--network <NETWORK>' at position 3 (not echoed)\n  [possible values: mainnet, testnet]\n` + F |
| `encode --separator <phrase> --hex -` | 64 | `error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; expected \`space\` (or the literal " ")\n` + F |
| `hashlock --random --kind zqhunter2` | 64 | `error: invalid value for '--kind <KIND>' at position 4 (not echoed): unknown hash kind: expected sha256, hash256, ripemd160 or hash160 (lowercase; case is rejected, never folded)\n` + F |
| `decode --in zqhunter2.txt` | 32 | `error: failed to read the --in file: No such file or directory (os error 2)\n` |
| `hashlock --random --no-engraving-card --out nodir/zqhunter2` | 32 | `ms: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n` |
| `encode` | 64 | `error: the following required arguments were not provided:\n  <--phrase <PHRASE>\|--hex <HEX>\|--in <FILE>>\n\nUsage: ms encode <--phrase <PHRASE>\|--hex <HEX>\|--in <FILE>>\n` + F |

The 21 slots (`{T}` the argument): `{T}`, `help {T}`, `--{T}`, `encode --{T}`, `encode --hex - --separator {T}`, `encode
--hex - --language {T}`, `encode --hex - --group-size {T}`, `derive --network {T}`, `derive --account {T}`, `derive
--origin-path {T}`, `derive --json={T}`, `split --hex - --threshold {T} --shares 3`, `hashlock --random --kind {T}`,
`hashlock --random --no-engraving-card --out nodir/{T}`, `decode --in {T}`, `decode --in nodir/{T} --json`, `inspect
--in {T}`, `verify --in {T}`, `combine --in {T}`, `repair --in {T}`, `derive --in {T} --json`.

Test data: public BIP-39 words and random tokens only; no seed is derived.

## 6. The tests that change (the architect's 12 files are the floor; every function named)

- `crates/ms-cli/tests/no_argv_echo.rs`: NEW, the three rows of §5.
- `allow_argv_secret.rs`: `an_unrelated_parse_error_never_echoes_the_admitted_value` (`--nosuchflag` is no longer named;
  pins `error: unexpected argument (not echoed)`).
- `argv_guard_cross_product.rs`: `a_filename_containing_the_hrp_is_still_accepted` (pins `failed to read the --in file: `
  instead of the file name).
- `bh1119_argv_substitute.rs`: `argv_sub_after_dashdash_still_substituted`, `argv_sub_flag_match_is_exact` (`error:
  unexpected argument (not echoed)\n`), `argv_sub_non_path_value_still_substituted` (`invalid value for '--account
  <ACCOUNT>' (not echoed)`).
- `bh1119_ms_out_writes.rs`: helpers `e27` and `same` lose the path (`the --out file`); so every caller's pin changes:
  `o1`, `o2`, `o3`, `o4_absent_target_failed_write_leaves_nothing`, `o8_stdio_alias_onto_a_file_names_no_state`,
  `o9_create_new_failed_write_text`, `o9c_random_preimage_failed_write_leaves_nothing`, `o25_json_failed_overwrite_line_on_stderr_no_envelope`
  (via `e27`; `o1`/`o2`/`o3`/`o8`/`o25` also `. It is unchanged.`), `o10`-`o15`, `o19`, `o22`-`o24` (via `same` /
  `refused_same`), `o5_missing_directory_text_and_exit`, `o6_read_only_directory_refuses_and_keeps_file`,
  `o18_split_out_with_stdout_on_it_refused_as_existing` (literal texts).
- `cc1205_ms3_hashlock_fsync.rs`: helper `assert_failed_closed` (the --out file), used by
  `cc1205_ms3_hashlock_random_no_fsync_{dir,file,split}_sync_failure_prints_no_{digest,digest,share}`.
- `hashlock_outputs.rs`: `separator_is_refused_exactly_as_encode_refuses_it` (the reason is split after `(not echoed): `).
- `hashlock_sources.rs`: `random_out_refuses_to_overwrite_but_other_sources_overwrite` (pins `the --out file already
  exists` and that the path is absent).
- `in_flag_six_verbs.rs`: `a_missing_in_file_names_the_flag_and_does_not_fall_back_to_stdin` (then `a_missing_in_file_names_the_path_and_does_not_fall_back_to_stdin`) (pins `failed to read the
  --in file: ` and that the path is absent; the name is kept, see §11).
- `ms_argv_accept_warn.rs`: `argv_ms1_encode_not_taken`, `argv_ms1_second_positional_not_taken`,
  `argv_ms1_repair_positional_not_taken`, `argv_ms1_vectors_not_taken`, `argv_ms1_flag_value_not_taken`,
  `argv_ms1_no_verb_not_taken` (exact `error: unrecognized subcommand (not echoed)\n\n  tip: a similar subcommand exists:
  'gui-schema'\n\nUsage: ms <COMMAND>\n…`), `argv_ms1_mistyped_verb_not_taken` (position given on the unsubstituted run,
  none after substitution), `argv_ms1_out_value_hex_note_placeholder`, `ctl_plain_paths_keep_quoted_form` (`the --in
  file holds hex entropy, use the hex channel:`).
- `secmn_ms_stops_1206.rs`: `r8_5_override_ordinary_in_path_named_by_flag` (then `r8_5_override_ordinary_in_path_shown`) (pins `error: failed to read the --in file: ` and that
  `nosuch` is absent; the name is kept, see §11).
- `split_out_refuses_existing.rs`: helper `refusal` (the --out file), used by `assert_refused` (8 tests) and
  `json_mode_refusal_is_the_refused_envelope`; `a_missing_parent_directory_is_a_write_failure_32`,
  `hashlock_random_refusal_text_names_the_flag` (then `hashlock_random_refusal_text_is_unchanged`) (literal texts).
- Unit tests in src: `cmd/split.rs` `write_shares_refuses_a_file_that_appeared_after_the_check`; `out.rs`
  `second_look_tests::unchanged_is_claimed_for_an_untouched_file` (`. It is unchanged.`).
- The build also applies `design/FIX_ms_argv_echo_class.I1.patch` after the architect patch (FIX review I1): `clap_text.rs` `argv_position` and one new test in `no_argv_echo.rs`.

## 7. Build gate (the builder's PR)

Apply `L/ms-clapecho.patch` (check its sha256 first) on this branch, test first: add `no_argv_echo.rs` alone and see the
three rows fail as in §5, then the rest of the patch. Full CI of `.github/workflows/rust.yml`, locally (cargo env
standard, pin 1.85.0, `--locked`, nextest, never `--release`): fmt (`+1.95.0`), clippy (`-p ms-cli --all-targets`,
`-p ms-codec --all-targets`, workspace, `-D warnings`), test-ms-codec, test (nextest; the architect saw 1006/1006, 21
skipped), doc, the `#[ignore]` jobs history-purge (8/8), the_decline (6/6) and g6-invariant (2/2, SIBLING_REPO_PATH =
toolkit), `ci/code-docs-check.sh` and its test, `ci/bh1119-doc-lint.test.sh`, docs-only test; the other legs (macOS,
musl, FreeBSD, miri, release-mlock, fuzz) as green CI on the head. Architect's results on the same patch:
L/ms-suite-green.log, L/ms-clippy*.log, L/ms-doctest.log, L/ms-ign-*.log.

## 8. Review class

`coordinator/scripts/review-class.sh` on a scratch commit of the patch over 9009cd2: C (10 src files), D (12 test files +
the spec). The script's class-A path list is mnemonic-refugium's, so it cannot see ms's printed strings. Class **A** by
judgement (override upward): every changed line is holder-facing error text, and the change closes a secret row. The
review reads the §2 table against the binary, probes slots beyond §5's 21 (a phrase as each declared flag's value,
after `--`, with `--json`), and confirms the guard-substitution path gives no position.

## 9. Build order, open questions

- ms is independent of mk and md (architect: ms, then mk, then md; ms and mk can run in parallel). The ms PR lands with
  its toolkit manual PR (43-ms.md:803 and :933).
- Decided by the coordinator 2026-12-08: (Q1) the CHANGELOG bullet in §3; (Q2) the two "naming it" sentences stay (§3).

## 10. Proposed WORDING_REVIEW rows (verbatim from L/wording-rows.md; appended to mnemonic-refugium `design/WORDING_REVIEW.md` after the PR lands, by direct push)

### FIX_tools_clap_echo, ms (3 wordings, MSE-W1..W3; Claude Opus 5.5 claude-opus-5-5, 2026-12-08)
- **MSE-W1** (ms clap parse error, any kind; source: coordinator agent-reports/architect-tools-clap-echo-1208.md Q1; status: DECIDED by the architect, 2026-12-08; family: me MBG-W7, toolkit clap_error_text): > "error: unrecognized subcommand at position 1 (not echoed)" / "error: invalid value for '--network <NETWORK>' at position 3 (not echoed)" + "  [possible values: …]" / "error: unexpected argument at position <i> (not echoed)"; clap's tip only when it names a declared name ("  tip: some similar subcommands exist: 'encode', 'decode'"); clap's Usage line and "For more information, try '--help'." kept. Position counted on argv as typed, `ms` is 0; omitted when the argv guard substituted the command line.
- **MSE-W2** (ms file named by its flag, read and write errors and refusals; same source and status): > "error: failed to read the --in file: <io error>" / "ms: cannot write the output: the --out file: <io error>. It is unchanged." (or ". Nothing was written.") / "If the --in file holds hex entropy, …" (the printed command keeps the path, so it runs as printed).
- **MSE-W3** (ms value parser reasons that quoted the value; same source and status): > "invalid separator; expected `space` (or the literal \" \")" / "unknown hash kind: expected sha256, hash256, ripemd160 or hash160 (lowercase; case is rejected, never folded)" (shown after MSE-W1's "(not echoed): ").

## 11. Proposed FOLLOWUPS lines (listed, not committed; `followups-lint.py` rc 0)

- [ms-clapecho-test-names-say-path] status=open grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: after the argv echo fix (FIX_ms_argv_echo_class) three ms-cli test names still say a path is shown or a text is unchanged (in_flag_six_verbs::a_missing_in_file_names_the_path_and_does_not_fall_back_to_stdin, secmn_ms_stops_1206::r8_5_override_ordinary_in_path_shown, split_out_refuses_existing::hashlock_random_refusal_text_is_unchanged) while their bodies pin the flag name; rename when next touched.
- [ms-kofn-spec-split-out-exit] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: design/SPEC_ms_v0_2_kofn.md:85 says an existing `ms split --out FILE` is refused "with exit 64"; split_out_refuses_existing::json_mode_refusal_is_the_refused_envelope pins exit 8 (REFUSED); the spec sentence is stale.

The architect's toolkit line `[tk-manual-clapecho-lockstep]` (owed-to-build, repo=toolkit) is closed by this build's
toolkit PR for its ms part (43-ms.md:933).

## 12. Closing secret row

`SECRET id=ms-clap-error-argv-echo-class grade=I repo=mnemonic-secret at=crates/ms-cli/src/main.rs:290@9009cd2`: closed
by the build PR of this document (the patch above); the closing report names the merge sha.
