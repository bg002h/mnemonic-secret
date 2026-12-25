# FIX_stdio_contract: ms stdio contract (§6j J3, J4, J6, J8, J10)

Small-fix track. Repo mnemonic-secret, branch `fix/stdio-contract-ms-1209` from master `ef41480` (after ms#71).
Crate `ms-cli` only. No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09.

Sources that bind:
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j (the script contract, lines 1444-1817) and
  §6h (line 1365) at me master `e2e3d2e281453b6e565be9c95711df24ec70dccf` (me#95; the §6j text is the branch
  `design/me-stdio-6j-1208` text at `54ec8838`, accepted 2026-12-09). Rules used: J3, J4, J6, J8, J10.
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §D item 1 (ms) and its §B rows 12, 19, 24, 26, 27,
  33, 35, 43.

**Scope.** J6 `--out -` (row 27); J8 in==out (row 33) and the replace notice (row 35); J4 BOM (rows 19, 24) and
the joined-lines notice (row 26); J3 terminal hint (row 12); J10 leading-dash remedy (row 43). **Out of scope:**
row 25 (the passphrase BOM / trailing-space warning) and anything that needs `--passphrase-exact`; they belong to
the passphrase-convention unit (ruling 2026-12-09). This fix therefore never touches the passphrase reader:
`parse::read_stdin` as the passphrase path calls it (`passphrase_input.rs:445`) keeps its bytes, and R37 pins
that. J2 (the shared "both read stdin" text) is not in §D item 1 for ms and is not done here.

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin (cargo 1.85.0), `--locked`,
`cargo nextest run`, never `--release`.

**No STOP is open.** Every point §6j leaves to the tool is decided in §2 (D-rows); each holder-visible wording
is listed for WORDING_REVIEW in §8.

## 1. The defect (measured at ef41480)

Rows refer to §5; full output in the appendix.

- **J6.** `--out -` opens a file named `-` (mode 0600) on encode, split, repair and hashlock, `--random`
  included, and `--out - --json` succeeds with a file (R1-R7). `ms encode --phrase - --out
  --allow-argv-secret <phrase>` binds the guard's `-` placeholder to `--out` and writes `./-` at exit 0 (R8).
- **J8.** `--in F --out F` is not refused: encode replaces the phrase file with the ms1 (R10, R11 through a
  symlink), repair and hashlock rewrite their input (R14, R15). Split refuses at exit 8 with its "already
  exists" text (R13), which does not say why. Replacing an existing `--out` file prints nothing (R17, R18,
  R24, R25).
- **J4 BOM.** One leading U+FEFF fails every record read: `ms decode` stdin `error: string length 53 not in v0.1
  set [50, 56, 62, 69, 75]` rc 2 (R30, architect row 19); `ms encode --in bp.txt` prints the hex note and
  `unknown BIP-39 word at position 0` rc 2 (R31, row 24); `--in` with CRLF (R32), `--hex -` (R33), combine on
  stdin and `--in` (R34, R35: `invalid character '﻿' (not in codex32 alphabet)`).
- **J4 joined lines.** Two ms1 lines on stdin: `error: string length 100 not in v0.1 set [50, 56, 62, 69, 75]`
  with no word that the lines were joined (R41, row 26); a chunked ms1 over two lines, a phrase over two lines
  and hex over two lines succeed silently (R42, R44, R47, R49).
- **J3.** At a terminal, every ms stdin read waits with no line (R50-R57, R62).
- **J10.** `ms decode --in -lead.txt` prints `error: unexpected argument at position 3 (not echoed)` and no remedy
  (R70, R71, R73, R74).

**Re-measure (ruling 2: rows 19, 24, 26 on ms origin/master after ms#71, ef41480).** None is fixed, so none is
dropped. Measured with `ms 0.24.0` built at ef41480:
- row 19 (R30): `printf '\xef\xbb\xbf%s\n' <ms1> | ms decode` -> rc 2, `error: string length 53 not in v0.1 set
  [50, 56, 62, 69, 75]`.
- row 24 (R31): `ms encode --in bp.txt` (BOM + abandon phrase) -> rc 2, `note: --in reads a PHRASE and never
  sniffs the file's contents. If the --in file holds hex entropy, use the hex channel:` / `ms encode --hex - <
  'bp.txt'`, then `error: unknown BIP-39 word at position 0 (not in selected wordlist; did you pick the right
  --language?)`.
- row 26 (R41): two ms1 lines on stdin -> rc 2, `error: string length 100 not in v0.1 set [50, 56, 62, 69, 75]`.

## 2. The rule (decided here; every point is in a RED row)

### J6 `--out -`

D1. On encode, split, repair and hashlock, `--out -` (the value exactly the one byte `-`) is mapped to "no
    `--out`" at the start of `run`, before every other check: stdout, every stderr line, gate and exit code are
    those of the same command without `--out` (R1 = O1, R4 = O4, R5, R6 = O6). `./-` and every other value is a
    path, as today. No file `-` is created.
D2. `--out -` with `--json` is refused with exit 64 (USAGE), judged from argv before anything is read:
    `error: --out - and --json both write to stdout; give --out FILE, or leave out --out.` Under `--json` the
    refusal is the usual JSON usage envelope on stdout (the message is the text after `error: `), as every ms
    usage error under `--json` is today (R2, R7).
D3. `ms hashlock --random` with `--out -` is refused with exit 64 and the widened text `error: --random needs
    --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)`
    (R3). Under `--random` this refusal is checked in place of D2's, so `--random --out - --json` prints the
    `--random` text (it names both). The widened text replaces the old one everywhere `--random` without
    `--out` is refused.
D4. Argv guard: the §6j J1 arm (`argv_guard.rs:826`, `Some(next) if argv[i] == "--in"`) applies to `--out`
    too, so `--out --allow-argv-secret` keeps the override token after `--out` and clap refuses the missing
    value: exit 64, `error: a value is required for '--out <FILE>' but none was supplied` (R8). Without this,
    D1 turns the placeholder into stdout and drops the argv value.
D5. `ms gen-man --out <DIR>` is unchanged: a directory, and `-` is a directory named `-` (R9, pin).

### J8 same file, replace notice

D6. On encode, split, repair and hashlock, an `--out` that is the same file as the `--in` file (the same path, a
    symlink or a hard link; `mnemonic_io_lib::write::same_file(Endpoint::Path(out), &[Endpoint::Path(in)])`)
    is refused with exit 8 (REFUSED), before anything is read:
    `error: the --out file and the --in file are the same file (the same path, a symlink or a hard link), and ms
    does not write into a file it reads its input from. Write to a new name.`
    Each side is named by `argv_guard::flag_path` (a warned name replaces `the --in file` / `the --out file`, as
    every ms path error does). It is a `CliError::Refused`, so under `--json` it is the usual envelope. Order: after D1-D4 and the existing stdout-alias refusal. On split, D6 goes immediately before
    `refuse_existing_out` (split.rs:116); the K/N checks keep their place after both, so nothing else moves. On hashlock, D6 goes right after
    `refuse_stdout_alias` (hashlock.rs:417), before `derive()`; `--method` with an ms1 source is then refused at 8 by D6 first (both are
    refusals of a bad command; no row depends on it). When the verb reads stdin (including `--in -`), compare the file on fd 0
    with the output and refuse a match before reading (exit 8, R16). R10-R15.
D7. Replace notice. When `--out FILE` names an existing regular file (the `look_before` `Before::Regular` case,
    following a symlink) and the write succeeds, ms prints one stderr line right after the write and before
    every other line it prints after that point: `ms: replaced <path>`, exit unchanged (R17, R18, R20-R25).
    <path> is the path as given, quoted as §6h quotes a path (me's `shell_word`): a path of letters, digits and
    `_./,:@+-` is printed as it is (R17: `ms: replaced r.txt`); a leading `-` gets `./` (R21: `ms: replaced
    ./-r.txt`); any other path is single-quoted with each `'` written `'\''` (R20: `ms: replaced 'a b.txt'`);
    a path that is not UTF-8 or holds a control character (Unicode category Cc: C0, DEL and C1, Rust `char::is_control`) or a backslash is not printed and the line is `ms:
    replaced the --out file` (R22); the value of a warned `--out` prints its warned name (`ms: replaced the
    --out value (argument N, L characters)`). A symlink is named as given, not its target (R23: `ms: replaced
    l.txt`). No line when FILE did not exist (R19), when the write fails (exit 32 as today), when repair does not
    write (`not_a_card`), or for split and `hashlock --random` (they never replace: R26 pin). Printed in text and
    `--json` mode alike (stderr). The new quoting function lives in `ms-cli` (`out.rs`); `encode.rs`'s `sh_quote`
    (always quotes, for the `--in` note) is unchanged.
    Daybreak 2026-12-13 (MS-01, BRIAN-1 = (b), BRIAN-4): on encode, repair, non-random hashlock, decode and combine an
    existing `--out FILE` is refused (exit 8, after D6: `error: the --out file already exists; ms <verb> will not
    overwrite it (choose another file, or add --replace to overwrite it)`) unless `--replace` is given; D7's notice
    then prints as above. Without `--replace` the write is exclusive (`create_new`). decode and combine gain
    `--out FILE` (A2). D6 extends to decode and combine, and for all six writers also to stdin: `error: the --out file and
    standard input are the same file (the same path, a symlink or a hard link), and ms does not write into a file it
    reads its input from. Write to a new name.` `--replace` lifts neither D6 refusal nor the stdout-alias refusal
    (`SPEC_daybreak_ms1.md` §1.1 DP5). Rows R16-R18 and R20-R25 add `--replace`; R24 and R27 below.

### J4 BOM and joined lines

D8. One leading U+FEFF is removed from a record read, before any other processing: an `--in` file
    (`parse::read_in_file`, which also serves `combine --in`), the stdin form of `Source` (positional `-` or
    omitted, `--in -`, `--ms1 -`, `--phrase -`, `--hex -`), and `combine`'s stdin buffer. Only one: a second
    U+FEFF is left and fails as today (R36, pin). Never: argv values, the passphrase (`read_stdin` itself is
    unchanged, R37 pin: fingerprint `306a48ec`), the hashlock phrase (its own reader keeps its bytes, R38 pin).
    CRLF and blank lines are already tolerated by the whitespace strip (R32 with a BOM and CRLF = O32).
    A second BOM is not stripped: the input then fails its first check at exit 2 (R36).
    removed in place on the `Zeroizing<String>`: `if buf.starts_with('\u{feff}') { buf.drain(..'\u{feff}'.len_utf8()); }`; never through a new `String`.
D9. Joined-lines notice. A single-record read from stdin (the `Source` stdin form of D8; not `--in FILE`
    (R45), not `combine` (one share per line, R48), not the hashlock phrase or the passphrase) counts the
    non-blank lines of what it read (after D8; a line holding only whitespace is blank). When there are two or
    more, it prints, right after the read and before anything else the read leads to, success or failure alike:
    `ms: stdin held <n> lines; <verb> reads one <thing> (its lines are joined)`. <verb> is the subcommand name
    (`decode`, `inspect`, `verify`, `derive`, `repair`, `hashlock`, `encode`, `split`); <thing> is `ms1
    string` for an ms1 read, `phrase` for `--phrase -` (and `--in -` on encode and split), `hex string` for
    `--hex -`. The read result is unchanged (R40-R44, R46, R47, R49; R43 pin: blank lines around one line).
    The override's side channel (`--allow-argv-secret`) is not stdin and never prints it.

### J3 terminal hint

D10. When a stdin read of D8/D9's kind, or `combine`'s stdin read, finds stdin on a terminal, ms first tries to
    turn echo off (as today), then prints one stderr line before reading:
    `ms: reading <what> from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)`.
    <what>: `the ms1 string` (positional ms1, `--in -`, `--ms1 -`), `the phrase` (`--phrase -`, and `--in -`
    on encode and split), `the hex string` (`--hex -`), `the shares` (combine). The `(Or give it with --in
    FILE.)` sentence is printed only where `--in` reads the same input from a file: ms1 reads, the encode and
    split phrase, combine. `--hex -` (encode, split, derive, hashlock) and `--phrase -` on verify and derive end
    the line after `Ctrl-D.` and go on with ` (typing is hidden)` (R52, R54, R57, R62). ` (typing is hidden)` is
    added only when echo was turned off; when it could not be, today's `ECHO_SHOWN_WARNING` line is printed
    first, as now, and the hint ends without it. Not printed: off a terminal (R60 pin), for `--in <tty path>`
    (a path, not stdin), for the passphrase (its own label, R58 pin) and for the hashlock phrase (its own prompt
    `Type the hashlock phrase, then Enter.`, unchanged, R59 pin). Echo-off behaviour is unchanged (R61 pin).
    Implementation note: `parse::read_stdin` keeps its body for the passphrase path; the record reader calls a
    sibling that uses `EchoOff::new_on` directly so it knows whether echo is off.

### J10 leading-dash remedy

D11. In `clap_text::clap_error_text`, an `UnknownArgument` at position N where argv[N] begins with `-` and
    argv[N-1] is, exactly, the name of an option of that subcommand that takes a value (its long `--x` or short
    `-x` form, no `=`) gets a tip after the error line, in the existing tip style:
    `\n\n  tip: a value that begins with '-' is read as a flag; write it as <flag>=VALUE or ./VALUE`.
    <flag> is argv[N-1] as typed (a declared name, never user text). `or ./VALUE` is printed only when that
    option's value is a path (value name `FILE` or `DIR`: `--in`, `--out`); for any other option the remedy
    ends `write it as <flag>=VALUE` (R74: `-k=VALUE`; clap accepts `-k=-2`, measured: exit 64 "not in
    0..=255", a range error, not a parse error). VALUE is the literal word. No tip for a positional (R75): an ms
    positional is material (an ms1, phrase or hex), not a path, so `./VALUE` would be read as material; this
    narrows §6j J10's positional clause for ms (logged in §8). No tip when argv[N-1] carries `=` or is not an
    option (R76). Secret-valued options (`--phrase`, `--passphrase`, `--hashlock-phrase`, `--hex`, `--ms1`)
    never reach this text: the argv guard refuses them first (measured: `ms encode --phrase -abandon` and
    `ms derive --passphrase -x` print the guard's block).

## 3. Changes

### 3.1 Code

- `crates/ms-cli/src/out.rs`: a helper that maps `Some("-")` to `None` and returns the D2 usage error when
  `json` (D1, D2); `refuse_same_file(out, in)` (D6); `shell_word` per §6h and `replaced_notice(path)` (D7),
  called by `write_artifact` callers after a successful write when the path was `Before::Regular`.
- `cmd/encode.rs`, `cmd/split.rs`, `cmd/repair.rs`, `cmd/hashlock.rs` `run`: call D1/D2 first (hashlock: before
  `pick_source`, and D2 skipped under `--random`, D3), then D6 after `refuse_stdout_alias`; print D7 after the
  write (encode, repair, hashlock without `--random`).
- `cmd/hashlock.rs:347`: the D3 text.
- `argv_guard.rs:826`: the arm's guard becomes `--in` or `--out` (D4); its comment names both.
- `parse.rs`: D8 in `read_in_file` and the `Source` stdin form; D9 and D10 in a record-stdin reader that
  `Source::read_raw` calls in place of `read_stdin()`; `Source` carries <what>, the file flag (or none) and the
  verb. `read_stdin()` is unchanged.
- `cmd/combine.rs:132`: the record-stdin reader's D8 and D10 (what = `the shares`, flag `--in`), no D9.
- `clap_text.rs`: D11.

### 3.2 Help text (`--help`; each "old" matches once in its file)

- `cmd/encode.rs`, old `    /// Write the canonical artifact to FILE, **owner-only (0600)**.` -> new: that line,
  then `    ///`, then `    /// \`-\` writes to stdout, as if --out were not given (with --json it is refused,
  exit 64). An --out that is the same file as the --in file is refused (exit 8). Replacing an existing FILE
  prints \`ms: replaced FILE\` on stderr.` (one doc line, wrapped at 80 as the file does).
- `cmd/repair.rs`, same old -> same new.
- `cmd/split.rs`, same old -> that line, `    ///`, `    /// \`-\` writes to stdout, as if --out were not given
  (with --json it is refused, exit 64). An --out that is the same file as the --in file is refused (exit 8).`
- `cmd/hashlock.rs:75`, old `    /// Write the preimage ms1 string here, owner-only; a failed write leaves an
  existing file unchanged. Never suppresses stdout, so stdout must not be this file (refused, exit 8).` -> new
  `    /// Write the preimage ms1 string here, owner-only; a failed write leaves an existing file unchanged, and
  replacing one prints \`ms: replaced FILE\` on stderr. Never suppresses stdout, so stdout must not be this file
  (refused, exit 8), nor the --in file (exit 8). \`-\` means no file: the preimage goes on the card (refused
  with --json or --random, exit 64).`

### 3.3 Spec delta (each old text matches once)

`design/SPEC_ms_cli_v0_1.md`:
- §3.2, old `1. Read until EOF.` -> new `1. Read until EOF. At a terminal, print the §6j J3 hint first (D10).
  Remove one leading U+FEFF (§6j J4); a second is kept.`
- §3.2, old `2. Strip ALL Unicode whitespace (per \`char::is_whitespace\`) from the input.` -> new `2. If the
  input holds two or more non-blank lines, print \`ms: stdin held <n> lines; <verb> reads one <thing> (its
  lines are joined)\` on stderr (§6j J4). Then strip ALL Unicode whitespace (per \`char::is_whitespace\`) from
  the input.`
- §3.2, old `A multi-ms1 file (two ms1 strings separated by blank lines) collapses to one giant invalid token and
  fails loudly with \`Error::UnexpectedStringLength\` — there is no string-splitting silent-pick-first hazard.` ->
  new: that sentence plus ` On stdin the joined-lines line (step 2) says so first.`
- §6 exit table, row 8, old `` `--out` is the file stdout is on; `--out` exists (`split`, `hashlock --random`);``
  -> new `` `--out` is the file stdout is on; `--out` is the `--in` file (§6j J8); `--out` exists (`split`,
  `hashlock --random`);``
- §6 exit table, row 64, old `` two readers on one stdin, `--in` with an argument,`` -> new `` two readers on one
  stdin, `--in` with an argument, `--out -` with `--json` (§6j J6),``

`design/SPEC_ms_hashlock.md`:
- old `- **\`--out FILE\`**: the preimage as an ms1 string, mode \`0600\`, overwriting.` -> new `- **\`--out
  FILE\`**: the preimage as an ms1 string, mode \`0600\`, overwriting (one stderr line \`ms: replaced <path>\`,
  §6j J8). \`--out -\` is no file (§6j J6).`
- old `**\`--random\` refuses (exit 64, naming \`--out\`) unless \`--out FILE\` is given.**` -> new
  `**\`--random\` refuses (exit 64, naming \`--out\`) unless \`--out FILE\` is given; \`--out -\` is stdout and
  does not count (§6j J6): "--random needs --out FILE: a preimage that reaches no file is data loss (--json and
  --out - are stdout and do not count)".**`

### 3.4 CHANGELOG

Under `## ms-cli [Unreleased]`, `### Fixed`:
"- **The stdio contract (§6j J3, J4, J6, J8, J10).** `--out -` writes to stdout (it used to create a file named
`-`); with `--json` it is refused (exit 64), and `hashlock --random` refuses it. An `--out` that is the `--in`
file is refused (exit 8). Replacing an existing `--out` file prints `ms: replaced <path>`. One leading UTF-8 BOM
is ignored in an ms1, phrase, hex or share input; stdin that held several lines says they were joined. A stdin
read at a terminal prints one line saying what it reads and how to end it. A value beginning with `-` after
`--in`/`--out` gets the `--in=VALUE or ./VALUE` remedy."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `ms encode/split/repair/hashlock … --out -` | exit 0, file `./-` | stdout, as without `--out` (D1) |
| `… --out - --json` | exit 0, file `./-` | exit 64, `error: --out - and --json both write to stdout; give --out FILE, or leave out --out.` (envelope on stdout) (D2) |
| `ms hashlock --random` without a file `--out` | exit 64, `… (--json is stdout and does not count)` | exit 64, `… (--json and --out - are stdout and do not count)` (D3) |
| `ms <verb> --out --allow-argv-secret …` | exit 0, file `./-` | exit 64, `error: a value is required for '--out <FILE>' but none was supplied` (D4) |
| `--in F --out F` (also a symlink or hard link) | exit 0, F replaced (split: exit 8 "already exists") | exit 8, D6 text |
| `--out F`, F exists (encode, repair, hashlock) | silent | stderr `ms: replaced <path>` first, exit unchanged (D7) |
| BOM-led record input | exit 2 | as without the BOM (D8) |
| several lines on a single-record stdin | silent | stderr `ms: stdin held <n> lines; <verb> reads one <thing> (its lines are joined)` (D9) |
| stdin read at a terminal | silent wait | stderr `ms: reading <what> from stdin — end with Ctrl-D.[ (Or give it with --in FILE.)] (typing is hidden)` (D10) |
| leading-dash value after a value option | no remedy | `tip: a value that begins with '-' is read as a flag; write it as <flag>=VALUE[ or ./VALUE]` (D11) |
| `--help` of encode, split, repair, hashlock | §3.2 old | §3.2 new |

No new exit code. New texts: D2, D3 (widened), D6, D7, D9, D10, D11.

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory with the base binary (`cargo build --locked --bins` at
ef41480, `ms 0.24.0`) first on PATH. Runner: `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>` (a copy of the FIX_in_dash_stdin runner); rows: `design/FIX_stdio_contract.rows.tsv`
(committed here; id TAB command). R0 prints which binary ran. An `O` row is the oracle: today's output that its
R row must equal after the fix (stdout, stderr and exit, byte for byte). A row marked pin passes today and must
still pass. RED output is in the appendix. `<ms1>` is `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f`
(BIP-39 vector `abandon … about`, entropy 0); `<D>` is the refusal text of D6.

| row | command (exact bytes in the .tsv) | RED (today) | GREEN (after) |
|---|---|---|---|
| R0 | `command -v ms; ms --version` | the bin-base path, `ms 0.24.0` | the GREEN binary's path |
| R1 | `ms encode --phrase - --out - < p.txt` (§6j J6 test) | exit 0, stdout empty, `a file ./- exists` | = O1 (exit 0, stdout the ms1, 4 stderr lines, no file) |
| R2 | `ms encode --phrase - --json --out - < p.txt` (J6 test) | exit 0, JSON, `a file ./- exists` | exit 64, stdout `{"schema_version":"1","error":{"kind":"Usage","message":"--out - and --json both write to stdout; give --out FILE, or leave out --out.","exit_code":64,"details":null}}`, stderr empty, no file |
| R3 | `ms hashlock --kind sha256 --random --out - >/dev/null` (J6 test) | exit 0, `a file ./- exists` | exit 64, stderr `error: --random needs --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)`, no file |
| R4 | `<ms1> \| ms repair --ms1 - --out -` | exit 0, `a file ./- exists` | = O4 |
| R5 | `ms split --in p.txt -k 2 -n 3 --out - 2>/dev/null \| wc -l` | `0`, `a file ./- exists` | `3`, no file |
| R6 | `printf '%064d\n' 0 \| ms hashlock --hex - --out -` | exit 0, `a file ./- exists` | = O6 |
| R7 | `… \| ms hashlock --hex - --json --out - >/dev/null` | exit 0, `a file ./- exists` | exit 64, stderr empty, no file |
| R8 | `ms encode --phrase - --out --allow-argv-secret "$PH" < p.txt 2>&1 \| grep -e '^error' -e '^word count'` | `word count: 12`, `a file ./- exists` | `error: a value is required for '--out <FILE>' but none was supplied`, no file |
| R9 | `ms gen-man --out -` (pin) | exit 0, `a directory ./- exists` | unchanged |
| R10 | `ms encode --in p.txt --out p.txt` | exit 0, `p.txt: <ms1>` | exit 8, stderr `error: ` + `<D>`, `p.txt: abandon … about` |
| R11 | `ln -s p.txt q.txt; ms encode --in p.txt --out q.txt` | exit 0, `p.txt: <ms1>` | as R10 |
| R12 | `ln p.txt h.txt; ms encode --in p.txt --out h.txt` | exit 0, p.txt kept (rename split the link) | as R10 |
| R13 | `ms split --in p.txt -k 2 -n 3 --out p.txt` | exit 8, "already exists" text | exit 8, `error: ` + `<D>`, p.txt kept |
| R13b | `ms split --in p.txt -k 1 -n 3 --out p.txt` | exit 8, "already exists" text, p.txt kept | exit 8, `error: ` + `<D>`, p.txt kept |
| R14 | `ms repair --in m.txt --out m.txt` | exit 0, report on stdout, m.txt rewritten | exit 8, `error: ` + `<D>`, stdout only `m.txt: <ms1>` |
| R15 | `ms hashlock --in h.txt --out h.txt >/dev/null` | exit 0, card | exit 8, stderr `error: ` + `<D>`, h.txt kept |
| R16 | `ms encode --in - --out p.txt < p.txt` | exit 0, p.txt replaced | exit 8, standard input refusal, p.txt unchanged |
| R17 | `printf old > r.txt; ms encode --phrase - --out r.txt < p.txt 2>&1 >/dev/null \| grep -c '^ms: replaced r.txt$'` (J8 test) | `0` | `1` |
| R18 | the same without the grep | exit 0, 3 stderr lines | exit 0, stderr `ms: replaced r.txt` then the same 3 lines |
| R19 | `--out new.txt` (absent) `\| grep -c replaced` (pin) | `0` | `0` |
| R20 | `--out 'a b.txt'` (exists) `2>&1 >/dev/null \| head -n 1` | `word count: 12` | `ms: replaced 'a b.txt'` |
| R21 | `--out=-r.txt` (exists) `… \| head -n 1` | `word count: 12` | `ms: replaced ./-r.txt` |
| R22 | `--out "$(printf 'r\tx.txt')"` (exists) `… \| head -n 1` | `word count: 12` | `ms: replaced the --out file` |
| R23 | `ln -s t.txt l.txt; --out l.txt … \| head -n 1` | `word count: 12` | `ms: replaced l.txt` |
| R24 | `printf old > o.txt; <ms1> \| ms repair --ms1 - --out o.txt` | exit 0, stdout ms1, stderr the warning | the same, stderr `ms: replaced o.txt` first |
| R25 | `printf old > o.txt; … \| ms hashlock --hex - --out o.txt 2>&1 >/dev/null \| head -n 2` | `THE PREIMAGE …`, `digest: …` | `ms: replaced o.txt`, `THE PREIMAGE -- the secret -- is in o.txt, not on this card. stdout carries only the public digest.` |
| R26 | `printf x > ex.txt; ms hashlock --kind sha256 --random --out ex.txt` (J8 test, pin) | exit 8, ex.txt `x` | unchanged |
| R27 | `printf old > o.txt; ms encode --phrase - --out o.txt < p.txt` (Daybreak, BRIAN-1) | exit 0, o.txt replaced | exit 8, stderr `error: the --out file already exists; ms encode will not overwrite it (choose another file, or add --replace to overwrite it)`, o.txt `old` |

Daybreak 2026-12-13 (MS-01, BRIAN-1 and DP3): R16-R18 and R20-R25 run with `--replace` (their expected output is unchanged,
except R16 and R24). R24 becomes `printf old > o.txt; <ms1> | ms repair --ms1 - --replace --out o.txt`: exit 0, stdout empty,
stderr exactly `ms: replaced o.txt` then `repair: wrote the private file. Corrected symbols: 0`, o.txt the ms1.
| R30 | BOM + `<ms1>` `\| ms decode` (architect row 19) | exit 2, `string length 53` | = O30 |
| R31 | BOM + phrase in bp.txt; `ms encode --in bp.txt` (row 24) | exit 2, hex note + `unknown BIP-39 word at position 0` | = O31 |
| R32 | BOM + `<ms1>` + CRLF in bm.txt; `ms decode --in bm.txt` | exit 2, `string length 53` | = O32 |
| R33 | BOM + 32 zeros `\| ms encode --hex -` | exit 2, `got 35 chars` | = O33 |
| R34 | BOM + 2 shares `\| ms combine -` | exit 2, `invalid character '﻿'` | = O34 |
| R35 | the same in bs.txt; `ms combine --in bs.txt` | exit 2, same | = O34 (measured: `combine --in` of the two lines equals O34 byte for byte) |
| R36 | two BOMs + `<ms1>` `\| ms decode` (pin) | exit 2, `invalid character '﻿' (not in codex32 alphabet)` | exit 2, `error: string length 53 not in v0.1 set [50, 56, 62, 69, 75]` |
| R37 | BOM + `TREZOR` `\| ms derive --in m.txt --passphrase-stdin --network testnet` (pin; row 25 out of scope) | exit 0, `306a48ec` | unchanged |
| R38 | BOM + phrase `\| ms hashlock --kind sha256 --hashlock-phrase-stdin` (pin) | exit 2, `byte 0xef at position 0` | unchanged |
| R40 | two `<ms1>` lines `\| ms decode 2>&1 >/dev/null \| grep -c 'stdin held 2 lines'` | `0` | `1` |
| R41 | two `<ms1>` lines `\| ms decode` (row 26) | exit 2, `string length 100` | exit 2, stderr `ms: stdin held 2 lines; decode reads one ms1 string (its lines are joined)` then `error: string length 100 not in v0.1 set [50, 56, 62, 69, 75]` |
| R42 | `<ms1>` split over 2 lines `\| ms decode` | exit 0 | exit 0, stdout unchanged, stderr `ms: stdin held 2 lines; decode reads one ms1 string (its lines are joined)` then today's 2 lines |
| R43 | blank, `<ms1>`, blank `\| ms decode … \| grep -c 'stdin held'` (pin) | `0` | `0` |
| R44 | phrase over 2 lines `\| ms encode --phrase -` | exit 0 | exit 0, stdout unchanged, stderr `ms: stdin held 2 lines; encode reads one phrase (its lines are joined)` then today's 4 lines |
| R45 | `ms decode --in two.txt … \| grep -c held` (pin) | `0` | `0` |
| R46 | 2 lines `\| ms decode --in - 2>&1 >/dev/null \| grep held` | nothing, exit 1 | `ms: stdin held 2 lines; decode reads one ms1 string (its lines are joined)`, exit 0 |
| R47 | `printf '%016d\n%016d\n' 0 0 \| ms encode --hex - 2>&1 >/dev/null \| grep held` | nothing, exit 1 | `ms: stdin held 2 lines; encode reads one hex string (its lines are joined)`, exit 0 |
| R48 | 2 shares `\| ms combine - … \| grep -c held` (pin) | `0` | `0` |
| R49 | phrase over 2 lines `\| ms verify --in m.txt --phrase -` | exit 0, `OK: …` | exit 0, same stdout, stderr `ms: stdin held 2 lines; verify reads one phrase (its lines are joined)` |
| R50 | `sleep 4 \| timeout 2 script -qfec 'ms decode' /dev/null \| grep -c 'ms: reading .* from stdin — end with Ctrl-D'` (J3 test) | `0` | `1` |
| R51 | the same, `grep -c -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R52 | `'ms encode --hex -'`, `-F 'ms: reading the hex string from stdin — end with Ctrl-D. (typing is hidden)'` | `0` | `1` |
| R53 | `'ms encode --phrase -'`, `-F 'ms: reading the phrase from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R54 | `'ms verify --in m.txt --phrase -'`, `-F 'ms: reading the phrase from stdin — end with Ctrl-D. (typing is hidden)'` | `0` | `1` |
| R55 | `'ms repair --ms1 -'`, R51's ms1 text | `0` | `1` |
| R56 | `'ms combine -'`, `-F 'ms: reading the shares from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'` | `0` | `1` |
| R57 | `'ms derive --hex - --network testnet'`, R52's text | `0` | `1` |
| R58 | `'ms derive --in m.txt --passphrase-stdin'`, `grep -c 'from stdin — end with Ctrl-D'` (J3 test, pin) | `0` | `0` |
| R59 | `'ms hashlock --kind sha256 --hashlock-phrase-stdin'`, `grep -c -e 'Type the hashlock phrase, then Enter.' -e 'Ctrl-D'` (pin) | `1` | `1` |
| R60 | `ms decode < /dev/null 2>&1 \| grep -c 'from stdin'` (pin) | `0` | `0` |
| R61 | `(sleep 1; printf 'zzsecretzz\n'; sleep 3) \| timeout 3 script -qfec 'ms decode' /dev/null 2>/dev/null \| grep -c zzsecretzz` (J3 test, pin) | `0` | `0` |
| R62 | `'ms hashlock --hex -'`, R52's text | `0` | `1` |
| R70 | `ms decode --in -lead.txt 2>&1 \| grep -c '\./'` (J10 test) | `0` | `1` |
| R71 | `ms decode --in -lead.txt` | exit 64, error, usage, footer | exit 64, stderr `error: unexpected argument at position 3 (not echoed)`, blank, `  tip: a value that begins with '-' is read as a flag; write it as --in=VALUE or ./VALUE`, blank, `Usage: ms decode [OPTIONS] [MS1]`, blank, `For more information, try '--help'.` |
| R72 | `ms decode --in=-lead.txt …; ms decode --in ./-lead.txt …` (the remedies run; pin) | two `entropy:` lines | unchanged |
| R73 | `ms encode --phrase - --out -o.txt < p.txt` | exit 64, position 5, no tip | exit 64, the tip `write it as --out=VALUE or ./VALUE` after the error line |
| R74 | `ms split --in p.txt -k -2 -n 3` | exit 64, position 5, no tip | exit 64, the tip `write it as -k=VALUE` |
| R75 | `ms decode -lead` (pin; positional) | exit 64, no tip | unchanged |
| R76 | `ms decode --in=x.txt -z` (pin) | exit 64, no tip | unchanged |

RED rows run: 74 (R0, 65 R rows, 8 O rows), all as printed, on `ef41480`. Of the 65 R rows, 49 are RED today
and 16 are pins whose GREEN equals RED: R9, R19, R26, R36, R37, R38, R43, R45, R48, R58, R59, R60, R61, R72,
R75, R76.

## 6. Tests

New file `crates/ms-cli/tests/stdio_contract.rs`, one test per R row, named `stdio_r<N>_<what>` exactly:
`stdio_r1_out_dash_is_stdout_encode`, `stdio_r2_out_dash_json_refused`, `stdio_r3_random_out_dash_refused`,
`stdio_r4_out_dash_is_stdout_repair`, `stdio_r5_out_dash_is_stdout_split`, `stdio_r6_out_dash_is_stdout_hashlock`,
`stdio_r7_out_dash_json_refused_hashlock`, `stdio_r8_override_placeholder_never_binds_to_out`,
`stdio_r9_gen_man_out_dash_is_a_directory`, `stdio_r10_same_file_refused_encode`,
`stdio_r11_same_file_refused_symlink`, `stdio_r12_same_file_refused_hard_link`,
`stdio_r13_same_file_refused_split`, `stdio_r13b_same_file_before_k_n`, `stdio_r14_same_file_refused_repair`,
`stdio_r15_same_file_refused_hashlock`, `stdio_r16_stdin_is_never_the_same_file`,
`stdio_r17_replaced_line_spec_row`, `stdio_r18_replaced_line_first`, `stdio_r19_no_replaced_line_for_a_new_file`,
`stdio_r20_replaced_path_single_quoted`, `stdio_r21_replaced_leading_dash_gets_dot_slash`,
`stdio_r22_replaced_unprintable_path_named_by_flag`, `stdio_r23_replaced_symlink_named_as_given`,
`stdio_r24_replaced_line_repair`, `stdio_r25_replaced_line_hashlock`, `stdio_r26_random_never_replaces`,
`stdio_r30_bom_decode_stdin`, `stdio_r31_bom_encode_in_file`, `stdio_r32_bom_crlf_decode_in_file`,
`stdio_r33_bom_encode_hex_stdin`, `stdio_r34_bom_combine_stdin`, `stdio_r35_bom_combine_in_file`,
`stdio_r36_second_bom_kept`, `stdio_r37_passphrase_bom_untouched`, `stdio_r38_hashlock_phrase_bom_untouched`,
`stdio_r40_joined_lines_spec_row`, `stdio_r41_joined_lines_on_failure`, `stdio_r42_joined_lines_on_success`,
`stdio_r43_blank_lines_are_not_counted`, `stdio_r44_joined_lines_phrase`, `stdio_r45_no_joined_line_for_in_file`,
`stdio_r46_joined_lines_in_dash`, `stdio_r47_joined_lines_hex`, `stdio_r48_no_joined_line_for_combine`,
`stdio_r49_joined_lines_verify_phrase`, `stdio_r50_tty_hint_spec_row`, `stdio_r51_tty_hint_decode`,
`stdio_r52_tty_hint_encode_hex`, `stdio_r53_tty_hint_encode_phrase`, `stdio_r54_tty_hint_verify_phrase`,
`stdio_r55_tty_hint_repair`, `stdio_r56_tty_hint_combine`, `stdio_r57_tty_hint_derive_hex`,
`stdio_r58_no_tty_hint_for_passphrase`, `stdio_r59_hashlock_phrase_prompt_unchanged`,
`stdio_r60_no_hint_off_a_terminal`, `stdio_r61_typed_ms1_not_echoed`, `stdio_r62_tty_hint_hashlock_hex`,
`stdio_r70_leading_dash_remedy_spec_row`, `stdio_r71_leading_dash_remedy_text`, `stdio_r72_the_remedies_run`,
`stdio_r73_leading_dash_remedy_out`, `stdio_r74_leading_dash_remedy_short_flag`,
`stdio_r75_no_remedy_for_a_positional`, `stdio_r76_no_remedy_after_an_equals_value`.
Each R test with an O row runs the O form in the same test and asserts equal stdout, stderr and exit. The tty
rows (R50-R59, R61, R62) drive a pty with a copy of `echo_off_at_terminal.rs`'s `on_pty_full` (no `script`
dependency), assert on what the terminal displayed, and are `#[cfg(unix)]`; R60 runs with stdin `/dev/null`.
Unit tests: `out.rs` `shell_word_quotes_per_6h` (`r.txt`, `-r.txt` -> `./-r.txt`, `a b.txt` -> `'a b.txt'`,
`it's` -> `'it'\''s'`, a tab -> placeholder); `argv_guard.rs` `substitute_out_before_allow_flag_takes_no_value`
(`argv(&["encode", "--out", ALLOW_FLAG])` unchanged); `parse.rs` `one_leading_bom_is_removed` and
`joined_lines_count_skips_blank_lines`; `clap_text.rs` `leading_dash_tip_only_after_a_value_option`.

Tests that change (found by grep of `crates/ms-cli/tests` and `src` for the old texts and for `--out` on an
existing file or the `--in` file):
- none pins the old `--random` text (`grep -rn 'is stdout and does not count' crates/ms-cli/tests` is empty);
- none runs split with `--in F --out F` (the two "already exists" pins, `split_out_refuses_existing.rs:17` and
  `bh1119_ms_out_writes.rs:528`, use a different input file and stay);
- the overwrite tests (`out_flag_private_write.rs:69, 217`, `bh1119_ms_out_writes.rs:270`) assert file contents
  and modes, not stderr lines, and stay; `echo_off_at_terminal.rs` asserts `contains`, not equality, and stays,
  but its MUTATION comments that name `parse::read_stdin` are updated if the guard moves (D10 note).
The builder runs the full suite on GREEN and lists in its report any other test whose pinned stderr gains a D7,
D9 or D10 line, with the diff of its expectation; no such test is known.

## 7. Manual lockstep

For a separate mnemonic-toolkit PR, `docs/manual/src/40-cli-reference/43-ms.md` (lines at tk ff9eda0f; each old
matches once):
- line 40, after the echo warning paragraph, a new paragraph: "At a terminal, a read from stdin first prints one
  line on stderr naming what it reads, for example `ms: reading the ms1 string from stdin — end with Ctrl-D. (Or
  give it with --in FILE.) (typing is hidden)`. One leading UTF-8 byte-order mark is ignored in an ms1, phrase,
  hex or share input. When stdin held more than one non-blank line for an input that is one string, ms says so
  on stderr, `ms: stdin held <n> lines; <verb> reads one <thing> (its lines are joined)`, and reads the lines as
  one."
- line 44, old "An existing FILE is overwritten." -> new "An existing FILE is overwritten, and `ms: replaced
  <path>` is printed on stderr. `--out -` writes to stdout, exactly as leaving out `--out` (with `--json` it is
  refused, exit 64; `hashlock --random` refuses it). An `--out` that is the same file as the `--in` file (the same
  path, a symlink or a hard link) is refused before anything is read (exit 8); the same applies when reading stdin (including `--in -`)."
- line 44, old "`ms gen-man --out <DIR>` is unrelated: there it names a directory." -> new "`ms gen-man --out
  <DIR>` is unrelated: there it names a directory, and `-` is a directory named `-`. A file name that begins with
  `-` is given as `--out=-name` or `--out ./-name` (the same for `--in`); otherwise it is read as a flag, and the
  error says so."
- line 424, old "**requires `--out FILE`**, and never overwrites an existing file" -> new "**requires `--out
  FILE`** (`--out -` and `--json` do not count), and never overwrites an existing file"
- line 804, old "or `--out` naming stdout." -> new "`--out` naming stdout, or `--out` naming the `--in` file."

## 8. Records

WORDING_REVIEW (to log, all ms): W1 D2 `error: --out - and --json both write to stdout; give --out FILE, or leave
out --out.` (§6j text, `error: ` for ms's error prefix); W2 D3 widened `--random` text (§6j text); W3 D6
same-file text; W4 D7 `ms: replaced <path>` and its placeholder `ms: replaced the --out file`; W5 D9 things `ms1
string`, `phrase`, `hex string`; W6 D10 whats `the ms1 string`, `the phrase`, `the hex string`, `the shares`;
W7 D11: `or ./VALUE` only for path options, no positional remedy (narrows §6j J10's positional clause, because
ms positionals are material); W8 the §3.2 help sentences; W9 the §7 manual texts.

FOLLOWUPS lines (listed for direct push to ms `design/FOLLOWUPS.md` after merge; none in this PR):
- `- [ms-out-same-file-as-input] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-11-26 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: --in F --out F refused with exit 8 on encode, split, repair, hashlock (§6j J8) (2026-12-09: fixed).`
- `- [ms-bom-refused] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: one leading UTF-8 BOM is removed from ms1, phrase, hex and share inputs (§6j J4) (2026-12-09: fixed).`
- `- [ms-decode-joined-lines-message] status=closed@<GREEN sha> grade=N kind=ux owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: stdin with several lines says they were joined (§6j J4) (2026-12-09: fixed).`
- `- [ms-out-dash-is-file] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mnemonic-secret :: ms --out - is stdout (§6j J6); the constellation item stays open for md, mk, mt, me.`
- `- [ms-out-replace-notice] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mnemonic-secret :: ms prints ms: replaced <path> (§6j J8); the constellation item stays open for the other tools.`
- `- [ms-silent-tty-wait] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mnemonic-secret :: ms stdin reads at a terminal print the §6j J3 hint; the constellation item stays open for mk, md, mt, me.`
- `- [ms-leading-dash-remedy] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=ms-mk-leading-dash-no-remedy repo=mnemonic-secret :: ms clap leading-dash errors carry the §6j J10 remedy; the mk half stays open.`
- `- [ms-split-spec-exit-stale] status=open grade=N kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: design/SPEC_ms_v0_2_kofn.md:85 says an existing split --out is refused with exit 64; the code and SPEC_ms_cli_v0_1 §6 say 8.`

SECRET none. (No path here moves key material: D1 sends to stdout exactly what omitting `--out` sends, with the
existing stdout advisory; D6 refuses before reading; D8 never touches the passphrase or the hashlock phrase,
R37/R38; D9/D10 print counts and fixed words, never input; D11 prints declared flag names only. The passphrase
BOM finding `ms-passphrase-bom-silent` is the passphrase unit's, already filed with its SECRET line.)

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, `cargo nextest run --locked`, the docs and mutation-test
jobs), or a `gate-receipt.sh check` exit 0 on that head; plus the 74 rows re-run on the GREEN binary with
`ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`, each R row matching its GREEN column (an R row with an O row equal to it byte for byte), pins
unchanged.

## Appendix: RED run at ef41480 (verbatim runner output)

### R0
$ command -v ms; ms --version
exit=0
--- stdout
/scratch/cache/fix-stdio-ms-1209/bin-base/ms
ms 0.24.0
--- stderr
### R1
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - --out - < p.txt; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### O1
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - < p.txt; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R2
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - --json --out - < p.txt; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
{"schema_version":"1","ms1":"ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f","language":"english","word_count":12,"entropy_hex":"00000000000000000000000000000000"}
a file ./- exists
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R3
$ ms hashlock --kind sha256 --random --out - >/dev/null; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
THE PREIMAGE -- the secret -- is in -, not on this card. stdout carries only the public digest.
digest:          a7bfde9f7352c59b7fd37f204ac1b7058a528be4cfe6488811b9b3656f050ce8
for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=a7bfde9f7352c59b7fd37f204ac1b7058a528be4cfe6488811b9b3656f050ce8 --experimental --md-only
preimage (ms1):  written to -
preimage (hex):  not printed; `ms decode --in` on that file prints it
method:          preimage supplied
The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before OP_SHA256 (composer spec §8i, F-132).
source:          random (OS CSPRNG)
One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.
No phrase exists, so nothing can be guessed, and nothing can be remembered. The file you just wrote is the only copy until you cut the plate.
### R4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 - --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
a file ./- exists
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### O4
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R5
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out - 2>/dev/null | wc -l; test -e ./- && echo 'a file ./- exists'; exit 0
exit=0
--- stdout
0
a file ./- exists
--- stderr
### R6
$ printf '%064d\n' 0 | ms hashlock --hex - --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
hash:66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
a file ./- exists
--- stderr
THE PREIMAGE -- the secret -- is in -, not on this card. stdout carries only the public digest.
digest:          66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925 --experimental --md-only
preimage (ms1):  written to -
preimage (hex):  not printed; `ms decode --in` on that file prints it
method:          preimage supplied
The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before OP_SHA256 (composer spec §8i, F-132).
source:          preimage supplied (--hex)
One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.
WARNING: the first spend of this hash path publishes these 32 bytes in the clear, forever. If this value is also anything else's secret -- a seed's entropy, a key -- every use of that secret is public with it.
no --kind given; stdout carries the sha256 record. This preimage's digest under each kind:
  sha256     66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
### O6
$ printf '%064d\n' 0 | ms hashlock --hex -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
hash:66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
--- stderr
THIS CARD CARRIES THE PREIMAGE -- the secret. stdout carries only the public digest.
digest:          66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925 --experimental --md-only
preimage (ms1):  ms10h ashsq vqqqq qqqqq qqqqq qqqqq qqqqq qqqqq qqqqq qqqqq qqqqq qqqqq qqhw8 rk80w zr5sk
preimage (hex):  0000000000000000000000000000000000000000000000000000000000000000
method:          preimage supplied
The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before OP_SHA256 (composer spec §8i, F-132).
source:          preimage supplied (--hex)
One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.
WARNING: the first spend of this hash path publishes these 32 bytes in the clear, forever. If this value is also anything else's secret -- a seed's entropy, a key -- every use of that secret is public with it.
no --kind given; stdout carries the sha256 record. This preimage's digest under each kind:
  sha256     66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
### R7
$ printf '%064d\n' 0 | ms hashlock --hex - --json --out - >/dev/null; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
THE PREIMAGE -- the secret -- is in - and in the JSON on stdout, not on this card.
digest:          66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925 --experimental --md-only
preimage (ms1):  written to - and in the JSON (preimage_ms1)
preimage (hex):  in the JSON (preimage_hex)
method:          preimage supplied
The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before OP_SHA256 (composer spec §8i, F-132).
source:          preimage supplied (--hex)
One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.
WARNING: the first spend of this hash path publishes these 32 bytes in the clear, forever. If this value is also anything else's secret -- a seed's entropy, a key -- every use of that secret is public with it.
no --kind given; stdout carries the sha256 record. This preimage's digest under each kind:
  sha256     66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
### R8
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - --out --allow-argv-secret "$PH" < p.txt 2>&1 | grep -e '^error' -e '^word count'; test -e ./- && echo 'a file ./- exists'; exit 0
exit=0
--- stdout
word count: 12
a file ./- exists
--- stderr
### R9
$ ms gen-man --out - >/dev/null 2>&1; rc=$?; test -d ./- && echo 'a directory ./- exists'; exit $rc
exit=0
--- stdout
a directory ./- exists
--- stderr
### R10
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --in p.txt --out p.txt; rc=$?; echo "p.txt: $(cat p.txt)"; exit $rc
exit=0
--- stdout
p.txt: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### R11
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ln -s p.txt q.txt; ms encode --in p.txt --out q.txt; rc=$?; echo "p.txt: $(cat p.txt)"; exit $rc
exit=0
--- stdout
p.txt: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### R12
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ln p.txt h.txt; ms encode --in p.txt --out h.txt; rc=$?; echo "p.txt: $(cat p.txt)"; exit $rc
exit=0
--- stdout
p.txt: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### R13
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out p.txt; rc=$?; echo "p.txt: $(cat p.txt)"; exit $rc
exit=8
--- stdout
p.txt: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
--- stderr
error: the --out file already exists; a new share set will not overwrite it (choose another file, or move the old one first)
### R14
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; ms repair --in m.txt --out m.txt; rc=$?; echo "m.txt: $(cat m.txt)"; exit $rc
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
m.txt: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R15
$ printf '%064d\n' 0 | ms hashlock --hex - --out h.txt >/dev/null 2>&1; ms hashlock --in h.txt --out h.txt >/dev/null; rc=$?; echo "h.txt: $(cat h.txt)"; exit $rc
exit=0
--- stdout
h.txt: ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk
--- stderr
THE PREIMAGE -- the secret -- is in h.txt, not on this card. stdout carries only the public digest.
digest:          66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
for md compose:  --wrapper wsh --path <your other paths> --path keyless,sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925 --experimental --md-only
preimage (ms1):  written to h.txt
preimage (hex):  not printed; `ms decode --in` on that file prints it
method:          preimage supplied
The preimage must be exactly 32 bytes (64 hex characters) for every kind: the script checks OP_SIZE 32 before OP_SHA256 (composer spec §8i, F-132).
source:          preimage supplied (ms1 plate)
One phrase per policy. Spending any path of a wsh wallet publishes this digest. Never use this phrase as a passphrase or a password anywhere else -- a spend publishes the preimage, and anyone can then test guesses at the phrase itself.
no --kind given; stdout carries the sha256 record. This preimage's digest under each kind:
  sha256     66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
  hash256    2b32db6c2c0a6235fb1397e8225ea85e0f0e6e8c7b126d0016ccbde0e667151e
### R16
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --in - --out p.txt < p.txt; rc=$?; echo "p.txt: $(cat p.txt)"; exit $rc
exit=0
--- stdout
p.txt: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### R17
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; printf old > r.txt; ms encode --phrase - --out r.txt < p.txt 2>&1 >/dev/null | grep -c '^ms: replaced r.txt$'
exit=1
--- stdout
0
--- stderr
### R18
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; printf old > r.txt; ms encode --phrase - --out r.txt < p.txt
exit=0
--- stdout
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
### R19
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - --out new.txt < p.txt 2>&1 >/dev/null | grep -c replaced
exit=1
--- stdout
0
--- stderr
### R20
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; printf old > 'a b.txt'; ms encode --phrase - --out 'a b.txt' < p.txt 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
word count: 12
--- stderr
### R21
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; printf old > ./-r.txt; ms encode --phrase - --out=-r.txt < p.txt 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
word count: 12
--- stderr
### R22
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; T="$(printf 'r\tx.txt')"; printf old > "$T"; ms encode --phrase - --out "$T" < p.txt 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
word count: 12
--- stderr
### R23
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; printf old > t.txt; ln -s t.txt l.txt; ms encode --phrase - --out l.txt < p.txt 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
word count: 12
--- stderr
### R24
$ printf old > o.txt; printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 - --out o.txt
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R25
$ printf old > o.txt; printf '%064d\n' 0 | ms hashlock --hex - --out o.txt 2>&1 >/dev/null | head -n 2
exit=0
--- stdout
THE PREIMAGE -- the secret -- is in o.txt, not on this card. stdout carries only the public digest.
digest:          66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
--- stderr
### R26
$ printf x > ex.txt; ms hashlock --kind sha256 --random --out ex.txt; rc=$?; echo "ex.txt: $(cat ex.txt)"; exit $rc
exit=8
--- stdout
ex.txt: x
--- stderr
error: the --out file already exists; a --random preimage will not overwrite it (choose another file, or move the old one first)
### R30
$ printf '\xef\xbb\xbf%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode
exit=2
--- stdout
--- stderr
error: string length 53 not in v0.1 set [50, 56, 62, 69, 75]
### O30
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
--- stderr
note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R31
$ printf '\xef\xbb\xbf%s\n' 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about' > bp.txt; ms encode --in bp.txt
exit=2
--- stdout
--- stderr
note: --in reads a PHRASE and never sniffs the file's contents. If the --in file holds hex entropy, use the hex channel:
          ms encode --hex - < 'bp.txt'
error: unknown BIP-39 word at position 0 (not in selected wordlist; did you pick the right --language?)
### O31
$ printf '%s\n' 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about' > p.txt; ms encode --in p.txt
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R32
$ printf '\xef\xbb\xbf%s\r\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > bm.txt; ms decode --in bm.txt
exit=2
--- stdout
--- stderr
error: string length 53 not in v0.1 set [50, 56, 62, 69, 75]
### O32
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; ms decode --in m.txt
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
--- stderr
note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R33
$ printf '\xef\xbb\xbf%032d\n' 0 | ms encode --hex -
exit=2
--- stdout
--- stderr
error: expected even-length hex (one byte = 2 chars); got 35 chars
### O33
$ printf '%032d\n' 0 | ms encode --hex -
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
passphrase: not stored in ms1 (record separately if used)
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R34
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out s.txt 2>/dev/null; { printf '\xef\xbb\xbf'; head -n 2 s.txt; } | ms combine -
exit=2
--- stdout
--- stderr
note: share 1 of 2 is not an ms1 share string
error: invalid character '﻿' (not in codex32 alphabet)
### O34
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out s.txt 2>/dev/null; head -n 2 s.txt | ms combine -
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
kind: entr
--- stderr
note: these shares carry no wordlist language, so the phrase is shown in the default 'english'; if your wallet was created with a different wordlist, recombine with --to ms1 and decode that card with `ms decode --language <lang>`.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R35
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out s.txt 2>/dev/null; { printf '\xef\xbb\xbf'; head -n 2 s.txt; } > bs.txt; ms combine --in bs.txt
exit=2
--- stdout
--- stderr
note: share 1 of 2 is not an ms1 share string
error: invalid character '﻿' (not in codex32 alphabet)
### R36
$ printf '\xef\xbb\xbf\xef\xbb\xbf%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode
exit=2
--- stdout
--- stderr
error: invalid character '﻿' (not in codex32 alphabet)
### R37
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; printf '\xef\xbb\xbfTREZOR\n' | ms derive --in m.txt --passphrase-stdin --network testnet
exit=0
--- stdout
master_fingerprint:  306a48ec
language:            english (DEFAULT)
--- stderr
note: --language defaulted to english; the master fingerprint and xpub depend on the wordlist language (record it alongside the backup)
note: stdout is watch-only — public keys only, cannot spend
### R38
$ printf '\xef\xbb\xbfcorrect horse battery staple\n' | ms hashlock --kind sha256 --hashlock-phrase-stdin
exit=2
--- stdout
--- stderr
error: the hashlock phrase must be printable ASCII (bytes 0x20..0x7E); byte 0xef at position 0 is not
### R40
$ MS1=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n%s\n' "$MS1" "$MS1" | ms decode 2>&1 >/dev/null | grep -c 'stdin held 2 lines'
exit=1
--- stdout
0
--- stderr
### R41
$ MS1=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n%s\n' "$MS1" "$MS1" | ms decode
exit=2
--- stdout
--- stderr
error: string length 100 not in v0.1 set [50, 56, 62, 69, 75]
### R42
$ MS1=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n%s\n' "${MS1:0:25}" "${MS1:25}" | ms decode
exit=0
--- stdout
entropy: 00000000000000000000000000000000
phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
language: english (12 words, default — verify against your records)
--- stderr
note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R43
$ printf '\n%s\n\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode 2>&1 >/dev/null | grep -c 'stdin held'
exit=1
--- stdout
0
--- stderr
### R44
$ printf 'abandon abandon abandon abandon abandon abandon\nabandon abandon abandon abandon abandon about\n' | ms encode --phrase -
exit=0
--- stdout
ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
--- stderr
word count: 12
language: english (BIP-39 checksum valid)
passphrase: not stored in ms1 (record separately if used)
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
### R45
$ MS1=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n%s\n' "${MS1:0:25}" "${MS1:25}" > two.txt; ms decode --in two.txt 2>&1 >/dev/null | grep -c 'held'
exit=1
--- stdout
0
--- stderr
### R46
$ MS1=ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f; printf '%s\n%s\n' "${MS1:0:25}" "${MS1:25}" | ms decode --in - 2>&1 >/dev/null | grep 'held'
exit=1
--- stdout
--- stderr
### R47
$ printf '%016d\n%016d\n' 0 0 | ms encode --hex - 2>&1 >/dev/null | grep 'held'
exit=1
--- stdout
--- stderr
### R48
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k 2 -n 3 --out s.txt 2>/dev/null; head -n 2 s.txt | ms combine - 2>&1 >/dev/null | grep -c 'held'
exit=1
--- stdout
0
--- stderr
### R49
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; printf 'abandon abandon abandon abandon abandon abandon\nabandon abandon abandon abandon abandon about\n' | ms verify --in m.txt --phrase -
exit=0
--- stdout
OK: round-trip valid (12 words, language=english)
--- stderr
### R50
$ sleep 4 | timeout 2 script -qfec 'ms decode' /dev/null | grep -c 'ms: reading .* from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R51
$ sleep 4 | timeout 2 script -qfec 'ms decode' /dev/null | grep -c -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R52
$ sleep 4 | timeout 2 script -qfec 'ms encode --hex -' /dev/null | grep -c -F 'ms: reading the hex string from stdin — end with Ctrl-D. (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R53
$ sleep 4 | timeout 2 script -qfec 'ms encode --phrase -' /dev/null | grep -c -F 'ms: reading the phrase from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R54
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; sleep 4 | timeout 2 script -qfec 'ms verify --in m.txt --phrase -' /dev/null | grep -c -F 'ms: reading the phrase from stdin — end with Ctrl-D. (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R55
$ sleep 4 | timeout 2 script -qfec 'ms repair --ms1 -' /dev/null | grep -c -F 'ms: reading the ms1 string from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R56
$ sleep 4 | timeout 2 script -qfec 'ms combine -' /dev/null | grep -c -F 'ms: reading the shares from stdin — end with Ctrl-D. (Or give it with --in FILE.) (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R57
$ sleep 4 | timeout 2 script -qfec 'ms derive --hex - --network testnet' /dev/null | grep -c -F 'ms: reading the hex string from stdin — end with Ctrl-D. (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R58
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > m.txt; sleep 4 | timeout 2 script -qfec 'ms derive --in m.txt --passphrase-stdin' /dev/null | grep -c 'from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R59
$ sleep 4 | timeout 2 script -qfec 'ms hashlock --kind sha256 --hashlock-phrase-stdin' /dev/null | grep -c -e 'Type the hashlock phrase, then Enter.' -e 'Ctrl-D'
exit=0
--- stdout
1
--- stderr

Session terminated, killing shell... ...killed.
### R60
$ ms decode < /dev/null 2>&1 | grep -c 'from stdin'
exit=1
--- stdout
0
--- stderr
### R61
$ (sleep 1; printf 'zzsecretzz\n'; sleep 3) | timeout 3 script -qfec 'ms decode' /dev/null 2>/dev/null | grep -c zzsecretzz
exit=1
--- stdout
0
--- stderr
### R62
$ sleep 4 | timeout 2 script -qfec 'ms hashlock --hex -' /dev/null | grep -c -F 'ms: reading the hex string from stdin — end with Ctrl-D. (typing is hidden)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R70
$ ms decode --in -lead.txt 2>&1 | grep -c '\./'
exit=1
--- stdout
0
--- stderr
### R71
$ ms decode --in -lead.txt
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: ms decode [OPTIONS] [MS1]

For more information, try '--help'.
### R72
$ printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f > ./-lead.txt; ms decode --in=-lead.txt 2>/dev/null | head -n 1; ms decode --in ./-lead.txt 2>/dev/null | head -n 1
exit=0
--- stdout
entropy: 00000000000000000000000000000000
entropy: 00000000000000000000000000000000
--- stderr
### R73
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms encode --phrase - --out -o.txt < p.txt
exit=64
--- stdout
--- stderr
error: unexpected argument at position 5 (not echoed)

Usage: ms encode [OPTIONS] <--phrase <PHRASE>|--hex <HEX>|--in <FILE>>

For more information, try '--help'.
### R74
$ PH='abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about'; printf '%s\n' "$PH" > p.txt; ms split --in p.txt -k -2 -n 3
exit=64
--- stdout
--- stderr
error: unexpected argument at position 5 (not echoed)

Usage: ms split [OPTIONS] --threshold <K> --shares <N> <--phrase <PHRASE>|--hex <HEX>|--in <FILE>>

For more information, try '--help'.
### R75
$ ms decode -lead
exit=64
--- stdout
--- stderr
error: unexpected argument at position 2 (not echoed)

Usage: ms decode [OPTIONS] [MS1]

For more information, try '--help'.
### R76
$ ms decode --in=x.txt -z
exit=64
--- stdout
--- stderr
error: unexpected argument at position 3 (not echoed)

Usage: ms decode [OPTIONS] [MS1]

For more information, try '--help'.
