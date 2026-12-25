# FIX_in_dash_stdin: `ms <verb> --in -` reads stdin (§6j J1)

> Superseded note (2026-12-24): what this document says about turning terminal echo off for seed reads is replaced by `design/FIX_seed_visible.md`.

Small-fix track. Repo mnemonic-secret, branch `fix/in-dash-stdin-1208` from master `a0590f5`. Crate `ms-cli`
only. No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Sources that bind:
- Brian 2026-12-08 (coordinator `memory/in-dash-is-stdin-1208.md`): `-` is stdin for every input-file flag in
  every tool; a file literally named `-` is reached as `./-`.
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j **J1** at `54ec8838` (branch
  `design/me-stdio-6j-1208`); its test row is R1 below. Deviation-table row 1 of coordinator
  `agent-reports/architect-stdio-contract-1208.md` §B ("ms, all `--in` verbs, `--in -`, rc 32").
- Input: coordinator `agent-reports/recon-in-dash-stdin-1208.md` (ms rows, §2, FIX-ms).

Scope boundary: J1 only. J2 (the shared "both read stdin" text), J3 (terminal hint), J4 (BOM, joined lines),
J6 (`--out -`) and the rest go to the later `design/FIX_stdio_contract.md`. Where J1 makes a second stdin reader
possible, this fix routes `--in -` into the refusal that already exists for the positional `-` and keeps that
refusal's text; J2 re-words those texts later.

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin, `--locked`, `cargo nextest run`,
never `--release`.

**No STOP is open.**

## 1. The defect (measured at a0590f5)

Every `--in` goes through `crates/ms-cli/src/parse.rs:123` `read_in_file`, which opens the path; its doc comment
(`parse.rs:119-122`) says "It never falls back to stdin". `ms combine --in` reads through the same function
(`cmd/combine.rs:88`). So `--in -` on all nine verbs (decode, inspect, verify, repair, derive, hashlock, encode,
split, combine) exits 32 with `error: failed to read the --in file: No such file or directory (os error 2)`
(rows R1-R9, R13, R15, R16 below). The positional `-` (and `--ms1 -`, `--phrase -`) reads stdin.

## 2. The rule (decided here; every point is in a RED row)

D1. `--in -` (the value exactly the one byte `-`) is the verb's own stdin channel: it behaves exactly as the
    positional `-` does on decode, inspect, verify, derive, hashlock and combine, as `--ms1 -` on repair, and as
    `--phrase -` on encode and split. Same bytes read, same stdout, stderr and exit code, the same echo-off at a
    terminal (`parse.rs:196-198`), the same empty-input text (`error: the input is empty (stdin)`, exit 2, R13;
    combine: R15). Any other value, `./-` included, is a path, read as today (R14).
D2. `Source::reads_stdin` (`parse.rs:66`) is true for `--in -`. That carries `--in -` into the two stdin guards
    that already exist, with their texts unchanged:
    - `ms derive --in - --passphrase-stdin` and `--in - --passphrase -`: exit 64, `error: cannot read both the
      entropy source and --passphrase from stdin (one stdin per invocation)` (R10, R11). Without this, the ms1
      read drains stdin and the passphrase reads empty: a different wallet at exit 0.
    - `ms verify --in - --phrase -`: exit 64, `error: cannot read both ms1 and --phrase from stdin` (R12).
    `--in -` with the positional `-` stays refused as today: clap's `conflicts_with = "ms1"` on decode, inspect
    and verify, the arg groups on derive, repair, encode and split, the `chosen.len()` source count on hashlock,
    and `read_shares`' "cannot read shares from both ..." on combine. No new text.
D3. `ms encode --in -` and `ms split --in -` with input that is not a phrase print what `--phrase -` prints:
    the BIP-39 error only, without the `note: --in reads a PHRASE ...` redirect (R16). That note's command
    (`ms encode --hex - < 'FILE'`) redirects from a file, which a stdin read has none of.
D4. Help text: the first paragraph of each of the nine `--in` doc comments gains one sentence (§3.2).
D5. Under `--allow-argv-secret`, a material placeholder `-` never becomes the value of `--in`. `--in` written
    directly before `--allow-argv-secret` keeps that token as its next argument, so clap refuses the missing
    value: exit 64, `error: a value is required for '--in <FILE>' but none was supplied` (R17, R18). Without
    this, `ms encode --in --allow-argv-secret '<phrase>'` dropped the argv phrase and encoded stdin's phrase at
    exit 0. `--out` is unchanged here (J6 owns it).

## 3. Changes

### 3.1 Code

- `crates/ms-cli/src/parse.rs`: `Source::new` maps `in_path == Some(Path::new("-"))` to the stdin form (no
  `in_path`, `arg = Some("-")`) when `arg` is `None`, so `reads_stdin`, `empty` and `read_raw` treat it as the
  positional `-` (D1, D2). The channel stays as the caller named it. When `arg` is `Some(_)` the pair is left as
  given, so the existing "cannot read from both --in ... and the argument channel" usage refusal still fires.
- `crates/ms-cli/src/parse.rs:119-122`, the `read_in_file` doc comment: old (matches once)
  "**It never falls back to stdin, and that is the control the row-1 gate
  carries.** A `--in` typo that quietly read a terminal would look like a hang;
  one that quietly read the previous stage of a pipeline would engrave the
  wrong card at exit 0."
  -> new "**It never falls back to stdin.** `--in -` is stdin, but `Source::new` turns it into the stdin form
  before this function is reached (§6j J1); only a path gets here, so a mistyped `--in` path still fails
  rather than reading a terminal or the previous stage of a pipeline."
- `crates/ms-cli/src/cmd/combine.rs` `read_shares`: `in_path == Some("-")` with no positional shares runs the
  positional `-` branch (one share per line from stdin, display separators stripped per line, the same empty
  text, R9, R15).
- `crates/ms-cli/src/cmd/encode.rs` `phrase_parse_error`: no note when `in_path` is `-` (D3). The caller passes
  the path as given; the test is `p == Path::new("-")`.
- `crates/ms-cli/src/cmd/derive.rs:452-456`: nothing to add. `ms1_src.reads_stdin()` is true for `--in -`
  after the `Source::new` change; the `path_is_stdin` arm stays for `/dev/stdin` and fd-0 paths.
- `crates/ms-cli/src/argv_guard.rs` `substitute_with`, the bh-ms-C1 arm (`if token == "--in" || token == "--out"`):
  between the arm `Some(next) if next != ALLOW_FLAG => { out.push(next.clone()); i += 2; }` and `_ => i += 1,`
  add the arm
  `Some(next) if argv[i] == "--in" => { out.push(next.clone()); i += 2; }`
  with the comment "§6j J1: `--in -` is stdin, so a material placeholder `-` must never become the value of
  `--in`. Keep the override token after it; clap refuses the missing value (exit 64)." (`token` is moved by the
  `out.push(token)` above, hence `argv[i]`.) (D5)

### 3.2 Help text (`--help`; each "old" matches once in its file)

| file | old | new |
|---|---|---|
| `cmd/decode.rs:37` | `/// Read the ms1 string from FILE instead of argv or stdin.` | `/// Read the ms1 string from FILE instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `cmd/inspect.rs:40` | same old | same new |
| `cmd/verify.rs:35` | same old | same new |
| `cmd/derive.rs:42` | same old | same new |
| `cmd/repair.rs:110` | same old | same new |
| `cmd/hashlock.rs:66` | `/// Read the ms1 string from FILE (the six reading verbs' meaning of --in).` | `/// Read the ms1 string from FILE (the six reading verbs' meaning of --in). `-` reads stdin; a file named `-` is `./-`.` |
| `cmd/combine.rs:52` | `/// Read the shares from FILE, ONE PER LINE, instead of argv or stdin.` | `/// Read the shares from FILE, ONE PER LINE, instead of argv or stdin. `-` reads stdin; a file named `-` is `./-`.` |
| `cmd/encode.rs:66` | `/// Read the BIP-39 PHRASE from FILE (never hex — use `--hex - < FILE`).` | `/// Read the BIP-39 PHRASE from FILE (never hex — use `--hex - < FILE`). `-` reads stdin; a file named `-` is `./-`.` |
| `cmd/split.rs:65` | same as encode's old | same as encode's new |

The appended sentence is the same in every repo of this fix (WORDING_REVIEW row W1, §8).

### 3.3 Spec delta

ms's own specs define no `--in` rule to change: `design/SPEC_ms_cli_v0_1.md:459` (exit 32: "`--in` missing or
unreadable; stdin unreadable") and `:460` (exit 64: "two readers on one stdin, `--in` with an argument") still
hold word for word. The channel rule lives in the constellation spec (§6b, §6j J1), which the §6j branch already
carries. `design/SPEC_ms_hashlock.md:472`, `:883` and `:936` record a measurement of `me` 0.8.0 (`--in -` is a
path there); they stay as history. Recorded, not edited.
`design/FIX_bughunt1119_ms_argv_substitute.md:22-23` and `:55` record that `--in -` named a file `./-`; D5 keeps
that FIX's guarantee (the value of `--in` is never material) now that `--in -` is stdin. Recorded, not edited.

### 3.4 CHANGELOG

Under `## ms-cli [Unreleased]`, a `### Fixed` entry (create the heading if absent):
"- **`--in -` reads stdin** on every verb that takes `--in` (§6j J1). It used to open a file named `-` and exit
32. A file named `-` is `--in ./-`. `ms derive --in - --passphrase-stdin` and `ms verify --in - --phrase -` are
refused as two readers on one stdin (exit 64), as the positional `-` already is."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `ms <verb> --in -` (9 verbs) | exit 32, `error: failed to read the --in file: No such file or directory (os error 2)` | reads stdin; output and exit as the positional `-` (D1) |
| `ms derive --in - --passphrase-stdin` / `--passphrase -` | exit 32 (same ENOENT text) | exit 64, existing derive text (D2) |
| `ms verify --in - --phrase -` | exit 32 | exit 64, existing verify text (D2) |
| `ms <verb> --in -` with empty stdin | exit 32 | exit 2, the positional `-`'s empty text |
| `ms <verb> --in --allow-argv-secret <material>` | exit 32 (ENOENT text) | exit 64, `error: a value is required for '--in <FILE>' but none was supplied` (D5) |
| `--help` of the nine verbs | §3.2 old | §3.2 new |

No new exit code; no new error text (every text after the change is one the positional `-` prints today).

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory with the base binaries (`cargo build --locked --bins` at
a0590f5) first on PATH; runner and rows: coordinator-side `/scratch/cache/fix-in-dash-1208/run-rows.sh` with
`design/FIX_in_dash_stdin.rows.tsv` (committed here, one row per line: id, TAB, command). An `O` row is the
oracle: today's positional form, whose output the `R` row must equal after the fix (stdout, stderr and exit, byte
for byte). Measured RED output is in the appendix.

| row | command (see the .tsv for the exact bytes) | RED (today) | GREEN (after) |
|---|---|---|---|
| R1 | `printf '%s\n' <ms1> \| ms decode --in -` (§6j J1's test) | exit 32, ENOENT text | = O1 (exit 0, `entropy:`/`phrase:`/`language:`) |
| R2 | `… \| ms inspect --in -` | exit 32 | = O2 (exit 0) |
| R3 | `… \| ms verify --in -` | exit 32 | = O3 (exit 0, `OK: valid v0.1 entr (12 words, 50 chars)`) |
| R4 | `… \| ms repair --in -` | exit 32 | = O4 (`--ms1 -`; exit 0) |
| R5 | `… \| ms derive --in - --network testnet` | exit 32 | = O5 (exit 0, `master_fingerprint:  73c5da0a`) |
| R6 | `… \| ms hashlock --in -` | exit 32 | = O6 (exit 2, `error: that is a seed backup, not a hashlock preimage; …`) |
| R7 | `<phrase> \| ms encode --in -` | exit 32 | = O7 (`--in p.txt`; exit 0, stdout the ms1) |
| R8 | `<phrase> \| ms split --in - -k 2 -n 3 \| wc -l` | stdout `0` | stdout `3` |
| R9 | `ms split … \| head -n 2 \| ms combine --in -` | exit 32 | = O9 (exit 0) |
| R10 | `… \| ms derive --in - --passphrase-stdin --network testnet` | exit 32 | = O10 (exit 64, `error: cannot read both the entropy source and --passphrase from stdin (one stdin per invocation)`) |
| R11 | `… \| ms derive --in - --passphrase - --network testnet` | exit 32 | exit 64, O10's text |
| R12 | `… \| ms verify --in - --phrase -` | exit 32 | = O12 (exit 64, `error: cannot read both ms1 and --phrase from stdin`) |
| R13 | `ms decode --in - < /dev/null` | exit 32 | = O13 (exit 2, `error: the input is empty (stdin)`) |
| R14 | `printf … > ./-; ms decode --in ./- …` | exit 0 (passes today; pin) | unchanged |
| R15 | `ms combine --in - < /dev/null` | exit 32 | = O15 (exit 2, `error: the input is empty: expected at least one share (positional or via stdin with '-')`) |
| R16 | `printf '%s\n' 000…0 \| ms encode --in -` | exit 32 | = O16 (exit 2, the BIP-39 word-count error, no note) |
| R17 | `printf '<legal winner phrase>\n' \| ms encode --in --allow-argv-secret '<abandon phrase>'` | exit 32, ENOENT text | exit 64, `error: a value is required for '--in <FILE>' but none was supplied` (D5) |
| R18 | `ms decode --in --allow-argv-secret <ms1> < /dev/null 2>&1 \| tail -n 3` | exit 0 (pipeline), stdout `error: failed to read the --in file: …` | stdout `error: a value is required for '--in <FILE>' but none was supplied` then the clap help line (D5) |

RED rows run: 18 R rows plus 13 O rows (31), all as printed, on `a0590f5`.

## 6. Tests

New file `crates/ms-cli/tests/in_dash_stdin.rs`, one test per row, named exactly:
`in_dash_r1_decode_reads_stdin`, `in_dash_r2_inspect_reads_stdin`, `in_dash_r3_verify_reads_stdin`,
`in_dash_r4_repair_reads_stdin`, `in_dash_r5_derive_reads_stdin`, `in_dash_r6_hashlock_reads_stdin`,
`in_dash_r7_encode_reads_stdin`, `in_dash_r8_split_reads_stdin`, `in_dash_r9_combine_reads_stdin`,
`in_dash_r10_derive_passphrase_stdin_refused`, `in_dash_r11_derive_passphrase_dash_refused`,
`in_dash_r12_verify_phrase_dash_refused`, `in_dash_r13_empty_stdin_text`, `in_dash_r14_dot_slash_dash_is_a_file`,
`in_dash_r15_combine_empty_stdin_text`, `in_dash_r16_encode_bad_phrase_no_note`,
`in_dash_r17_override_placeholder_never_binds_to_in` (R17: exit 64, stderr contains `a value is required for
'--in <FILE>'`, stdout empty), `in_dash_r18_decode_override_placeholder_refused` (R18 without the pipe: exit 64,
same text). Each R test runs its O form in
the same test and asserts equal stdout, stderr and exit (R8: stdout lines = 3; R11: O10's text; R14: exit 0).
Unit test in `parse.rs`: `in_dash_source_reads_stdin` (`Source::new(None, Some("-")).reads_stdin()` is true;
`Source::new(None, Some("./-"))` is false).
Tests that change: one. `argv_guard.rs` `substitute_in_before_allow_flag_takes_no_value` expects
`argv(&["encode", "--in", ALLOW_FLAG])` (was `argv(&["encode", "--in"])`), D5. `argv_guard.rs:1200`
`substitute_path_rule_stops_at_dashdash` has `-` as an override placeholder after `--`, not an `--in` value, and
is unchanged.

## 7. Manual lockstep

`docs/manual/src/40-cli-reference/43-ms.md` (nine `--in` table rows) belongs to the toolkit FIX doc
(mnemonic-toolkit `design/FIX_in_dash_stdin.md` §M-ms), which lands with or after this.

## 8. Records

WORDING_REVIEW (to log): W1 the help sentence "`-` reads stdin; a file named `-` is `./-`." (all repos of this
fix). No other new wording (D1-D3 and D5 reuse existing texts; D5's is clap's own).

FOLLOWUPS lines (listed for direct push after merge; none in this PR):
- `- [ms-in-dash-stdin] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-08 src=design/FIX_in_dash_stdin.md :: ms --in - opened a file named -; now stdin on all nine verbs (§6j J1).`

SECRET none. (`--in -` today fails closed at ENOENT; the D2 guard closes the derive empty-passphrase path the fix
would otherwise open, R10/R11.)

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, nextest `--locked`, the docs and mutation jobs), plus the 31
rows (18 R, 13 O) re-run on the GREEN binary, each R equal to its O, except R17 and R18 (exit 64, D5).

## Appendix: RED run at a0590f5 (verbatim runner output; each stream capped at 12 lines)

```
### R1
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O1
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode -
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
--- stderr
note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R2
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms inspect --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O2
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms inspect -
exit=0
--- stdout
OK: would decode v0.1

hrp: ms
threshold: 0
tag: entr
share_index: s
prefix_byte: 0x00
payload_bytes: 00000000000000000000000000000000
checksum_valid: true
kind: entr
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R3
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms verify --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O3
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms verify -
exit=0
--- stdout
OK: valid v0.1 entr (12 words, 50 chars)
--- stderr
### R4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 -
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R5
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms derive --in - --network testnet
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O5
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms derive - --network testnet
exit=0
--- stdout
master_fingerprint:  73c5da0a
language:            english (DEFAULT)
--- stderr
note: --language defaulted to english; the master fingerprint and xpub depend on the wordlist language (record it alongside the backup)
note: stdout is watch-only — public keys only, cannot spend
### R6
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms hashlock --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O6
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms hashlock -
exit=2
--- stdout
--- stderr
error: that is a seed backup, not a hashlock preimage; a preimage plate reads ms10hash... (32 bytes, 64 hex characters)
### R7
$ { printf 'abandon %.0s' $(seq 11); echo about; } | ms encode --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O7
$ { printf 'abandon %.0s' $(seq 11); echo about; } > p.txt; ms encode --in p.txt
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R8
$ { printf 'abandon %.0s' $(seq 11); echo about; } | ms split --in - -k 2 -n 3 | wc -l
exit=0
--- stdout
0
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### R9
$ { printf 'abandon %.0s' $(seq 11); echo about; } > p.txt; ms split --in p.txt -k 2 -n 3 2>/dev/null | head -n 2 | ms combine --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O9
$ { printf 'abandon %.0s' $(seq 11); echo about; } > p.txt; ms split --in p.txt -k 2 -n 3 2>/dev/null | head -n 2 | ms combine -
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
kind: entr
--- stderr
note: these shares carry no wordlist language, so the phrase is shown in the default 'english'; if your wallet was created with a different wordlist, recombine with --to ms1 and decode that card with `ms decode --language <lang>`.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R10
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms derive --in - --passphrase-stdin --network testnet
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### R11
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms derive --in - --passphrase - --network testnet
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### R12
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms verify --in - --phrase -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### R13
$ ms decode --in - < /dev/null
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O13
$ ms decode - < /dev/null
exit=2
--- stdout
--- stderr
error: the input is empty (stdin)
### R14
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > ./-; ms decode --in ./- 2>/dev/null | head -n 2
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
--- stderr
### O10
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms derive - --passphrase-stdin --network testnet
exit=64
--- stdout
--- stderr
error: cannot read both the entropy source and --passphrase from stdin (one stdin per invocation)
### O12
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms verify - --phrase -
exit=64
--- stdout
--- stderr
error: cannot read both ms1 and --phrase from stdin
### R15
$ ms combine --in - < /dev/null
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O15
$ ms combine - < /dev/null
exit=2
--- stdout
--- stderr
error: the input is empty: expected at least one share (positional or via stdin with '-')
### R16
$ printf '%s\n' 0000000000000000000000000000000000 | ms encode --in -
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### O16
$ printf '%s\n' 0000000000000000000000000000000000 | ms encode --phrase -
exit=2
--- stdout
--- stderr
error: BIP-39 word count 1 invalid (must be 12, 15, 18, 21, or 24)
### R17
$ printf 'legal winner thank year wave sausage worth useful legal winner thank yellow\n' | ms encode --in --allow-argv-secret 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'
exit=32
--- stdout
--- stderr
error: failed to read the --in file: No such file or directory (os error 2)
### R18
$ ms decode --in --allow-argv-secret ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f < /dev/null 2>&1 | tail -n 3
exit=0
--- stdout
          and `shred -u` any file you pasted it from.
      (On zsh, `history -d` does NOT delete -- -d prints timestamps. It would report success and purge nothing. Editing the file on its own is the SAME trap, measured on stock zsh 5.9.2 and bash 5: the entry is only in memory, sed exits 0 having changed a file that never held it, and the shell saves it at exit anyway.)
error: failed to read the --in file: No such file or directory (os error 2)
--- stderr
```
