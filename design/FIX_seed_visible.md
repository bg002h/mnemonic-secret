# FIX_seed_visible: a seed typed at a terminal is shown (ms)

Small-fix track. Repo mnemonic-secret, branch `fix/seed-visible-ms-1209` from master `27395ef` (after ms#72).
Crate `ms-cli` only. No new flag, verb or exit code; no wire change; no `--help` change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09.

Sources that bind:
- Ruling (Brian 2026-12-09, verbatim): "A user must be able to see a seed they type anywhere and everywhere.
  Otherwise they will make a mistake."
- Coordinator rulings on scope (2026-12-09, coordinator `memory/seed-input-always-visible-1209.md`): Q1 the ms
  hashlock phrase counts (visible); Q3 a seed in scrollback is accepted, the passphrase type-ahead discard stays
  passphrase-only. Passphrase prompts are not changed: every passphrase read keeps echo off exactly as today.
- Coordinator `agent-reports/recon-seed-visible-1209.md` §A rows 1-3 (the ms sites), §C P1-P2 (the ms passphrase
  sites), §E and §F (ms).
- The §6j J3 hint lines landed in ms#72 (`a620e156`, `design/FIX_stdio_contract.md` D10). This fix keeps every
  hint and drops its ` (typing is hidden)` suffix. The constellation spec's J3 text (mnemonic-engrave
  `design/SPEC_constellation_cli_uniformity.md` J3, "A secret is read with echo off ...", and its test "the same
  with `'ms decode'` prints 0 today") is amended in the me FIX for the same ruling, not here; row V17 is that test
  for ms, and it prints 1 after this fix.

**Scope.** The three ms sites that turn a terminal's echo off for a seed read: (1) `parse::read_record_stdin` (every
ms1, phrase, hex and share read from stdin: `parse.rs:140` for decode, inspect, verify, derive, encode, split,
repair, hashlock `--hex -`, and `cmd/combine.rs:132`); (2) `parse::read_in_file` when the `--in` path opens a
terminal (`/dev/tty`, `/dev/stdin`, `/dev/pts/N`; callers `parse.rs:128`, `cmd/combine.rs:95`); (3)
`hashlock_phrase::read_phrase_stdin` (`--hashlock-phrase-stdin`, `--hashlock-phrase -`; caller
`cmd/hashlock.rs:223`). **Out of scope, unchanged:** `passphrase_input::read_stdin_passphrase` (P1: prompt, echo
off, one line, type-ahead discard) and `parse::read_stdin` (P2: its only caller is the passphrase path); rows P1-P6
pin them.

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin (cargo 1.85.0), `--locked`,
`cargo nextest run`, never `--release`.

**No STOP is open.** Technical points decided here are logged in §2 (D-rows); each holder-visible wording is
listed for WORDING_REVIEW in §8.

## 1. The defect (measured at 27395ef)

Rows refer to §5; full output in the appendix. Binary: `ms 0.24.0` built at `27395ef` (`cargo build --locked
--bins`, dev profile).

- A seed typed at a terminal is not shown. Typing the ms1 `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` at
  `ms decode` leaves no line holding it in the terminal transcript (V1, V17); the same for `inspect -` (V14),
  `derive` with the positional omitted (V16), `combine -` (V4), `--in /dev/tty` (V8, V15), `--in /dev/stdin`
  (V9). Typing the BIP-39 phrase `abandon` x11 `about` at `encode --phrase -` (V2), `verify --phrase -` (V5) and
  `split --in -` (V12), 32 hex zeros at `encode --hex -` (V3) and `derive --hex -` (V6), 64 hex zeros at
  `hashlock --hex -` (V7), and a hashlock phrase at `--hashlock-phrase-stdin` (V10) and `--hashlock-phrase -`
  (V11): no line holds it. What the holder sees is the hint, a blank line (the Enter, ECHONL) and the result
  (V13).
- Every stdin hint ends ` (typing is hidden)` (H9); no hint line ends where the new text ends (H1-H8 print 0).

## 2. The rule (decided here; D3 is a non-Unix source check, the remaining points have RED rows)

D3 has no executable RED row. On a non-Unix build, check that seed-record reads leave terminal echo unchanged and print no echo warning. Keep the warning for a passphrase when hiding input is unavailable.


D1. A seed read never turns the terminal's echo off. The three scope sites stop calling `EchoOff` (directly or
    through `echo_off_or_warn` / `echo_off_with_hint`), so what the holder types is shown as the terminal shows
    any typing (V1-V17).

D2. The §6j J3 hint stays, printed at the same moment (stdin is a terminal, before the read) with the same
    `<what>` words and the same `(Or give it with --in FILE.)` rule, and ends without ` (typing is hidden)`:
    `ms: reading <what> from stdin — end with Ctrl-D.` then ` (Or give it with --in FILE.)` where `--in` reads the
    same input (H1-H8; H9 no `typing is hidden` anywhere). Not printed off a terminal (X5 pin), for `--in <tty
    path>`, for the passphrase or the hashlock phrase (both keep their own prompts: P3, X3 pins), as today.

D3. `ECHO_SHOWN_WARNING` (`warning: the terminal's echo cannot be turned off here: what you type will be shown as
    it is typed`) is no longer printed before a seed read: echo is never turned off there, so there is nothing to
    warn about. Today it prints before a seed read when the terminal refuses echo-off, and on the non-unix build
    before every terminal read of sites 1 and 3 (code read: the non-unix `EchoOff::new_on` returns `false`; not
    run, no Windows host). The constant, `echo_off_or_warn` and its unit tests stay for `parse::read_stdin` (P2).

D4. (Technical, logged.) ms changes no terminal setting for a seed read: it does not turn echo off, and it does not
    turn echo on either. A terminal whose echo the holder switched off before running ms (`stty -echo`) stays as
    the holder set it (X2 pin: 0 before and after). Turning echo on would need the same save/restore and signal
    machinery as `EchoOff`, inverted, for a mode the holder chose; the ruling is met by ms never hiding.

D5. Type-ahead: a seed read gets no discard (coordinator ruling Q3). The hashlock phrase read stays one line with
    no drain (X1 pin: no `discarded` note); the passphrase drain is unchanged (P4 pin).

D6. The passphrase reads are untouched: at a terminal `Enter passphrase: ` with echo off, the typed passphrase is
    not shown (P1 `--passphrase-stdin`, P2 `--passphrase -`), the prompt line is unchanged (P3), typed-ahead lines
    are discarded with the count-only note (P4), echo is on again after the run (P5), and a piped passphrase
    derives the same wallet (P6, fingerprint `b4e3f5ed` for `TREZOR` on the abandon vector, testnet).

D7. The drain note's noun rule (coordinator rulings Q-tk1/Q-tk2, 2026-12-09). `drain_note(noun, got)` ends
    `(not run, not used; not shown)` for a noun read hidden (every passphrase noun, unchanged) and `(not run, not used)` for the
    `ms1` noun, which is read visibly. ms itself drains only after the passphrase (P4 is unchanged). The golden stays byte-identical
    to mnemonic-toolkit's copy.

## 3. Changes

### 3.1 Code

- `crates/ms-cli/src/parse.rs` `read_in_file`: delete the `#[cfg(unix)] let _echo = { ... }` block and its
  two-line comment ("A path that opens onto a terminal ... restored by the guard's drop."). The read is otherwise
  unchanged (BOM strip, mlock pin).
- `parse.rs` `read_record_stdin`: no `EchoOff`. When `io::stdin().is_terminal()`, print the D2 hint to
  `io::stderr().lock()` and then read. The hint writer moves here from `passphrase_input::echo_off_with_hint` as
  `fn record_hint(err: &mut impl Write, what: &str, in_alt: bool)` (no fd, no guard, no warning); a closed stderr
  loses only the hint, as today. Doc comment: "Read a RECORD ... from stdin: the §6j J3 hint printed first at a
  terminal (D10), one leading BOM removed (D8). The terminal's echo is left as it is, so typed text is shown
  (FIX_seed_visible D1)."
- `crates/ms-cli/src/hashlock_phrase.rs` `read_phrase_stdin`: delete `let _echo = is_tty.then(...)` and its
  two-line comment; the prompt and `read_phrase_from` are unchanged.
- `crates/ms-cli/src/passphrase_input.rs`: delete `echo_off_with_hint`. `EchoOff`, `ECHO_SHOWN_WARNING`,
  `echo_off_or_warn`, `read_stdin_passphrase`, `drain_pending_input` unchanged in behaviour; the doc of
  `echo_off_or_warn` says it serves the passphrase path (`parse::read_stdin`) only.
- `passphrase_input.rs` `drain_note`: replace its `format!` line with
  `    // FIX_seed_visible D7: an ms1 is read visibly (Q-tk1), so its note does not say "not shown".`
  `    let shown = if noun == "ms1" { "" } else { "; not shown" };`
  `    format!("note: discarded {n} line(s) typed after the {noun} (not run, not used{shown})\n")`
- `crates/ms-cli/vectors/drain_preview.json`, the last case: `"why"` becomes `"an ms1 is read visibly, so its
  note does not say not shown [Q-tk1 2026-12-09; pp-s2-4: the note carries only the line count]"` and `"note"` becomes
  `"note: discarded 1 line(s) typed after the ms1 (not run, not used)\n"`. The tk copy carries the same bytes:
  `diff crates/ms-cli/vectors/drain_preview.json <tk>/crates/mnemonic-toolkit/tests/vectors/drain_preview.json` prints nothing
  after both PRs.
- `parse::read_stdin` unchanged (P2).

Prototype check (not committed): the change above, built at `27395ef`, turns every V and H row to its GREEN column
with every P and X pin unchanged (§5), and `cargo nextest run --locked --workspace` on it fails exactly the 16 tests
listed in §6 "Tests that change" (1102 run, 1086 passed, 16 failed, 21 skipped).

### 3.2 Help text

None. No `--help` text names terminal echo (`git grep -n -i echo crates/ms-cli/src/cmd` hits two comments in
`repair.rs` about repair printing a clean card back; the `(not echoed)` texts of `clap_text.rs` are about argv in
error messages).

### 3.3 Spec delta (each old text matches once)

`design/SPEC_ms_cli_v0_1.md` §3.2:
- old `1. Read until EOF. At a terminal, print the §6j J3 hint first (D10).` -> new `1. Read until EOF. At a
  terminal, print the §6j J3 hint first (D10), without \` (typing is hidden)\`; the terminal's echo is left as it
  is, so a seed typed there is shown as it is typed (Brian 2026-12-09: a user must be able to see a seed they
  type). The same holds for an \`--in\` path that opens a terminal.`

`design/SPEC_ms_hashlock.md` §4.3:
- old `Refusals name the rule and **never echo the phrase**.` -> new `Refusals name the rule and **never echo the
  phrase**. The terminal's own echo is left as it is while the phrase is typed, so the holder sees what they type
  (Brian 2026-12-09; the hashlock phrase counts as a typed seed, coordinator ruling Q1).`

### 3.4 CHANGELOG

Under `## ms-cli [Unreleased]`, `### Changed`, a new first bullet:
"- **A seed typed at a terminal is shown** (Brian 2026-12-09: a user must be able to see a seed they type). An
ms1 string, phrase, hex string or shares read from stdin, an `--in` path that is a terminal (`/dev/tty`,
`/dev/stdin`), and the hashlock phrase (`--hashlock-phrase-stdin`, `--hashlock-phrase -`) no longer turn the
terminal's echo off. The stdin hint keeps its words and drops ` (typing is hidden)`; the echo-cannot-be-turned-off
warning no longer precedes these reads. The passphrase prompt is unchanged: it still hides what is typed."

## 4. Holder-visible changes

| command (stdin a terminal) | today | after |
|---|---|---|
| `ms decode`, `inspect -`, `verify`, `derive`, `repair --ms1 -`, `encode --phrase -`, `encode/derive/hashlock --hex -`, `split --in -`, `combine -` | typed text not shown; hint ends ` (typing is hidden)` | typed text shown; hint ends `Ctrl-D.` or `(Or give it with --in FILE.)` (D1, D2) |
| `… --in /dev/tty` / `/dev/stdin` / `/dev/pts/N` | typed text not shown | shown; no line (D1) |
| `ms hashlock --hashlock-phrase-stdin` / `--hashlock-phrase -` | phrase not shown; `Type the hashlock phrase, then Enter.` | phrase shown; same prompt (D1) |
| a terminal that refuses echo-off (non-unix build) | `warning: the terminal's echo cannot be turned off here: …` before each seed read | no warning (D3) |
| `--passphrase-stdin` / `--passphrase -` | `Enter passphrase: `, echo off, drain note | unchanged (D6) |

No new exit code. Changed text: the D2 hint (shorter). Removed for seed reads: `ECHO_SHOWN_WARNING` (D3).

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory with the base binary first on PATH. Runner (the existing
one; it adds no tty itself, the rows bring their own pty through `script -qfec`):
`ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh design/FIX_seed_visible.rows.tsv <BIN_DIR> <OUT>`;
rows: `design/FIX_seed_visible.rows.tsv` (committed here; id TAB command). A typed row types after 1 s on the pty,
then Enter, then Ctrl-D, and counts transcript lines holding a marker that the command's own output never prints
(the ms1's `entrsqqq` where the output carries no ms1; `abandon abandon` where it carries no phrase; a whole line of
hex zeros; `horse battery`). A row marked pin passes today and must still pass. `<ms1>` is
`ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` (BIP-39 vector `abandon … about`, entropy 0); `<PH>` is that
phrase; `<m.txt>` holds `<ms1>`. The recon's §B (seed reads already visible) lists no ms read, so there is no §B
pin here; §C P1 and P2 are pinned by P1-P6.

| row | command (exact bytes in the .tsv) | RED (today) | GREEN (after) |
|---|---|---|---|
| V0 | `command -v ms; ms --version` | the bin-base path, `ms 0.24.0` | the GREEN binary's path |
| V1 | type `<ms1>` at `ms decode`, `grep -c entrsqqq` (spec row) | `0` | `1` |
| V2 | type `<PH>` at `ms encode --phrase -`, `grep -c 'abandon abandon'` | `0` | `1` |
| V3 | type 32 zeros at `ms encode --hex -`, `grep -c -x '0\{32\}'` | `0` | `1` |
| V4 | type `<ms1>` at `ms combine -`, `grep -c entrsqqq` | `0` | `1` |
| V5 | type `<PH>` at `ms verify --in m.txt --phrase -`, `grep -c 'abandon abandon'` | `0` | `1` |
| V6 | type 32 zeros at `ms derive --hex - --network testnet`, `-x '0\{32\}'` | `0` | `1` |
| V7 | type 64 zeros at `ms hashlock --hex -`, `-x '0\{64\}'` (the card's `preimage (hex):` line is not whole zeros) | `0` | `1` |
| V8 | type `<ms1>` at `ms decode --in /dev/tty`, `grep -c entrsqqq` | `0` | `1` |
| V9 | type `<ms1>` at `ms decode --in /dev/stdin` | `0` | `1` |
| V10 | type `correct horse battery staple` at `ms hashlock --kind sha256 --hashlock-phrase-stdin`, `grep -c 'horse battery'` | `0` | `1` |
| V11 | the same at `--hashlock-phrase -` | `0` | `1` |
| V12 | type `<PH>` at `ms split -k 2 -n 3 --in -` | `0` | `1` |
| V13 | type `<ms1>` at `ms decode`, first 3 transcript lines | hint `… (typing is hidden)`, blank, `entropy: 0…0` | `ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)`, `<ms1>`, `entropy: 00000000000000000000000000000000` |
| V14 | type `<ms1>` at `ms inspect -` | `0` | `1` |
| V15 | type `<ms1>` at `ms combine --in /dev/tty` | `0` | `1` |
| V16 | type `<ms1>` at `ms derive --network testnet` (positional omitted) | `0` | `1` |
| V17 | `(sleep 1; printf 'zzsecretzz\n'; sleep 3) \| timeout 3 script -qfec 'ms decode' /dev/null 2>/dev/null \| grep -c zzsecretzz` (the §6j J3 test form; was stdio R61) | `0` | `1` |
| H1 | `sleep 3 \| timeout 2 script -qfec 'ms decode' …`, `tr -d '\r' \| grep -c -x -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| H2 | `'ms encode --hex -'`, `-x -F 'ms: reading the hex string from stdin — end with Ctrl-D.'` | `0` | `1` |
| H3 | `'ms encode --phrase -'`, `-x -F 'ms: reading the phrase from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| H4 | `'ms verify --in m.txt --phrase -'`, `-x -F 'ms: reading the phrase from stdin — end with Ctrl-D.'` | `0` | `1` |
| H5 | `'ms repair --ms1 -'`, H1's text | `0` | `1` |
| H6 | `'ms combine -'`, `-x -F 'ms: reading the shares from stdin — end with Ctrl-D. (Or give it with --in FILE.)'` | `0` | `1` |
| H7 | `'ms derive --hex - --network testnet'`, H2's text | `0` | `1` |
| H8 | `'ms hashlock --hex -'`, H2's text | `0` | `1` |
| H9 | `'ms decode'`, `grep -c 'typing is hidden'` | `1` | `0` |
| P1 | type `TREZOR` at `ms derive --in m.txt --passphrase-stdin --network testnet`, `grep -c TREZOR` (pin, §C P1) | `0` | `0` |
| P2 | the same at `--passphrase -` (pin, P1) | `0` | `0` |
| P3 | P1, `tr -d '\r' \| grep -c -x -F 'Enter passphrase: '` (pin; the prompt line, ended by the echoed-newline) | `1` | `1` |
| P4 | P1 typing `TREZOR` then `zzaheadzz`, `grep -e zzaheadzz -e '^note: discarded'` (pin, type-ahead discard) | `note: discarded 1 line(s) typed after the passphrase (not run, not used; not shown)` | unchanged |
| P5 | P1 then `stty -a` in the same pty, `grep -c -w -e '-echo'` (pin, echo restored) | `0` | `0` |
| P6 | `printf 'TREZOR\n' \| ms derive --in m.txt --passphrase-stdin --network testnet 2>&1 \| grep -c b4e3f5ed` (pin, §C P2) | `1` | `1` |
| X1 | type a hashlock phrase then `zzaheadzz` at `--hashlock-phrase-stdin`, `grep -c discarded` (pin, D5) | `0` | `0` |
| X2 | type `<ms1>` at `stty -echo; ms decode`, `grep -c entrsqqq` (pin, D4) | `0` | `0` |
| X3 | V10, `tr -d '\r' \| grep -c -x -F 'Type the hashlock phrase, then Enter.'` (pin) | `1` | `1` |
| X4 | V1 then `stty -a` in the same pty, `grep -c -w -e '-echo'` (pin, echo on after a seed read) | `0` | `0` |
| X5 | `printf '%s\n' <ms1> \| ms decode 2>&1 >/dev/null \| grep -c -e 'from stdin' -e 'echo'` (pin, nothing off a terminal) | `0` | `0` |

RED rows run: 38 (V0, 17 V rows, 9 H rows, 6 P rows, 5 X rows), all as printed, on `27395ef` (appendix). Of the 37
rows after V0, 26 are RED today (V1-V17, H1-H9) and 11 are pins whose GREEN equals RED (P1-P6, X1-X5). The same 38
rows on the §3.1 prototype gave every GREEN column above.

## 6. Tests

New file `crates/ms-cli/tests/seed_visible.rs`, `#![cfg(unix)]` except `sv_x5` and `sv_p6`, the tty rows driving a
pty with a copy of `echo_off_at_terminal.rs`'s `on_pty_full` (no `script` dependency; type after 700 ms, then EOT,
as `on_pty_full` does), asserting on what the terminal displayed. The copy takes a fourth argument `echo_off_before: bool`. When it is true,
before the spawn it calls `tcgetattr(slave)`, clears `ECHO` in `c_lflag` and calls `tcsetattr(slave, TCSANOW)` (as
`stty -echo`). stdout stays on a pipe, so `shown` holds stderr and the terminal's echo only. sv_v13 asserts that the
first two lines of `shown` (with `\r` removed) are exactly
`ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)` and `<ms1>`, and that the first
line of `stdout` is `entropy: 00000000000000000000000000000000`. sv_x2 runs `decode` with `echo_off_before = true` and
asserts exit 0, that `shown` does not contain `<ms1>` and that `echo_after` is false. sv_p5 and sv_x4 assert
`echo_after` is true (the `stty -a` of P5 and X4). One test per row, named exactly:
`sv_v1_decode_stdin_shows_typed_ms1`, `sv_v2_encode_phrase_stdin_shows_typed_phrase`,
`sv_v3_encode_hex_stdin_shows_typed_hex`, `sv_v4_combine_stdin_shows_typed_share`,
`sv_v5_verify_phrase_stdin_shows_typed_phrase`, `sv_v6_derive_hex_stdin_shows_typed_hex`,
`sv_v7_hashlock_hex_stdin_shows_typed_hex`, `sv_v8_in_dev_tty_shows_typed_ms1`,
`sv_v9_in_dev_stdin_shows_typed_ms1`, `sv_v10_hashlock_phrase_stdin_shows_typed_phrase`,
`sv_v11_hashlock_phrase_dash_shows_typed_phrase`, `sv_v12_split_in_dash_shows_typed_phrase`,
`sv_v13_decode_transcript_hint_then_typed_then_result`, `sv_v14_inspect_stdin_shows_typed_ms1`,
`sv_v15_combine_in_dev_tty_shows_typed_share`, `sv_v16_derive_omitted_positional_shows_typed_ms1`,
`sv_v17_j3_marker_shown`, `sv_h1_hint_decode`, `sv_h2_hint_encode_hex`, `sv_h3_hint_encode_phrase`,
`sv_h4_hint_verify_phrase`, `sv_h5_hint_repair`, `sv_h6_hint_combine`, `sv_h7_hint_derive_hex`,
`sv_h8_hint_hashlock_hex`, `sv_h9_no_typing_is_hidden`, `sv_p1_passphrase_stdin_not_shown`,
`sv_p2_passphrase_dash_not_shown`, `sv_p3_passphrase_prompt_unchanged`, `sv_p4_passphrase_type_ahead_discarded`,
`sv_p5_echo_on_after_passphrase`, `sv_p6_passphrase_pipe_unchanged`, `sv_x1_no_discard_after_hashlock_phrase`,
`sv_x2_echo_off_terminal_left_as_is`, `sv_x3_hashlock_prompt_unchanged`, `sv_x4_echo_on_after_seed_read`,
`sv_x5_no_hint_off_a_terminal`.
An H test asserts the hint line is followed by `\r\n` at once (the old line would carry ` (typing is hidden)`
there), so a `contains` of the new text cannot pass on the old binary. Each V test names its MUTATION ("turn echo
off again in <function> -> the typed text is not displayed and this fails"). Unit test in `parse.rs`:
`record_hint_text_has_no_hidden_suffix` (writes to a `Vec<u8>`; `("the ms1 string", true)` gives exactly
`ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)\n`, `("the hex string",
false)` exactly `ms: reading the hex string from stdin — end with Ctrl-D.\n`).

Tests that change (found by running the full suite on the §3.1 prototype: 16 fail, no other; and by `grep -rn -e
'typing is hidden' -e zzsecretzz -e 'echo cannot be turned off' crates/ms-cli/tests`):
- `tests/echo_off_at_terminal.rs`: deleted, each replaced by the inverted row test: `hashlock_phrase_stdin_does_not_echo_at_a_terminal`
  (-> `sv_v10`), `hd_e_dash_does_not_echo_at_a_terminal` (-> `sv_v11`, which also asserts the prompt),
  `ms1_read_from_stdin_does_not_echo_at_a_terminal` (-> `sv_v1`), `ms1_read_in_dev_stdin_does_not_echo_at_a_terminal`
  (-> `sv_v9`), `ms1_read_in_dev_tty_does_not_echo_at_a_terminal` (-> `sv_v8`). Changed:
  `echo_is_restored_after_a_bad_ms1_on_decode_stdin` drops its "not echoed" assertion and keeps `echo_after`;
  `combine_stdin_does_not_echo_and_restores_echo` is renamed `combine_stdin_leaves_echo_on`, drops its "not
  echoed" assertion and keeps `echo_after`. Kept as is: `echo_is_restored_after_a_bad_ms1_on_dev_tty`,
  `decode_stdin_pipe_is_unchanged_without_a_terminal`. The module doc says the file pins that seed reads leave
  echo on (FIX_seed_visible) instead of "A secret typed on a terminal must not be echoed back".
- `tests/stdio_contract.rs`: the `hint` helper drops ` (typing is hidden)`, and R51-R57 and R62
  (`stdio_r51_tty_hint_decode`, `stdio_r52_tty_hint_encode_hex`, `stdio_r53_tty_hint_encode_phrase`,
  `stdio_r54_tty_hint_verify_phrase`, `stdio_r55_tty_hint_repair`, `stdio_r56_tty_hint_combine`,
  `stdio_r57_tty_hint_derive_hex`, `stdio_r62_tty_hint_hashlock_hex`) assert `hint(..) + "\r\n"`.
  `stdio_r61_typed_ms1_not_echoed` is deleted (superseded by `sv_v17`, the same command inverted).
- Unchanged and still passing on the prototype: `echo_off_one_door.rs` (no new `EchoOff::new` outside
  `passphrase_input.rs`), `f687_passphrase_channels.rs` (`a_terminal_gets_a_prompt_and_no_echo`, the drain tests),
  the `passphrase_input.rs` unit tests of `ECHO_SHOWN_WARNING` and `echo_off_or_warn`, `stdio_r50`, `r58`, `r59`,
  `r60`.
- `passphrase_input.rs` `drain_note_matches_the_shared_golden` fails on the new golden until `drain_note` changes (RED),
  then passes. `cc1205_ms2_drain_note_echoes_words_shows_the_count_only` (passphrase noun) is unchanged.

## 7. Manual lockstep

For a separate mnemonic-toolkit PR (the tk agent of the same ruling carries it in its own PR),
`docs/manual/src/40-cli-reference/43-ms.md` at tk `3484cc22` (each old matches once):
- line 42, old "When `ms` reads a secret (a phrase, an ms1 string, or a hashlock phrase) from a terminal and cannot
  turn the terminal's echo off, it prints `warning: the terminal's echo cannot be turned off here: what you type
  will be shown as it is typed` on stderr before the read, then carries on with the echo on; the exit code is
  unchanged." -> new "A seed typed at a terminal is shown as you type it, so you can check it: `ms` does not turn
  the terminal's echo off when it reads an ms1 string, a phrase, a hex string, shares or a hashlock phrase, from
  stdin or from an `--in` path that is the terminal. Only the passphrase prompt hides what you type."
- line 44, old "`ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is
  hidden)`" -> new "`ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)`"

## 8. Records

WORDING_REVIEW (mnemonic-refugium `design/WORDING_REVIEW.md`, to log, all ms; ids in the STDIO-ms style):
- SEEDVIS-ms-W1 (ms stdin read at a terminal, stderr before the read (D2); supersedes STDIO-ms-W6's suffix;
  source mnemonic-secret design/FIX_seed_visible.md §8 W1; status: PROPOSED): > "ms: reading <what> from stdin —
  end with Ctrl-D. (Or give it with --in FILE.)" (the `(Or …)` sentence only where --in reads the same input; no
  ` (typing is hidden)`)
- SEEDVIS-ms-W2 (ms CHANGELOG bullet, §3.4; status: PROPOSED): > "A seed typed at a terminal is shown"
- SEEDVIS-ms-W3 (ms spec sentences, §3.3, SPEC_ms_cli_v0_1 §3.2 and SPEC_ms_hashlock §4.3; status: PROPOSED): >
  "the terminal's echo is left as it is, so a seed typed there is shown as it is typed"
- SEEDVIS-ms-W4 (ms manual, 43-ms.md line 42 and 44, §7; status: PROPOSED): > "A seed typed at a terminal is shown
  as you type it, so you can check it: `ms` does not turn the terminal's echo off when it reads an ms1 string, a
  phrase, a hex string, shares or a hashlock phrase, from stdin or from an `--in` path that is the terminal. Only
  the passphrase prompt hides what you type."
- SEEDVIS-ms-W5 (T1, ruling Q-tk1; status: PROPOSED, coordinator-ruled): > "`verify-bundle --ms1 -` reads its ms1 the same
  way (`Enter ms1:`, one line, and the same discard of anything typed after it), except that what you type is shown."
  The ms1 discard note, ruling Q-tk2 (same text as the ms FIX): > "note: discarded <n> line(s) typed after the ms1 (not run, not used)".

FOLLOWUPS lines (listed for direct push to ms `design/FOLLOWUPS.md` after merge; none in this PR; `<GREEN-sha>` is
the GREEN merge sha; with a 7-hex stand-in all six pass `coordinator/scripts/followups-lint.py`):
- `- [ms-seed-read-hidden] status=closed@<GREEN-sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_seed_visible.md repo=mnemonic-secret :: ms turned echo off for seed reads at a terminal (stdin records, --in <tty>, the hashlock phrase); Brian 2026-12-09 wants a typed seed visible; echo is left as it is and the hint drops (typing is hidden) (2026-12-09: fixed).`
- `- [in-dev-tty-echoes] status=wontfix@brian-2026-12-09-seed-visible grade=N kind=secret owner=none filed=2026-11-19 src=coordinator/agent-reports/review-directfix-ms-hashlock-echo.md repo=mnemonic-secret :: --in /dev/tty showing a typed seed is the wanted behaviour under Brian's 2026-12-09 ruling; FIX_seed_visible removes the echo-off added there (2026-12-09: withdrawn by ruling).`
- `- [ms-in-console-nonunix-no-echo-notice] status=wontfix@brian-2026-12-09-seed-visible grade=N kind=secret owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms61-s1-1202.md#m2 repo=mnemonic-secret :: --in CONIN$ showing a typed seed with no notice is the wanted behaviour under the 2026-12-09 ruling (2026-12-09: withdrawn by ruling).`
- `- [ms-echo-warn-nonunix-every-read] status=closed@<GREEN-sha> grade=N kind=ux owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: no seed read turns echo off, so the non-unix build no longer warns before them; the passphrase prompt keeps its own (input will be visible) (2026-12-09: fixed by FIX_seed_visible D3).`
- `- [ms-echo-warn-site-untested] status=closed@<GREEN-sha> grade=M kind=test owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: the read_in_file and read_phrase_stdin warn sites are removed by FIX_seed_visible; read_stdin's is tracked by ms-read-stdin-echo-guard-unreachable (2026-12-09: moot).`
- `- [ms-read-stdin-echo-guard-unreachable] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_seed_visible.md refs=ms-echo-warn-site-untested repo=mnemonic-secret :: parse::read_stdin turns echo off only when stdin is a terminal, but its one caller (passphrase_input.rs:475, the passphrase path) calls it only when stdin is not one; after FIX_seed_visible no production path prints ECHO_SHOWN_WARNING; remove the guard or keep it as defence (passphrase unit decides).`

Added 2026-12-24 (rows ms-seedvis-moot-records and ms-seedvis-closure-src-carry; the four closure lines above now
carry their filing `src`). Also mooted by the ruling: `hashlock-echo-bool-ignored` (seed reads no longer turn echo
off) and the `hashlock-phrase-stdin-echoes-the-phrase-at-a-terminal` entry (ruling Q1 shows the phrase on purpose);
`ms-changelog-restore-wording` is already recorded `wontfix@brian-2026-12-09`. `in-dev-tty-echoes` was filed as a
Nit, so its line says N.

secret-criticals rows the ruling withdraws (coordinator action, not new findings): `in-dev-tty-echoes` (M, open)
and `ms-in-console-nonunix-no-echo-notice` (N, open) become "withdrawn by ruling 2026-12-09" at the GREEN merge;
`hashlock-phrase-stdin-echo` (I, FIXED ms#29) and `ms-hashlock-phrase-stdin-terminal-echo` (I, closed) are reversed
by ruling Q1 (the phrase is shown again on purpose) and want that note; `hashlock-echo-restore-and-notty-untested`
(M, open) is unchanged in substance (X4, P5 and `echo_is_restored_*` pin restore; `decode_stdin_pipe_*` pins the
non-tty path).

SECRET none. (No path here moves key material to a new place. A seed typed at a terminal now reaches the screen and
the terminal's scrollback, which the ruling and coordinator ruling Q3 accept; the passphrase reads are unchanged,
P1-P6.)

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, `cargo nextest run --locked`, the docs and mutation-test jobs),
or a `gate-receipt.sh check` exit 0 on that head; plus the 38 rows re-run on the GREEN binary with
`ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh design/FIX_seed_visible.rows.tsv "$PWD/target/debug" <OUT>`,
each row matching its GREEN column, pins unchanged.

## Appendix: RED run at 27395ef (verbatim runner output)

### V0
$ command -v ms; ms --version
exit=0
--- stdout
/scratch/cache/fix-seed-visible-1209/bin-base/ms
ms 0.24.0
--- stderr
### V1
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms decode' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V2
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; (sleep 1; printf '%s\n' "$PH"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms encode --phrase -' /dev/null 2>/dev/null | grep -c 'abandon abandon'
exit=1
--- stdout
0
--- stderr
### V3
$ (sleep 1; printf '%032d\n' 0; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms encode --hex -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x '0\{32\}'
exit=1
--- stdout
0
--- stderr
### V4
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms combine -' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V5
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n' "$M" > m.txt; PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; (sleep 1; printf '%s\n' "$PH"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms verify --in m.txt --phrase -' /dev/null 2>/dev/null | grep -c 'abandon abandon'
exit=1
--- stdout
0
--- stderr
### V6
$ (sleep 1; printf '%032d\n' 0; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms derive --hex - --network testnet' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x '0\{32\}'
exit=1
--- stdout
0
--- stderr
### V7
$ (sleep 1; printf '%064d\n' 0; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms hashlock --hex -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x '0\{64\}'
exit=1
--- stdout
0
--- stderr
### V8
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms decode --in /dev/tty' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V9
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms decode --in /dev/stdin' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V10
$ (sleep 1; printf 'correct horse battery staple\n'; sleep 1) | timeout 6 script -qfec 'ms hashlock --kind sha256 --hashlock-phrase-stdin' /dev/null 2>/dev/null | grep -c 'horse battery'
exit=1
--- stdout
0
--- stderr
### V11
$ (sleep 1; printf 'correct horse battery staple\n'; sleep 1) | timeout 6 script -qfec 'ms hashlock --kind sha256 --hashlock-phrase -' /dev/null 2>/dev/null | grep -c 'horse battery'
exit=1
--- stdout
0
--- stderr
### V12
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; (sleep 1; printf '%s\n' "$PH"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms split -k 2 -n 3 --in -' /dev/null 2>/dev/null | grep -c 'abandon abandon'
exit=1
--- stdout
0
--- stderr
### V13
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms decode' /dev/null 2>/dev/null | tr -d '\r' | head -n 3
exit=0
--- stdout
ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)

entropy: 00000000000000000000000000000000
--- stderr
### V14
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms inspect -' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V15
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms combine --in /dev/tty' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V16
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms derive --network testnet' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### V17
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'ms decode' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=1
--- stdout
0
--- stderr
### H1
$ sleep 3 | timeout 2 script -qfec 'ms decode' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr
### H2
$ sleep 3 | timeout 2 script -qfec 'ms encode --hex -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the hex string from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr
### H3
$ sleep 3 | timeout 2 script -qfec 'ms encode --phrase -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the phrase from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr
### H4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; sleep 3 | timeout 2 script -qfec 'ms verify --in m.txt --phrase -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the phrase from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr
### H5
$ sleep 3 | timeout 2 script -qfec 'ms repair --ms1 -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr
### H6
$ sleep 3 | timeout 2 script -qfec 'ms combine -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the shares from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr
### H7
$ sleep 3 | timeout 2 script -qfec 'ms derive --hex - --network testnet' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the hex string from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr
### H8
$ sleep 3 | timeout 2 script -qfec 'ms hashlock --hex -' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'ms: reading the hex string from stdin — end with Ctrl-D.'
exit=1
--- stdout
0
--- stderr
### H9
$ sleep 3 | timeout 2 script -qfec 'ms decode' /dev/null 2>/dev/null | grep -c 'typing is hidden'
exit=0
--- stdout
1
--- stderr
### P1
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; (sleep 1; printf 'TREZOR\n'; sleep 1.5) | timeout 6 script -qfec 'ms derive --in m.txt --passphrase-stdin --network testnet' /dev/null 2>/dev/null | grep -c TREZOR
exit=1
--- stdout
0
--- stderr
### P2
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; (sleep 1; printf 'TREZOR\n'; sleep 1.5) | timeout 6 script -qfec 'ms derive --in m.txt --passphrase - --network testnet' /dev/null 2>/dev/null | grep -c TREZOR
exit=1
--- stdout
0
--- stderr
### P3
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; (sleep 1; printf 'TREZOR\n'; sleep 1.5) | timeout 6 script -qfec 'ms derive --in m.txt --passphrase-stdin --network testnet' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'Enter passphrase: '
exit=0
--- stdout
1
--- stderr
### P4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; (sleep 1; printf 'TREZOR\nzzaheadzz\n'; sleep 1.5) | timeout 6 script -qfec 'ms derive --in m.txt --passphrase-stdin --network testnet' /dev/null 2>/dev/null | tr -d '\r' | grep -e zzaheadzz -e '^note: discarded'
exit=0
--- stdout
note: discarded 1 line(s) typed after the passphrase (not run, not used; not shown)
--- stderr
### P5
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; (sleep 1; printf 'TREZOR\n'; sleep 1.5) | timeout 6 script -qfec 'ms derive --in m.txt --passphrase-stdin --network testnet; stty -a' /dev/null 2>/dev/null | grep -c -w -e '-echo'
exit=1
--- stdout
0
--- stderr
### P6
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; printf 'TREZOR\n' | ms derive --in m.txt --passphrase-stdin --network testnet 2>&1 | grep -c b4e3f5ed
exit=0
--- stdout
1
--- stderr
### X1
$ (sleep 1; printf 'correct horse battery staple\nzzaheadzz\n'; sleep 1) | timeout 6 script -qfec 'ms hashlock --kind sha256 --hashlock-phrase-stdin' /dev/null 2>/dev/null | grep -c 'discarded'
exit=1
--- stdout
0
--- stderr
### X2
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'stty -echo; ms decode' /dev/null 2>/dev/null | grep -c entrsqqq
exit=1
--- stdout
0
--- stderr
### X3
$ (sleep 1; printf 'correct horse battery staple\n'; sleep 1) | timeout 6 script -qfec 'ms hashlock --kind sha256 --hashlock-phrase-stdin' /dev/null 2>/dev/null | tr -d '\r' | grep -c -x -F 'Type the hashlock phrase, then Enter.'
exit=0
--- stdout
1
--- stderr
### X4
$ M=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; (sleep 1; printf '%s\n' "$M"; sleep 0.5; printf '\004'; sleep 1) | timeout 6 script -qfec 'ms decode; stty -a' /dev/null 2>/dev/null | grep -c -w -e '-echo'
exit=1
--- stdout
0
--- stderr
### X5
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode 2>&1 >/dev/null | grep -c -e 'from stdin' -e 'echo'
exit=1
--- stdout
0
--- stderr
