# FIX: `ms hashlock --hashlock-phrase -` reads stdin, like every other secret flag (ms-3)

> Superseded note (2026-12-24): what this document says about turning terminal echo off for seed reads is replaced by `design/FIX_seed_visible.md`.

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-01. Small-fix track. Base: `origin/master` `de97a03` (ms-cli
0.22.0). Item row: `coordinator/handoffs/dead-code-sweep-handoff-1201.md` L107 (ms-3, grade M: "`--hashlock-phrase-stdin`
is the one secret flag where `-` isn't stdin (deliberate refusal)").

Binding source (Brian, `coordinator/memory/brian-pr-rulings-1129.md` L115):

> - ms-3: `ms hashlock --hashlock-phrase -` reads stdin like every other secret flag; `--hashlock-phrase-stdin` stays as an equivalent.

This supersedes the operator ruling L27 recorded in `design/SPEC_ms_hashlock.md` L24-L25 ("`--hashlock-phrase -`
refused — kept"), which was the H1 plan's controller default (R0 r0 fidelity I-10).

Every "today" statement was measured on a debug build of `de97a03` (`cargo build --locked -p ms-cli`, cargo 1.85.0).
To find the tests that change, a throwaway prototype of rules D1-D4 was applied, the suite run, and the prototype
reverted, not committed (kept outside the repo as a reference only:
`/scratch/cache/ms-fix-hashlock-dash-1201-runs/proto.diff`, sha256
`53601019c26dbb462993d12c978f1517cc1e7a2ebd29e3959bc89f7d6f65a589`). That diff has D1-D3 and the `is_channel` half
of D4 only; D4's flag-shape half (section 4, D4) was measured on a second prototype, the same diff plus the two
`whole == "--passphrase"` tests in `argv_guard.rs:743-752` widened to `--hashlock-phrase` (`proto2.diff` in the same
directory, sha256 `b5012efee511c5207a2b54d95b5d1d168dd5ee489374db24aa379b7b0bc6124a`). Base suite: `941 tests run:
941 passed, 22 skipped`. Both prototypes: `941 tests run: 939 passed, 2 failed, 22 skipped`, the same two failures
(section 5). The raw runs are in the same directory (`master-rows.txt`,
`proto-rows.txt`, `proto-identity.txt`, `proto-suite.log`, `base-suite.log`).

## 1. Summary

Today `--hashlock-phrase -` exits 64 with `--hashlock-phrase - is not a channel; to read the phrase from stdin use
--hashlock-phrase-stdin`. After this fix it reads the phrase from stdin through the same reader as
`--hashlock-phrase-stdin`, and every output (stdout, stderr, exit code, the `--json` object including `source`) is
byte-identical to that flag's. Two stdin consumers stay refused by the verb's existing one-source rule. The argv
guard's stdin test and flag-shape test for `--hashlock-phrase` become exact (untrimmed), as they already are for
`--passphrase` (D4), which closes a measured hole: `--hashlock-phrase ' -'` today derives a preimage from the
two-byte phrase ` -` at exit 0 without
`--allow-argv-secret`.

**Funds and safety aspect.** The hashlock preimage X is a function of the phrase bytes. Both spellings must hand the
derivation the same bytes, or a wallet's hash commitment is to a preimage the operator cannot reproduce with the
other spelling. Row HD-A pins that X, the `hash:` record, the ms1 plate string on the card and the `--json` object
are byte-identical between `--hashlock-phrase -` and `--hashlock-phrase-stdin` over seven stdin inputs (LF, CRLF, no
newline, two newlines, edge spaces, empty, a non-UTF-8 byte) and both methods. No new derivation code: the `-` arm
calls the existing
`read_phrase_stdin` (`crates/ms-cli/src/hashlock_phrase.rs:106@de97a03`).

## 2. Today (measured on `de97a03`)

The refusal, `crates/ms-cli/src/cmd/hashlock.rs:218-227@de97a03` (inside `derive`, L210):

    // A bare `-` here is NOT admitted material (the guard passes
    // it through untouched) and would otherwise derive from the
    // one-byte phrase "-". Every other secret flag treats `-` as
    // stdin; this verb has a dedicated flag for that, so name it.
    // CONTROLLER DEFAULT (spec §4.1 is silent; R0 r0 fidelity I-10).
    _ if args.hashlock_phrase.as_deref() == Some("-") => { return Err(CliError::Usage("--hashlock-phrase - is not a channel; to read the phrase from stdin use --hashlock-phrase-stdin" ...

Exit code 64 (`CliError::Usage`). Text mode: `error: --hashlock-phrase - is not a channel; to read the phrase from
stdin use --hashlock-phrase-stdin`. `--json`: `{"schema_version":"1","error":{"kind":"Usage","message":"--hashlock-phrase
- is not a channel; to read the phrase from stdin use --hashlock-phrase-stdin","exit_code":64,"details":null}}`. Both
spellings `--hashlock-phrase -` and `--hashlock-phrase=-` reach it, with and without `--allow-argv-secret`.

The source label, `hashlock.rs:289-293@de97a03`: `"phrase (argv, admitted)"` for the argv source, `"phrase (stdin)"`
for `--hashlock-phrase-stdin`. It is printed on the card and is the `--json` `source` field.

The guard, `crates/ms-cli/src/argv_guard.rs:120-126@de97a03`: `is_channel` is `passphrase_input::is_channel_value`
(exact `-`, or `@env:`) on `--passphrase`, and `raw.trim() == "-"` on every other secret flag, `--hashlock-phrase`
included. So `--hashlock-phrase ' -'` passes the guard as the stdin channel, clap hands `" -"` to the verb, the refusal
arm does not match (`" -" != "-"`), and the verb derives from the literal two bytes ` -` with the label `phrase (argv,
admitted)` though nothing was admitted (measured: `hash:d8cf8c3c...e7bdd3`, `phrase_chars` 2, exit 0).

The tests that pin the refusal: `crates/ms-cli/tests/hashlock_sources.rs:431-447@de97a03`
`hashlock_phrase_dash_is_refused_naming_the_stdin_flag`, and the `-` sub-case at L499-L514 of
`an_omitted_phrase_value_does_not_swallow_the_next_flag` (L460-L535).

The spec: `design/SPEC_ms_hashlock.md` L24-L25 (ruling L27), the §4.1 table row L314, and the two-source paragraph
L320-L323.

## 3. The siblings copied (each case decided by one)

| case | sibling copied | the rule |
|---|---|---|
| what `-` means | `--passphrase -`: "stdin, byte-identical to `--passphrase-stdin`" (`crates/ms-cli/src/passphrase_input.rs:10@de97a03`; classifier L96-L111) | `--hashlock-phrase -` is byte-identical to `--hashlock-phrase-stdin` |
| trailing newline, CRLF, no newline, terminal prompt and echo-off | `--hashlock-phrase-stdin` itself: `read_phrase_stdin` (`hashlock_phrase.rs:106-114`), exactly one `\r?\n` stripped (`hashlock_phrase.rs:56-64`) | the `-` arm calls `read_phrase_stdin`; nothing else reads stdin |
| empty stdin | `--hashlock-phrase-stdin` with empty stdin: exit 2, `error: the hashlock phrase is empty` (measured; `PhraseRefusal::Empty`, `hashlock_phrase.rs:39`) | same. NOT the passphrase's empty-is-allowed-with-warning rule (F-687b): a hashlock phrase has no empty default, and the verb's own stdin channel already refuses it |
| `-` with `--hashlock-phrase-stdin` | the verb's one-source rule, `pick_source` (`hashlock.rs:164-194`), exit 64; `--passphrase -` with `--passphrase-stdin` is also refused before any read (clap `conflicts_with`, `derive.rs:77`) | unchanged: `error: --hashlock-phrase and --hashlock-phrase-stdin were both given; exactly one source: ...`, exit 64, in either order |
| `-` with another stdin reader (`--hex -`, positional `-`, `--in FILE`) | the same `pick_source` rule (spec L320-L323: "including the two that contend for the same stream"); the cross-verb house text `cannot read both ... from stdin (one stdin per invocation)` (`derive.rs:458-464`) is for verbs whose two readers are not alternative sources | unchanged: the two-source refusal, exit 64, naming `--hashlock-phrase` |
| `-` under `--allow-argv-secret` | `--passphrase -` under the allow flag is stdin (`passphrase_input.rs:99-108`: `admitted` absent, value `-`) | stdin. An admitted value (`--allow-argv-secret --hashlock-phrase TEXT`) still wins over the `-` placeholder the guard writes |
| `--hashlock-phrase=-` | the `=` spelling admits what the space spelling admits (spec §6, bh-ms-C2, L564-L565) | stdin, same as the space spelling |
| ` -`, `- `, `-\n` | `--passphrase`: exact `-` only; ` -` is material (`argv_guard.rs:113-119` doc, F-687 fold 1 review M2; `passphrase_input.rs:47-49`) | ` -` is material: refused by the guard without `--allow-argv-secret` (exit 8), admitted verbatim with it. `- ` and `-\n` are refused without the allow flag (exit 8) and, with it, are a flag and not a value (exit 64), as on `--passphrase`. The `=` spelling admits each verbatim (bh-ms-C2). |

## 4. Spec delta (holder-visible behaviour, decided)

Rules:

- **D1.** `--hashlock-phrase -` (also `--hashlock-phrase=-`) with nothing admitted for `--hashlock-phrase` reads the
  phrase through `read_phrase_stdin`, the `--hashlock-phrase-stdin` reader. The refusal arm and its text are removed.
- **D2.** For D1 the source label is `phrase (stdin)`, so the card and the `--json` `source` field match
  `--hashlock-phrase-stdin`. `phrase (argv, admitted)` stays for an admitted argv value.
- **D3.** The two-source refusals are unchanged: `--hashlock-phrase -` counts as `--hashlock-phrase`.
- **D4.** In the argv guard, `--hashlock-phrase` takes both of `--passphrase`'s exact-`-` rules: the stdin test is exactly `-` (byte equality, no trim; `is_channel`, argv_guard.rs:120-126) and the flag-shape test reads the value untrimmed (`value != "-" && value.starts_with('-')`, the F-691 branch at argv_guard.rs:743-747, and its `shown` twin at :752). Every other secret flag keeps the trimmed tests.

### 4.1 `design/SPEC_ms_hashlock.md` (mnemonic-secret, this repo's PR)

L24-L25, old:

    for a measured flash/boot; the controller flashed nothing); L27 (H1 plan:
    `--hashlock-phrase -` refused — kept). Next: the H1 release.

new:

    for a measured flash/boot; the controller flashed nothing); L27 (H1 plan:
    `--hashlock-phrase -` refused — kept; SUPERSEDED 2026-12-01 by Brian's
    ms-3: `--hashlock-phrase -` reads stdin, §4.1). Next: the H1 release.

L314, old:

    | `--hashlock-phrase TEXT` | the phrase, on argv; joins `SECRET_FLAGS`, so refused without `--allow-argv-secret` (§6) |

new:

    | `--hashlock-phrase TEXT`, or `--hashlock-phrase -` | the phrase, on argv; joins `SECRET_FLAGS`, so refused without `--allow-argv-secret` (§6). Exactly `-` (also `--hashlock-phrase=-`) reads the phrase from stdin, byte-identical to `--hashlock-phrase-stdin` in every output (Brian 2026-12-01, ms-3; supersedes L27) |

L320-L323, old:

    Two sources is exit 64 — for every one of the ten pairs, including the two
    that contend for the same stream (`--hashlock-phrase-stdin` with `--hex -` or
    with `-`). **The phrase has exactly these two channels** (L20); there is no
    third, and an ms1-shaped value handed to either is refused naming `--in`/`-`.

new:

    Two sources is exit 64 — for every one of the ten pairs, including the two
    that contend for the same stream (`--hashlock-phrase-stdin` with `--hex -` or
    with `-`). `--hashlock-phrase -` counts as `--hashlock-phrase`: with
    `--hashlock-phrase-stdin`, `--hex -`, `-` or `--in FILE` it is two sources,
    exit 64, and the refusal names `--hashlock-phrase`. **The phrase has exactly
    these two channels** (L20), argv and stdin, and stdin has two spellings; there
    is no third, and an ms1-shaped value handed to either is refused naming `--in`/`-`.

§6, a third bullet after "The `=` spelling admits what the space spelling admits (bh-ms-C2)" (L564-L565), new:

    - **`-` is exact on `--hashlock-phrase` (ms-3).** The guard treats the value as the stdin channel only when it
      is exactly `-`, as on `--passphrase` (`passphrase_input::is_channel_value`); ` -` is material: refused by the guard without `--allow-argv-secret` (exit 8), admitted verbatim with it. `- ` and `-\n` are refused without the allow flag (exit 8) and, with it, are a flag and not a value (exit 64), as on `--passphrase`. The `=` spelling admits each verbatim (bh-ms-C2). The other secret
      flags keep the trimmed `-`.

§11 "Guard and channels" (L783-L788), append after "`--hashlock-phrase-stdin` at a terminal prints the prompt line.":

    `--hashlock-phrase -` is byte-identical to `--hashlock-phrase-stdin` (stdout,
    stderr, exit, the `--json` object) and `--hashlock-phrase ' -'` is refused
    with exit 8 (rows HD-* of `design/FIX_ms_hashlock_phrase_dash.md`).

### 4.2 `ms hashlock --help` (mnemonic-secret, this repo's PR)

`crates/ms-cli/src/cmd/hashlock.rs:47@de97a03` (the `--hashlock-phrase` doc comment), old:

    The hashlock phrase, on argv. A SECRET channel: refused unless --allow-argv-secret.

new:

    The hashlock phrase, on argv. A SECRET channel: refused unless --allow-argv-secret. `-` reads it from stdin (same as `--hashlock-phrase-stdin`).

DECIDED: the added sentence copies `ms derive --passphrase`'s help (`derive.rs:70-71`: "`-` reads it from stdin
(same as `--passphrase-stdin`)"), so the two secret flags with a stdin twin read alike.

DECIDED, unchanged: the `--hashlock-phrase-stdin` help (L50), the `FIVE_SOURCES` text (L147, which writes `--hex HEX`
without its `-` either), the EXAMPLES block (`main.rs:113`), the exit-status line `EXIT_HASHLOCK` (`main.rs:81`), and
the guard's remedy line `ms hashlock --hashlock-phrase-stdin < phrase.txt` (still correct, and the ruling keeps the
flag). No deprecation note on either spelling: the ruling makes them equivalents.

### 4.3 Removed text

`--hashlock-phrase - is not a channel; to read the phrase from stdin use --hashlock-phrase-stdin` is deleted from
`hashlock.rs` with its comment (L218-L227). After the fix, `grep -rn 'is not a channel' crates/` finds nothing.

### 4.4 `CHANGELOG.md` (mnemonic-secret, this repo's PR), under the next `## ms-cli` section's `### Changed`

    - **`ms hashlock --hashlock-phrase -` reads the phrase from stdin** (Brian 2026-12-01, ms-3), byte-identical to
      `--hashlock-phrase-stdin`, which stays. It was refused (exit 64). The argv guard now reads `--hashlock-phrase`
      exactly as it reads `--passphrase`. `--hashlock-phrase ' -'` (a `-` with a leading space) is a phrase on
      argv: refused without `--allow-argv-secret` (exit 8), admitted verbatim with it; it used to derive from the
      literal two bytes at exit 0 without the allow flag. `--hashlock-phrase '- '` and `--hashlock-phrase $'-\n'`
      are refused without the allow flag (exit 8) and, with it, are a flag and not a value (exit 64), as
      `--passphrase '- '` is.

DECIDED: the version number is the release's, not this FIX's.

## 5. Tests that change

Measured by the prototype (941 run, 939 passed, 2 failed):

1. `crates/ms-cli/tests/hashlock_sources.rs:431-447@de97a03` `hashlock_phrase_dash_is_refused_naming_the_stdin_flag`:
   DELETED. It asserts exit 64 and the stdin-flag name; the prototype ran it to exit 0 (`left: Some(0)` against
   `right: Some(64)`, stderr the "One phrase per policy" note). Its replacements are rows HD-A, HD-A2 and HD-C.
2. `crates/ms-cli/tests/hashlock_sources.rs:499-514@de97a03`, the `-` sub-case inside
   `an_omitted_phrase_value_does_not_swallow_the_next_flag`: `--allow-argv-secret --hashlock-phrase - --no-engraving-card`
   with empty stdin. Prototype: `left: Some(2)`, `right: Some(64)` (L513). New expectation: exit 2 and stderr contains
   `the hashlock phrase is empty`. The comment at L499-L501, old: "`-` is the stdin sentinel (this verb then names
   --hashlock-phrase-stdin, its own controller default)"; new: "`-` is the stdin sentinel (it reads stdin, empty
   here, so the empty-phrase refusal, exit 2)". The test keeps its name.

No other test fails under the prototype, including every argv-guard unit test after D4.

## 6. Lockstep documents

| repo | file:line@sha | old | new | carried by |
|---|---|---|---|---|
| mnemonic-toolkit | `docs/manual/src/40-cli-reference/43-ms.md:414@6617d38c` | `` \| `--hashlock-phrase <TEXT>` \| the phrase on argv — a SECRET channel, refused unless `--allow-argv-secret`; the literal `-` is refused too (use `--hashlock-phrase-stdin`) \| `` | `` \| `--hashlock-phrase <TEXT>` \| the phrase on argv — a SECRET channel, refused unless `--allow-argv-secret`; `-` reads the phrase from stdin, the same as `--hashlock-phrase-stdin` \| `` | a mnemonic-toolkit PR opened with the ms PR (RULES "Builds and tests": printed-text change updates the manual in lockstep); merges when the ms PR merges |
| mnemonic-gui | `src/schema/ms.rs:741-742@ad48009` (a comment, not holder-visible) | `// - The phrase's only private channel is \`--hashlock-phrase-stdin\` (measured:` / `//   \`ms hashlock --hashlock-phrase\` has no \`-\`/\`@env:\` cell), which the` | `// - The phrase's private channel is stdin, as \`--hashlock-phrase-stdin\` or` / `//   \`--hashlock-phrase -\` (ms-3; no \`@env:\` cell), and the planner emits the first (`ChannelKind::STDIN` lists `StdinToggle` before `DashValue`, `src/form/channels/data.rs:59-64@ad48009`; `pick`, `src/form/channels/mod.rs:582-590`); the` | the mnemonic-gui PR that bumps `pinned-upstream.toml` `[ms].tag` to the ms-cli release carrying this fix; it lands after that release |
| mnemonic-gui | `design/measurements/secret-channels/channels.txt:342@ad48009`, `channels.json:968@ad48009` (measured caches) | the `stdin --hashlock-phrase -` cell: `no (exit 64: error: --hashlock-phrase - is not a channel; ...)` | whatever the measurement scripts print against the new binary (expected `OK`); regenerated, never hand-edited | the same pin-bump PR: `regen_check.py` diffs every behavioural cache against the pinned binaries, so the bump is red until they are regenerated |
| mnemonic-gui | `design/measurements/secret-channels/channel_table.json:1363-1374@ad48009` (the derived table; the `ms hashlock --hashlock-phrase` entry lists one channel, `StdinToggle` `--hashlock-phrase-stdin`) | that entry | the entry gains a second channel, `{"kind":"DashValue"}`: `table_build.py:13-14` turns the measured cell `stdin `--hashlock-phrase -`` into a `DashValue` channel. Regenerated by `regen_check.py`, never hand-edited. The GUI still sends `--hashlock-phrase-stdin` only, because the planner order above prefers `StdinToggle` | the same pin-bump PR: `channel_table.json` is in `DERIVED` (`regen_check.py:23`), so the bump is red until it is regenerated too |

Unchanged, checked: the GUI manual (`mnemonic-toolkit` `docs/manual-gui/src/60-ms/6c-hashlock.md:53-58`, `:14-17`;
`docs/manual-gui/src/10-foundations/14-secret-handling.md:196-199`, `:357-359`) describes what the GUI sends
(`--hashlock-phrase-stdin`) and its own refusal of a typed `-`; the GUI schema help (`src/schema/ms.rs:765-768`) is the
GUI's own rule. DECIDED: the GUI keeps sending `--hashlock-phrase-stdin` (the ruling keeps it as an equivalent), so no
holder-visible GUI text changes.

## 7. RED rows

Twelve rows are in `crates/ms-cli/tests/hashlock_sources.rs`; HD-E is in `crates/ms-cli/tests/echo_off_at_terminal.rs`
(it needs the file's `on_pty`). Each test function carries its row name. `PH` is the test phrase
`correct horse battery staple` (the file's `PHRASE`, L6; not a seed). Commands below were run on `de97a03`; the "after"
column was measured on the prototype. Each row names the mutation that kills it.

| row / test function | command | on `de97a03` (pasted) | after | kills |
|---|---|---|---|---|
| HD-A `hd_a_dash_reads_stdin_byte_identical` | for stdin in {`PH\n`, `PH\r\n`, `PH`, `PH\n\n`, ` PH \n`, empty, `PH\xff\n`} and extra in {none, `--json --emit-record`, `--method sha256`}: `ms hashlock --kind sha256 --hashlock-phrase - <extra>` against `ms hashlock --kind sha256 --hashlock-phrase-stdin <extra>`; assert stdout, stderr and exit equal | `error: --hashlock-phrase - is not a channel; to read the phrase from stdin use --hashlock-phrase-stdin`, exit 64 (stdin flag: `hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12`, exit 0; for `PH\xff\n`: the printable-ASCII refusal above, exit 2) | 21 of 21 IDENTICAL (exits 0, or 2 for `PH\n\n`, empty and `PH\xff\n`; the last is `error: the hashlock phrase must be printable ASCII (bytes 0x20..0x7E); byte 0xff at position 28 is not ...` on both spellings) | the refusal arm kept; `-` derived from the literal byte `-`; label left `phrase (argv, admitted)` (the `--json` `source` differs); a second reader that strips differently; a reader that decodes the stream as UTF-8 before the phrase rule |
| HD-A2 `hd_a2_dash_empty_stdin_is_the_empty_refusal` | `printf '' \| ms hashlock --kind sha256 --hashlock-phrase - --no-engraving-card` | `error: --hashlock-phrase - is not a channel; ...`, exit 64 | `error: the hashlock phrase is empty`, exit 2, stdout empty | empty taken as the passphrase-style empty default |
| HD-A3 `hd_a3_equals_dash_reads_stdin` | `printf 'PH\n' \| ms hashlock --kind sha256 --hashlock-phrase=- --no-engraving-card` | `error: --hashlock-phrase - is not a channel; ...`, exit 64 | stdout `hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12`, exit 0 | D1 applied to the space spelling only |
| HD-A4 `hd_a4_allow_flag_dash_still_reads_stdin` | `printf 'PH\n' \| ms hashlock --kind sha256 --allow-argv-secret --hashlock-phrase - --no-engraving-card` | `error: --hashlock-phrase - is not a channel; ...`, exit 64 | stdout `hash:3cf5d421...0a4c12`, exit 0 | `-` under the allow flag treated as admitted material |
| HD-C `hd_c_old_refusal_text_gone` | `printf 'PH\n' \| ms hashlock --kind sha256 --hashlock-phrase - --json --emit-record`; assert neither stream contains `is not a channel` | `{"schema_version":"1","error":{"kind":"Usage","message":"--hashlock-phrase - is not a channel; to read the phrase from stdin use --hashlock-phrase-stdin","exit_code":64,"details":null}}`, exit 64 | the JSON object with `"source":"phrase (stdin)"`, exit 0 | the text kept on any path |
| HD-D1 `hd_d1_space_dash_is_material_refused` | `printf 'PH\n' \| ms hashlock --kind sha256 --hashlock-phrase ' -' --no-engraving-card`; assert exit 8, stdout empty, stderr contains `is a hashlock phrase` | stdout `hash:d8cf8c3c1b49a0067f5621d2ba8e214326be047d7ac69d6425ce1d2578e7bdd3`, exit 0 (derived from the literal ` -`) | `ms: argument 5 on ARGV (...) is a hashlock phrase.` block, exit 8, stdout empty | D4 missing (guard still trims) |
| HD-D3 `hd_d3_dash_space_admitted_is_flag_shaped` | `printf 'PH\n' \| ms hashlock --kind sha256 --allow-argv-secret --hashlock-phrase '- ' --no-engraving-card`; assert exit 64, stdout empty, stderr contains `--hashlock-phrase was given "- ", which is a flag and not a value` | `error: unexpected argument '- ' found`, exit 64 | `error: --hashlock-phrase was given "- ", which is a flag and not a value. ...`, exit 64 | D4 applied to `is_channel` only (exit 0, `hash:56889094...`) |
| HD-D4 `hd_d4_dash_newline_admitted_is_flag_shaped` | `printf 'PH\n' \| ms hashlock --kind sha256 --allow-argv-secret --hashlock-phrase $'-\n' --no-engraving-card`; assert exit 64, stdout empty, stderr contains `--hashlock-phrase was given "-\n", which is a flag and not a value` (backslash-n as the two characters, the Debug form) | `error: unexpected argument '-` newline `' found`, exit 64 | `error: --hashlock-phrase was given "-\n", which is a flag and not a value. ...`, exit 64 | the flag-shape test trimmed at the end only (`trim_end_matches(' ')`, `trim_end()` before the test) or `shown` printing the trimmed value (`"-"`); D4 applied to `is_channel` only (exit 2, `the hashlock phrase must be printable ASCII`) |
| HD-E `hd_e_dash_does_not_echo_at_a_terminal` | `on_pty(&["hashlock", "--hashlock-phrase", "-"], "correct horse battery staple\n", false)` in `crates/ms-cli/tests/echo_off_at_terminal.rs`; assert exit Some(0), stdout contains `hash:`, the terminal shows `Type the hashlock phrase`, and does not show the phrase | `left: Some(64)` (FAIL) | PASS on the prototype | echo-on mutant (`-` through `prompt_if_terminal` + `read_phrase_from` without `EchoOff`): FAIL; HD-A's pipe identity (21 of 21) cannot see echo |

Guard rows, GREEN on `de97a03` and kept GREEN (they cannot be RED: `pick_source` runs before the `-` arm and already
refuses these; the brief's row (b) is satisfied by pinning them):

| row / test function | command | on `de97a03` and after (pasted, identical) | kills |
|---|---|---|---|
| HD-B1 `hd_b1_dash_with_stdin_flag_is_two_sources` | `printf 'PH\n' \| ms hashlock --kind sha256 --hashlock-phrase - --hashlock-phrase-stdin --no-engraving-card`, and the two flags in the other order | `error: --hashlock-phrase and --hashlock-phrase-stdin were both given; exactly one source: --hashlock-phrase TEXT, --hashlock-phrase-stdin, --hex HEX, an ms1 string (argument, `-`, or --in FILE), or --random`, exit 64, both orders | D1 implemented by rewriting `-` to the stdin flag before `pick_source` (one source, read once, exit 0) |
| HD-B2 `hd_b2_dash_with_hex_dash_is_two_sources` | `printf '' \| ms hashlock --kind sha256 --hashlock-phrase - --hex - --no-engraving-card` | `error: --hashlock-phrase and --hex were both given; exactly one source: ...`, exit 64 | the same |
| HD-B3 `hd_b3_dash_with_positional_dash_is_two_sources` | `printf '' \| ms hashlock --kind sha256 --hashlock-phrase - - --no-engraving-card` | `error: --hashlock-phrase and an ms1 string (argument, `-`, or --in FILE) were both given; exactly one source: ...`, exit 64 | the same |
| HD-D2 `hd_d2_space_dash_admitted_is_literal` | `printf 'PH\n' \| ms hashlock --kind sha256 --allow-argv-secret --hashlock-phrase ' -' --no-engraving-card` | stdout `hash:d8cf8c3c1b49a0067f5621d2ba8e214326be047d7ac69d6425ce1d2578e7bdd3`, exit 0 | D4 overreaching (` -` read as stdin under the allow flag gives `hash:3cf5d421...`) |

Rows: 13 (`test(/^hd_/)`: 12 in `hashlock_sources`, 1 in `echo_off_at_terminal`; no other test starts with `hd_`,
measured on `origin/master`). RED on `de97a03`: HD-A, HD-A2, HD-A3, HD-A4, HD-C, HD-D1, HD-D3, HD-D4, HD-E. GREEN guards:
HD-B1, HD-B2, HD-B3, HD-D2. Raw outputs: `/scratch/cache/ms-fix-hashlock-dash-1201-runs/master-rows.txt` and
`proto-rows.txt`; the HD-A identity loop's 21 lines (`grep -c '^IDENTICAL'` = 21; loop script `hda-loop.sh`) in
`proto-identity-21.txt` (the earlier 18-line run is `proto-identity.txt`); HD-E in
`/scratch/cache/rv-ms-hashlock-dash-1201/hde-{master,proto,mutant}.log`.

The terminal path of `--hashlock-phrase -` (prompt `Type the hashlock phrase, then Enter.`, echo off, read to the
first newline) is row HD-E: HD-A's pipe identity cannot see echo. It is the same function call as
`--hashlock-phrase-stdin`'s, whose pty test is `hashlock_phrase_stdin_does_not_echo_at_a_terminal` and whose prompt
text is unit tested (`hashlock_phrase.rs` `prompt_if_terminal` tests).

## 8. Coverage map (rule -> rows)

| rule / spec sentence | rows |
|---|---|
| D1 `-` reads stdin, byte-identical (§4.1 row, ruling ms-3) | HD-A, HD-A3, HD-A4 |
| D1 terminal path: prompt shown, echo off (section 3 row 2) | HD-E |
| D1 empty stdin as `--hashlock-phrase-stdin` | HD-A (empty input), HD-A2 |
| D2 label `phrase (stdin)` | HD-A (`--json` variant), HD-C |
| D3 two sources unchanged (§4.1 L320-L323 new sentence) | HD-B1, HD-B2, HD-B3 |
| D4 exact `-` on the guard: stdin test and flag-shape test (§6 new bullet) | HD-D1, HD-D2 (stdin test), HD-D3 and HD-D4 (flag-shape test, `- ` and `-\n`) |
| removed refusal text (4.3) | HD-C |
| changed tests (section 5) | the two edits, run in the gate's full suite |

## 9. Gate

`coordinator/scripts/build-gate.sh <worktree> origin/master --rows 'test(/^hd_/)' --rows-expect 13 --no-mutation` on
the exact head, once, output to a file, then grep it (exit 3 alone is a pass); its steps are the `[mnemonic-secret]`
section of `coordinator/scripts/build-gate.conf`. The filter has no `binary()` term because the rows are in two test
binaries (section 7). Expected: the ms-cli nextest step (`cargo nextest run --locked -p ms-cli --no-fail-fast`,
build-gate.conf:177) lists 710 tests on `origin/master` (`cargo nextest list --locked -p ms-cli --message-format
oneline`; 17 more are ignored and not run), so 710, minus the 1 deleted, plus the 13 rows: 722 run, all passing. The
ms-codec steps are unchanged. (The 941 of sections 1 and 5 counts a larger run than this step, not the ms-cli step.)
The toolkit PR runs the toolkit's gate including `docs/manual` `tests/lint.sh` (no flag is added, so flag coverage is
unchanged). Not covered: the macOS, musl, release, miri, FreeBSD and fuzz CI legs, and the mnemonic-gui pin bump (a
later PR).

## 10. Review class

`coordinator/scripts/review-class.sh` on a throwaway commit of the prototype prints `C other production (2 files)`
(`argv_guard.rs`, `cmd/hashlock.rs`): its path lists are the mr repo's. Overridden upward by judgement to **A + B**:
A, holder-visible text (a refusal removed, `--help` and manual text changed, the `--json` `source` value on a new
path); B, a secret-input path that feeds the hashlock preimage derivation and the argv guard. Review called for: s1
Opus executed review (run HD-A's identity loop, every row's command, and the ` -`/`- `/`-\n` guard cases), s2 Sonnet
tests-can-fail against mutation survivors.

## 11. Decisions

- DECIDED: empty stdin under `--hashlock-phrase -` is exit 2 `the hashlock phrase is empty`, copying
  `--hashlock-phrase-stdin`, not `--passphrase -`'s warn-and-proceed: an empty passphrase is the BIP-39 default, an
  empty hashlock phrase is refused by the phrase rule on every channel.
- DECIDED: two stdin consumers keep the verb's existing two-source text and exit 64; no new "one stdin per
  invocation" text, because in `ms hashlock` every stdin reader is an alternative source.
- DECIDED: D4 (exact `-` in the guard) is in scope: it is the `-` edge case the brief asks to settle, and copying
  `--passphrase` closes a measured derivation from the literal ` -` at exit 0 without the allow flag.
- DECIDED: help sentence copies `--passphrase`'s; other texts unchanged (4.2).
- DECIDED: the GUI keeps `--hashlock-phrase-stdin`; its schema comment and measured caches change in the pin-bump PR
  after the ms-cli release.
- DECIDED: `design/IMPLEMENTATION_PLAN_ms_hashlock_H1.md` and the H1 agent reports are history and are not edited.

FOLLOWUPS: none appended in the PR. Proposed lines are in the agent report.
