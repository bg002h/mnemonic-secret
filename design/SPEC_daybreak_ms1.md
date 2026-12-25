# SPEC: Daybreak ms-1 (MS-01..MS-18), 2026-12-13

**Status:** draft for review. Author: Claude Opus 5.5 (`claude-opus-5-5`).
**Versions:** ms-codec 0.10.3 -> **0.11.0**, ms-cli 0.24.0 -> **0.25.0** (both tags unused).
**Base:** `origin/master` 976f54b73d96b176d3bb40a17f38129275bb8a43.
**Reference patch (data, not binding):** Astra's `mnemonic-secret.patch` (e93bb82, base 976f54b7,
sha256 `fa9fde018fcbd4ed275597a6edb6577988ad099132a336401d9ef2f412030137`). "The patch" below means
that patch. Where this spec and the patch differ, this spec binds.
**Binding inputs:** the coordinator grade `grade-daybreak-ms-1213` ("Final grades and fix directions"
and the "PR plan" ms-1 block); Brian's rulings BRIAN-1 = (b) and BRIAN-2 = (a), 2026-12-13; Brian's
BRIAN-4, 2026-12-13 ("overwrite must be confirmed with --replace for all constellation"); the
architect ruling `architect-ms46-1201` A2 (decode and combine `--out`, carried in by the grade's DP5), as amended by
`architect-daybreak-ms1-stops-1213` R1-R3 (Q1, Q2, and decode/combine under BRIAN-4).
**Track:** full track (spec -> plan -> build -> whole-diff review). Journey walk: the coordinator's call.

Every in-place spec change carries a line beginning `Daybreak 2026-12-13 (MS-xx)`. The gate
`scripts/spec-gate-daybreak-ms1.sh` checks this document's cites, quoted texts and printed commands
(section 12 says what it does not cover).

Notation. `<C>` is the zero card `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` (BIP-39 entropy of
`abandon` x11 + `about`, signet-only test material). `<PH>` is that phrase. `<JA>` is the Japanese
Mnem card `ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j`. `<PL>` is the hashlock plate of the
all-zero preimage, `ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk`.
`<ADV>` is the advisory line of section 1.1 DP1 that fits the run: `<P>` when stdout is a pipe or a file (every
TRACE row unless it says otherwise), `<P0>` for inspect.

## 0. Open questions (all ruled 2026-12-13; kept for the record)

- **Q1 (ruled 2026-12-13, architect-daybreak-ms1-stops-1213 R1).** `decode`/`combine --out FILE --json` follow DP2:
  the stdout JSON carries only public fields and `<ADV>` does not fire (DP5). A2's "the object prints unchanged" is
  superseded by Brian's print-once ruling, as DP2 supersedes single-print Q1.
- **Q2 (ruled 2026-12-13, architect-daybreak-ms1-stops-1213 R2): option (a).** Under `--out FILE --json`,
  `phrase_record` is omitted from the stdout JSON and the record prints on the card as in text mode with
  `--out FILE`. `--emit-record --no-engraving-card` with `--out FILE` is refused (exit 64, text in §1.1 DP2).

## 1. Decisions, per MS-id

### 1.1 MS-01 (I, SECRET): private material on stdout and in files

**DP1, advisory text.** Daybreak 2026-12-14 (MS1-W3, walk ruling "Screen-aware"): the `PrivateKeyMaterial`
advisory line (ms-cli `src/advisory.rs`) is one of four, byte for byte, picked by where fd 1 goes and by
whether the verb takes `--out FILE`:

| fd 1 | encode, decode, repair, split, combine, hashlock (take `--out FILE`) | inspect (no `--out`) |
|---|---|---|
| a terminal | `<T>` | `<T0>` |
| anything else (a pipe, a file, `/dev/null`) | `<P>` | `<P0>` |

- `<T>` `warning: stdout carries private key material (can spend) — it is on this screen and in the terminal's scrollback: clear both when done (to save it instead, use --out with a new file name)`
- `<T0>` `warning: stdout carries private key material (can spend) — it is on this screen and in the terminal's scrollback: clear both when done`
- `<P>` `warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only`
- `<P0>` `warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...')`

"A terminal" is `std::io::IsTerminal` on fd 1, asked in `src/sink.rs` (new `stdout_is_terminal()`;
`tests/output_errors.rs::only_the_sink_names_stdout` keeps stdout out of every other file).
`emit_output_class_advisory` gains `offers_out_file: bool`: `false` for inspect (and for derive, whose
WatchOnly line is unchanged), `true` for the other six. No environment variable overrides the choice. An
`--out` that names fd 1 as a stream (below) is judged by fd 1 the same way. The four lines replace the base
text `warning: stdout carries private key material (can spend) — redirect or
encrypt (e.g. '> file.txt' or '| age -e ...')` and the tk-1 R1 text (its `set -o noclobber` fails in fish). The
toolkit's `secret_advisory.rs` carries the same four lines (section 9). They are final through WORDING_REVIEW
row W1 (section 11). When it
fires is unchanged, except as DP2 and DP3 change what stdout carries: the advisory fires exactly when
stdout carries a secret. That includes an `--out` that names standard output as a stream: a standard-stream
alias (`/dev/stdout`, `/dev/fd/N`, `/proc/self/fd/N`, or a link to one) of fd 1 or of a dup of it, whatever
fd 1 reaches (a regular file included), or any other name of a FIFO or character device with the device and
inode of fd 1. io-lib `same_file` is not the test. On every verb and mode that writes it (encode, repair,
hashlock, split and combine, text or `--json`; decode), `<ADV>` fires once, after the write (T67; BRIAN-1
*What exists*). With stdout redirected to a regular file, only `encode` and `split` write through the alias;
the other verbs refuse that destination (exit 8). A regular file named by its own path is never such a
stream, and `<ADV>` does not fire for it (T25). Each "`<ADV>` does not fire" in DP2, DP3 and DP5 reads
"unless `--out` is such a stream".

**DP2, `--out FILE` with `--json` on encode, split, repair and hashlock.** No refusal and no
`--also-print-secret` flag (the patch's flag and its exit-8 refusal are not taken). With `--out FILE`
(not `-`) and `--json`, FILE is written exactly as without `--json`, the stdout JSON carries only the
public fields below, exit 0, and `<ADV>` does not fire. Fields keep their base order; an absent
optional field stays absent as at base.

| verb | stdout JSON under `--out FILE --json` | omitted (secret-bearing) |
|---|---|---|
| encode | `schema_version`, `language` (phrase input only, as at base), `word_count` | `ms1`, `entropy_hex` |
| split | `schema_version`, `k`, `n`, `id`, `kind`, `language` (when at base) | `shares` |
| repair | `schema_version`, `kind`, `verdict`, `not_a_card` (exit 22 only), `share` (shares only), `repairs: [{chunk_index, corrected_positions: [{position}]}]` | `corrected_chunks`, each `original_chunk`, `corrected_chunk`, and each position's `was` and `now` |
| hashlock | every base key except the three omitted (`digest`, `digests_by_kind`, `hash_operand`, `hash_record`, `kind`, `kind_specified`, `method`, `phrase_chars`, `source`, as present at base) | `preimage_hex`, `preimage_ms1`, `phrase_record` (under `--emit-record` the record goes on the card, below) |

Examples (exact stdout, one line plus `\n`):
- `ms encode --phrase - --out c.ms1 --json < p.txt` (p.txt holds `<PH>`):
  `{"schema_version":"1","language":"english","word_count":12}`
- `echo ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p | ms repair --ms1 - --out o.ms1 --json`
  (exit 20): `{"schema_version":"1","kind":"ms1","verdict":"candidate","repairs":[{"chunk_index":0,"corrected_positions":[{"position":46}]}]}`
- `printf '%064d\n' 0 | ms hashlock --hex - --kind sha256 --out h.ms1 --json`:
  `{"digest":"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925","hash_operand":"sha256=66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925","hash_record":"hash:66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925","kind":"sha256","source":"preimage supplied (--hex)"}`
- `ms split --in p.txt -k 2 -n 3 --out s.txt --json`: `{"schema_version":"1","k":2,"n":3,"id":"<4 symbols>","kind":"entr"}`

The repair JSON without `--out` keeps byte parity with the toolkit's `RepairJson` (D27). The
toolkit's `mnemonic repair --ms1 --out FILE` (mnemonic 0.111.0 still prints the report and the corrected string on
stdout, as ms 0.24.0 does) takes the same `--out` shapes in tk-R (section 9): DP2 public JSON, DP3 empty text
stdout and the `repair: wrote the private file. Corrected symbols: <n>` line. `--out -` keeps J6 (with `--json`: exit
64, as at base). Under `--json` every refusal is the usual §5.4 envelope on stdout.

**DP2, the hashlock card (stderr) under `--out FILE --json`.** The card's lines become (P = the
`--out` path as `argv_guard::bare_path` prints it today):
- line 1, no `--emit-record`: `THE PREIMAGE -- the secret -- is in P, not on this card. The JSON on stdout carries only public fields.`
- line 1 with `--emit-record`: `THE PREIMAGE -- the secret -- is in P. THIS CARD CARRIES THE PHRASE RECORD -- also secret. The JSON on stdout carries only public fields.`
- `preimage (ms1):  written to P`
- `preimage (hex):  not printed; `ms decode --in` on that file prints it`
- with `--emit-record`: `record (phrase): phrase:<hex>`, the record itself, as text mode with `--out FILE` prints it
  (not `in the JSON (phrase_record)`); the notice `THIS RECORD CARRIES THE PHRASE. …` prints as at base.
- `--emit-record --no-engraving-card` with `--out FILE` (text or `--json`): exit 64, nothing read or written, text
  `error: --emit-record has nowhere to print the `phrase:` record under --no-engraving-card: with --out FILE the record goes on the card, because FILE holds only the preimage and stdout carries only public output. Drop --no-engraving-card to get it on the card.`
  (under `--json`: the Usage envelope on stdout with that message). Without `--out FILE` the base refusal (text mode
  only) and its text are unchanged, and `--json --no-engraving-card` without `--out FILE` keeps `phrase_record` in
  the JSON (base). Checked where the base refusal is: after J6 and the needs-a-phrase gate, before the stdout alias.
- Help texts (clap doc), exactly:
  - hashlock `--json`: `One JSON object on stdout in place of the record line. It carries the secret, except under --out FILE: then only public fields.`
  - hashlock `--emit-record`: `Also print a `phrase:` record for `me sysw pack --pack-preimage`, so a PHRASE-form plate can be cut from this phrase without hand-encoding the hex. Requires a phrase source: `--hex` and `--random` have no phrase to record, and asking for one there is a usage error rather than a silent omission. THE RECORD CARRIES THE PHRASE, so it goes on the card and never in the stdout record. Under --json without --out FILE it is in the object (`phrase_record`) instead of on the card; with --out FILE it stays on the card, because the JSON then carries only public fields. Without the card it has nowhere else to go, so --emit-record --no-engraving-card is refused (exit 64) unless --json is given without --out FILE.`
The `--random` notice `No phrase exists, so nothing can be guessed, and nothing can be remembered.
The file you just wrote is the only copy until you cut the plate.` is unchanged; it is now true under
`--json` too (closes `ms-hashlock-random-json-only-copy`).

**DP3, repair `--out FILE` in text mode.** stdout carries nothing (no report, no corrected string) and
`<ADV>` does not fire. After a successful write stderr carries
`repair: wrote the private file. Corrected symbols: <n>` (n = the count of corrected positions, 0 for a
clean string), in text and JSON mode alike. Exit 22 (not a card) with `--out`: nothing is written,
stdout carries nothing in text mode, and the UNVERIFIED line of section 1.9 prints; the base line
`repair: <path> was not written: the corrected string is not a card` stays.

**DP4, ms-cli README.** Take the patch's README hunks with these changes: delete the sentence "The
tagged release above predates these safety defaults. Check the installed command’s help."; the
"Output rules" bullets read exactly:

- `encode`, `repair`, `decode`, `combine` and `hashlock` (non-random) write `--out FILE` owner-only (0600) and refuse an existing FILE (exit 8); `--replace` permits replacing it, including the target of a symlink, and prints `ms: replaced <path>` on stderr. `split` and `hashlock --random` always refuse an existing FILE: their output cannot be re-made.
- With `--out FILE` the secret goes to FILE only (`hashlock --emit-record` also prints the `phrase:` record, a secret, on the stderr card). Stdout keeps only public output: `--json` prints only public fields (every verb with `--out`), `repair` prints no report, and `decode` and `combine` print no secret line. A hashlock's public digest still goes to stdout.
- Shell redirection can create a file that other accounts can read. Use `--out FILE`, or encrypt the output directly. Keep temporary plaintext off persistent media where possible.
- Memory locking is best effort. The CLI attempts to lock completed input buffers through use, including normalized phrases, passphrases and share strings. It wipes these buffers before releasing their page locks. The initial read, earlier allocations, terminal history and copies made by other software are outside this guarantee.

The stdin quickstart is taken as in the patch, under the heading `## Quickstart` (the patch's `## Quickstart for
the development build`). In the repair example, the stderr advisory line reads `#   ` followed by `<P>` (1.1 DP1)
(the patch shows its own advisory there).

**DP5, `decode --out FILE` and `combine --out FILE`** (A2, as amended by BRIAN-4 and by
architect-daybreak-ms1-stops-1213 R1 and R3).
- FILE holds the one secret line plus `\n`: decode the phrase (a preimage card: its 64 hex); combine the
  `--to` form (phrase, entropy hex or the one ms1; a preimage under `--to phrase`: its 64 hex).
- An existing FILE follows BRIAN-1 below (BRIAN-4, 2026-12-13: "overwrite must be confirmed with --replace for all
  constellation"; it replaces A2's R3a overwrite). Without `--replace` it is refused before anything is read, exit 8,
  `error: the --out file already exists; ms decode will not overwrite it (choose another file, or add --replace to overwrite it)`
  (`ms combine` on combine), and the write is exclusive (`create_new`, 0600). With `--replace` the write goes through
  `write_artifact` (0600, temp + rename, a symlink's target replaced) and prints `ms: replaced <path>` (J8 D7).
- Text stdout drops only the secret lines: decode keeps the language line (a preimage keeps every base stdout line
  except `preimage:`: `kind:`, `digests:`, its four digest rows and the `(a preimage carries no hash kind; match the
  one your wallet uses)` line); combine phrase keeps the language and kind lines; combine `--to entropy` and
  `--to ms1` print nothing. `<ADV>` does not fire in text mode.
- `--json` (Q1, ruled: DP2 applies): stdout carries one object with only the public fields below, exit as without
  `--json`, and `<ADV>` does not fire. Fields keep their base order; an absent optional field stays absent.

  | verb, payload | stdout JSON under `--out FILE --json` | omitted (secret-bearing) |
  |---|---|---|
  | decode, Entr or Mnem card | `schema_version`, `language`, `word_count`, `language_defaulted` | `entropy_hex`, `phrase` |
  | decode, preimage card; combine, preimage set under `--to phrase` | `digest`, `digest_kind`, `digests_by_kind`, `kind` | `preimage_hex` |
  | combine `--to phrase`, Entr or Mnem set | `schema_version`, `kind`, `language`, `language_defaulted`, `word_count` | `entropy_hex`, `phrase` |
  | combine `--to entropy` or `--to ms1`, any kind | `schema_version`, `kind` | `entropy_hex`, `ms1` |

  Examples (exact stdout, one line plus `\n`):
  - `ms decode --out f --json < c.ms1` (c.ms1 holds `<C>`): `{"schema_version":"1","language":"english","word_count":12,"language_defaulted":true}`
  - `ms decode --out f --json` with `<PL>` on stdin: `{"digest":"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925","digest_kind":"sha256","digests_by_kind":{"hash160":"b8bcb07f6344b42ab04250c86a6e8b75d3fdbbc6","hash256":"2b32db6c2c0a6235fb1397e8225ea85e0f0e6e8c7b126d0016ccbde0e667151e","ripemd160":"d1a70126ff7a149ca6f9b638db084480440ff842","sha256":"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925"},"kind":"preimage"}`
  - `ms combine --in s.txt --out f --json` (s.txt: 2 shares of a 2-of-3 Entr split of `<PH>`): `{"schema_version":"1","kind":"entr","language":"english","language_defaulted":true,"word_count":12}`
  - the same with `--to entropy` or `--to ms1`: `{"schema_version":"1","kind":"entr"}`
- Same-file refusals, exit 8, checked before anything is read. With `--in FILE`, the J8 D6 text
  unchanged: `error: the --out file and the --in file are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.`
  On encode, split, repair, hashlock, decode and combine, when ms reads stdin and stdin is the same file as `--out`:
  `error: the --out file and standard input are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.`
  (each side named by `argv_guard::flag_path`, as D6).
- Stdout alias (`refuse_stdout_alias`, its base text): always for decode (a regular file that stdout is on); for combine only under
  `--json` or `--to phrase`.
- `--replace` lifts only the existing-FILE refusal. The two same-file refusals and the stdout-alias refusal stand
  with it (exit 8, their texts): `ms decode --replace --out c.ms1 < c.ms1` prints the stdin same-file text.
- A failed write: the base R5 text, exit 32, stdout empty.
- `--out -` means no `--out` (J6); with `--json` exit 64 as on the other verbs. `--replace` without `--out FILE`
  (absent, or `-`): exit 64, `error: --replace requires --out FILE`, checked right after J6.
- Help texts (clap doc), exactly:
  - decode `--out`: `Write the recovered phrase (a preimage card: its 64 hex) to a new owner-only file (0600). An existing FILE or symlink is refused (exit 8) unless --replace is given. Stdout then carries no secret: text mode keeps only the public lines and --json prints only public fields. FILE may not be the input or a file that stdout is redirected to (refused, exit 8, even with --replace). `-` means stdout and cannot be used with --json.`
  - combine `--out`: `Write the recovered secret in the --to form (a preimage under --to phrase: its 64 hex) to a new owner-only file (0600). An existing FILE or symlink is refused (exit 8) unless --replace is given. Stdout then carries no secret: text mode keeps only the public lines and --json prints only public fields. FILE may not be an input or, when ms prints on stdout, a file that stdout is redirected to (refused, exit 8, even with --replace). `-` means stdout and cannot be used with --json.`
  - decode and combine `--replace`: the BRIAN-1 `--replace` help text below, byte for byte.

**BRIAN-1 = (b), extended to decode and combine by BRIAN-4: an existing `--out FILE` on encode, repair, non-random hashlock, decode and combine.**
- Without `--replace`: refused before any input is read, exit 8 (after D1-D4, the stdout-alias
  refusal and D6, in that order; D6 wins over this refusal, as R10 shows). Text:
  `error: the --out file already exists; ms <verb> will not overwrite it (choose another file, or add --replace to overwrite it)`
  with `<verb>` = `encode`, `repair`, `hashlock`, `decode` or `combine`; "the --out file" is `flag_path` (a warned name
  replaces it).
- *What exists* (constellation J8, quoted as it reads after the J8 fix of
  architect-ms77-r1-1213; ms applies it now): "io-lib `existing` decides, the same in every tool. A stream
  never exists: `--out -` (J6), a standard-stream alias (`/dev/stdout`,
  `/dev/stderr`, `/dev/fd/N`, `/proc/self/fd/N`), a FIFO, or a character
  device such as `/dev/null`, named directly or through symbolic links. It is
  written into, with no `--replace` and no `replaced` line; a verb that
  refuses a stream name keeps that refusal. `-` given to `--json-out`,
  `--manifest` or `--heir-file` is the file `./-`, as today, and follows the
  FILE rules. A directory, a socket or a symbolic-link loop at a FILE
  name is a write failure, exit 32. Anything else at the name exists: a
  regular file, a hard link, a block device, a symbolic link to one of them,
  and a dangling symbolic link."
  In ms 0.25.0 `out.rs` decides it, until constellation U5 moves ms to io-lib `existing`: the name is a
  stream when it, or a link on its symbolic-link chain, is a standard-stream alias above, or when it resolves
  (`metadata`) to a FIFO or a character device; it is a write failure when it resolves to a directory or a
  socket, or its chain loops (ELOOP); it is absent when `symlink_metadata` finds nothing; anything else
  exists, a dangling symlink included. A stream and a write failure skip this refusal and `create_new`: they
  go to `write_artifact` exactly as at base, with or without `--replace`, and print no `ms: replaced` line. A
  stream is written into. With io-lib 0.1.7, writing to `/dev/null` succeeds (exit 0).
  A write failure exits 32 with the base R5 text, e.g.
  `ms: cannot write the output: the --out file: Is a directory (os error 21)`, and never names `--replace`.
  `split` and `hashlock --random` keep their base check: any entry at the name is refused (J8 *Never
  replaced*). The one exception is `split` with a standard-stream alias of stdout, which is a stream even
  when stdout is a regular file.
- With `--replace`: the write proceeds through `write_artifact` (temp + rename, a symlink's target is
  replaced) and prints `ms: replaced <path>` (J8 D7, unchanged).
- Without `--replace` the write is exclusive (`create_new`, 0600, the `write_artifact_create_new` path split uses):
  a FILE that appears between the early check and the write is refused with the same text and exit 8, nothing is
  written, and stdout carries nothing (under `--json`: only the Refused envelope). The early check alone would let `write_artifact` rename over it.
- The `--replace` gates run right after J6, in this order: (1) `hashlock --random` with `--replace`, with or
  without `--out`: the `--random --replace` text below; (2) `--replace` without `--out FILE`, or with `--out -`:
  exit 64, `error: --replace requires --out FILE`.
- `hashlock --random --replace`: exit 64,
  `error: --random never permits --replace: a random preimage cannot be re-made, so ms never overwrites a file with it. Give --out a new name.`
- `--replace` help text: `Permit replacing an existing --out FILE, including the target of a symlink. Check what FILE holds first: the old contents are gone.`
- encode and repair `--out` help text: `Write a new owner-only file (0600). An existing FILE or symlink is refused (exit 8) unless --replace is given. `-` means stdout and cannot be used with --json.`
- hashlock `--out` help text: `Write the preimage ms1 string to a new owner-only file (0600). An existing FILE or symlink is refused (exit 8) unless --replace is given. With --random an existing FILE is always refused, and --replace is a usage error (exit 64). The public digest stays on stdout, so a file that stdout is redirected to may not be FILE; nor may the --in file (refused, exit 8, even with --replace). `-` means no file: the preimage goes on the card (refused with --json or --random, exit 64).`
- split and `hashlock --random` texts and behaviour are unchanged (`already exists; a new share set /
  a --random preimage will not overwrite it (choose another file, or move the old one first)`).
- The gui obligation G-1 (section 10): Replace? passes `--replace`.

### 1.2 MS-02 (M, SECRET): derive `--phrase-stdin` hint
Take the patch's derive.rs hunk. `ms derive --phrase-stdin` exits 64 with, exactly:
```
error: there is no --phrase-stdin. For mnemonic words on stdin use
      ms derive --phrase - --origin-path <NAME>
      DO NOT reach for --passphrase-stdin. That is the separate BIP-39 passphrase. Using the words there derives a different wallet.
```

### 1.3 MS-03 (M, SECRET): argv docs (BRIAN-2 = (a); docs only)
Behaviour is unchanged: a recognised literal ms1 card or share on argv is accepted with the existing
warning. Take the patch's README text and argv_guard.rs comment. The encode help paragraph reads:
`Keep secrets off the command line. Phrases and hex are refused unless --allow-argv-secret is given (argv is visible to `ps` and lands in shell history). Use --in FILE, or `-` for stdin.`
The encode `--out` example line reads `  ms encode --in phrase.txt --out new-card.ms1  # the ms1 to a new owner-only file`.
G-8: the toolkit manual's `--allow-argv-secret` rows for decode, inspect, combine, repair and hashlock
read `admit a phrase or hex on argv (a literal ms1 card or share is accepted with a warning without it)`
(tk-R).

### 1.4 MS-04 (M, SECRET): redacted Debug
Take: `Payload` Debug prints `Payload { kind: <Entr|Mnem|Preimage>, bytes: "[REDACTED]" }`; codex32
`Parts` Debug prints its threshold and `data: "[REDACTED]"`. No secret byte reaches a `{:?}`.

### 1.5 MS-05 (M, SECRET): owned payload wiping (G-4)
`Payload` derives `zeroize::ZeroizeOnDrop` at enum level (patch). The owner-transfer API is:
- `Payload::into_entropy(self) -> Option<(Zeroizing<Vec<u8>>, Option<u8>)>`: `Some((bytes, None))` for
  Entr, `Some((bytes, Some(language_byte)))` for Mnem, `None` for Preimage. (The patch returned the
  bytes only; G-4 adds the language so a caller cannot drop it by accident.)
- `Payload::into_preimage(self) -> Option<Zeroizing<[u8; 32]>>`: `Some` for Preimage only.
Callers migrate in two steps. ms-cli in this PR: `cmd/decode.rs`, `cmd/hashlock.rs` and `cmd/payload_lang.rs`
move to `into_entropy`/`into_preimage` (as the patch). Every other ms-codec consumer migrates before its repin, in
its own caller PR: mnemonic-toolkit (tk-1, CHANGELOG "Seed buffers (Daybreak MS-05)"), mnemonic-engrave (me-1,
mnemonic-engrave#106) and mnemonic-refugium (mr-1, mnemonic-refugium#316). Each rewrites its by-value `Payload`
matches as `match &mut payload` with `std::mem::take` into `Zeroizing`, which compiles on ms-codec 0.10.3 and
0.11.0 (tk-1 FIX §6.1: 25 E0509 against the patched codec, rc 0 with the hunks), and changes no pin. The repins
(tk-R, me-R, mr-R) need no MS-05 source change; a repin whose caller PR has not landed fails with E0509. Until a
consumer repins, the `Payload` values it holds are not wiped on drop (0.10.3); only the bytes it takes into
`Zeroizing` are.

### 1.6 MS-06 (M, SECRET): input buffers pinned until scrubbed
Take `LockedInput` (parse.rs). Drop order: scrub, then munlock (the `pins` field), then free. The
parse.rs read-scope comment ("SPEC §2 row 5") is rewritten to this lifetime;
SPEC_wave2_secret_hygiene_ms records it. `read_stdin` strips one trailing newline (patch).

### 1.7 MS-07 (M, NON-SECRET funds): `language_defaulted` in combine phrase JSON
`CombineJson` gains `language_defaulted` between `language` and `word_count`, present only in phrase
mode: `true` for an Entr set, `false` for a Mnem set; absent under `--to entropy` / `--to ms1` and for
a preimage. The combine help example line reads
`  ms combine --in shares.txt --json | jq -er 'select(.language_defaulted == false) | .phrase'`.
Run on an Entr set it prints nothing and jq exits 4; on a Mnem set it prints the phrase and exits 0.

### 1.8 MS-08 (M): verify labels
`ms verify` of a valid Mnem card prints `OK: valid mnem (<language>) (<N> words, <M> chars)`; an Entr
card keeps `OK: valid v0.1 entr (<N> words, <M> chars)`. JSON `message` carries the same text without
`OK: `. Example: `<JA>` -> `OK: valid mnem (japanese) (12 words, 51 chars)`.

### 1.9 MS-09 (M): repair advice per kind
Corrected-result UNVERIFIED lines on stderr, exactly:
- seed card: `repair: correction UNVERIFIED — a corrected seed card cannot be self-verified; confirm the derived address/xpub against a known-good copy before use; BIP-93 recommends confirming a corrected codex32 string`
- hashlock plate: ``repair: correction UNVERIFIED — use `ms hashlock --kind <TYPE> --in FILE --no-engraving-card` with the hash type from your trusted wallet policy. Confirm the digest matches before use``
- not a card (22): `repair: correction UNVERIFIED — do not use or engrave this result`
- share: `repair: correction UNVERIFIED — a corrected K-of-N share cannot be self-verified; recombine it with the other shares (ms combine) and confirm the recovered seed's address/xpub or the preimage's ms hashlock digest against a trusted policy before use; BIP-93 recommends confirming a corrected codex32 string`

### 1.10 MS-10 (M, funds): passphrase note
`ms split` (after the share labels) and `ms combine` (first, for any kind but preimage, text and JSON; Daybreak 2026-12-14 (MS-10, ms#78 review s1 I1): with `--out FILE` the write comes first, so `ms: replaced <path>` precedes the note as R16 and R24 put it first on encode and repair, and a failed write prints only its R5 text, exit 32, and no note)
print on stderr:
`note: these shares do not contain a BIP-39 passphrase. If you used one, back it up separately and check the recovered wallet.`
The combine Entr language note also prints under `--json` (patch). Toolkit mirror: G-2 (tk-1, split and
combine, last stderr line; tk architect R3/R4).

### 1.11 MS-11 (M): README relabel
Take the patch's root `README.md` and `crates/ms-codec/README.md` hunks (each rewrites the first paragraph and adds
the paragraph beginning `**Label the backup “ms1” and record its kind**`), with these changes in
`crates/ms-codec/README.md`: the heading `## Ownership in the development build` reads `## Ownership and wiping`;
`The development build accepts` reads `ms-codec accepts`; ``Each returns a wiping owner or `None` for the wrong
kind.`` reads ``Each returns a wiping owner, or `None` for the wrong kind; `into_entropy` also returns the Mnem
language byte (`None` for Entr).`` The ms-cli README paragraph beginning `Label the backup **ms1** with its payload
kind.` comes with DP4. No README contains `development build` or `tagged release above predates` (T28). The texts
are final through WORDING_REVIEW row W4 (section 11).

### 1.12 MS-12 (M): combine checks the HRP
`ms combine` of a share set whose HRP is not `ms` exits 2 with `error: wrong HRP: got "<hrp>", expected "ms"`
(codec `WrongHrp`, checked in `combine_shares` before interpolation). The per-share
`note: share <i> of <n> is not an ms1 share string` lines of `note_failing_checksums` print before it, unchanged.

### 1.13 MS-13 (M): no panic on a long HRP with a short data part
Take the codec guard in `Parts` parsing. The base panic (exit 101, on `inspect` and `combine`) becomes a
typed `InvalidLength` error, exit 2; the other verbs keep their base exit-2 texts (decode, verify, derive, hashlock:
`string length 54 not in v0.1 set [50, 56, 62, 69, 75]`; repair: `wrong HRP: got "laaa", expected "ms"`). For the 54-character `laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x`
`ms inspect -` prints `error: string length 13 not a valid codex32 length (need 48-93 short or 125-127 long)`
(13 is the data part's length; see FOLLOWUPS line F2, section 11). The share-index read
(`Fe::from_char`) returns its error instead of unwrapping (patch).

### 1.14 MS-14 (M): mixed case is refused by repair
`ms repair` of a mixed-case string exits 2, nothing on stdout, with
`error: mixed case at character '<c>' (codex32 strings must be all-lower or all-upper)`, `<c>` the
first character whose case differs from the first cased character. BIP-93's optional "case as
erasures" is not implemented.

### 1.15 MS-15 (M): the uncorrectable message
Codec `TooManyErrors` Display, and so the CLI line, exactly:
`error: uncorrectable: repair fixes up to 4 changed characters, or up to 8 characters marked '?' at known positions, not both`
The JSON envelope keeps `details: {"bound": 8}`. Final through WORDING_REVIEW row W2.

Deep read 2026-12-25. When the string's `?` are one unbroken run of 9 to 13 and the codec returns
`TooManyErrors`, `ms repair` (the CLI only; the codec's Display is unchanged) prints instead, exit 2, stdout empty:
`error: <n> unreadable characters in a row: this version of ms does not do this repair (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 codex32 can correct up to 13 unreadable characters in a row: keep it.`
`<n>` is the run's length. BIP-93 ("up to 13 consecutive erasures") gives the bound for the short code, which every
ms1 card length uses. The JSON kind stays `TooManyErrors` and `details` stay `{"bound": 8}`. No repair is added.

Daybreak 2026-12-14 (MS1-W4, walk ruling "Name the length"). When repair cannot correct a string (the case
above, or `?` it cannot fill) and the string's length is no card length for its kind, repair prints instead,
exit 2, stdout empty:
`error: <n> characters is not a length this card can have (<list>): a character is extra or missing (look for a correction mark)`
`<n>` is the length as typed. `<list>` is the card lengths for the kind read from the string as typed (codec
`card_lengths`): `0hash` after `ms1`: `75`; `0entr` with first payload byte 0x00 (the 10th and 11th
characters): `50, 56, 62, 69 or 75`; 0x02: `51, 58, 64, 70 or 77`; anything else (a share, a prefix that does
not read): `50, 51, 56, 58, 62, 64, 69, 70, 75 or 77`; joined with `, ` and a last ` or `. The length is asked
only after correction fails, so a prefix substitution that makes a right length look wrong still repairs
(T72). Codec: `correct_checksum` (and so `decode_with_correction`) returns the new `Error::NoCardLength { got:
usize, allowed: &'static [usize] }` where it returned `TooManyErrors`; its Display is the text after `error: `.
JSON: kind `NoCardLength`, `details: {"card_lengths": [...], "length": <n>}`, exit 2. Only repair (and the
toolkit's `mnemonic repair --ms1`, section 9) prints it; decode, verify, inspect and combine keep their texts (a
strict verb's checksum error points to repair, 1.19). A string whose length is in the list its kind reads keeps the 1.15 uncorrectable text: a share (its list is the
ten lengths, so a 50-character share with one extra character is 51 and keeps it) and a single whose extra or
missing character is the 10th or 11th (its kind then reads wrongly) when their length is in the list they read
(FOLLOWUPS F5); a share of any other length gets the text above with the ten lengths. `ms combine`'s per-share
note (`note_failing_checksums`, `src/cmd/combine.rs`) names the length as repair does (deep read 2026-12-25): a
share for which repair gives `NoCardLength` prints `note: share <i> of <n>: ` followed by the text above; one for
which it gives `TooManyErrors` prints `note: share <i> of <n> does not pass its checksum, with more errors than
`ms repair` can correct`. Neither prints `is not an ms1 share string` (T74). A share with a sound checksum and a
length no card has gets no note, as before. Final through WORDING_REVIEW row W5. After these notes, when the
shares that got none combine on their own, one line more says `note: the other shares are enough without share
<i>: leave share <i> out and run `ms combine` again` (for several: `shares <i> and <j>`, `shares <i>, <j> and
<k>`). `ms` drops no share itself. Exactly K shares of two sets with one id can combine, to a secret of neither set:
when the shares without a note are exactly K, the line is printed only if a noted share agrees, in all but a third of
its characters, with the share that they make at an index none of them has. More than K have checked each other.

### 1.16 MS-16 (feature): `?` erasures in `ms repair`
- `ms repair` accepts `?` in place of a symbol after `ms1`, at the string's original length, in a
  lowercase or uppercase string (`?` has no case). Up to 8 `?`: the codec solves for them
  (`fill_erasures`: unique solution, then a full checksum recheck). Erasures and substitutions are not
  combined: a string with `?` and any other error is uncorrectable (section 1.15, exit 2). A `?` in `ms1` itself
  (the HRP or the separator) is not an erasure: exit 2 with the codec's wrong-HRP text, e.g.
  `error: wrong HRP: got "m?", expected "ms"`.
- A filled result is never exit 0: exit 20 (or 22), `verdict: candidate`, each filled position
  reported with `was` `?` (text: `'?' -> '<now>'`), and the UNVERIFIED line of 1.9.
- 9 or more `?`, or `?` plus a substitution: exit 2, the 1.15 text, except that one unbroken run of 9 to 13
  `?` (and no other `?`) prints the 1.15 long-gap text (deep read 2026-12-25). A wrong length: exit 2, the 1.15
  wrong-length text (Daybreak 2026-12-14, MS1-W4).
- Every other verb (decode, verify, inspect, combine, derive, hashlock) refuses `?` with exit 2 and
  `error: invalid character '?' (not in codex32 alphabet)`, in either case. (Base and the patch print that
  text for an uppercase string but `mixed case at character '?' (codex32 strings must be all-lower or
  all-upper)` for a lowercase one, which names the wrong fault; changed.)

### 1.17 MS-17 (N): split bounds in help
`ms split --help` says `Bounds: 2 ≤ K ≤ 9 and K ≤ N ≤ 31.`

### 1.18 MS-18 (M): no panic when the OS RNG fails
`encode_shares` maps a getrandom failure to the existing `Error::RandomnessUnavailable` (not new, G-9):
exit 32, `error: the OS random source is unavailable. No result was produced`, nothing written. The text is shared:
`hashlock --random` prints it too (base: `the OS random source is unavailable; no preimage was produced`).

### 1.19 Exit-status help strings (main.rs)
Exactly:
- seed readers (encode, decode, derive): `Exit status: 0 done; 2 invalid input (bad checksum, length, phrase or hex; empty input); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.`
- hashlock: `Exit status: 0 done; 2 invalid input (bad hex, phrase or ms1; empty input); 8 refused (unsafe argument or output, or a digest-shaped phrase); 32 an I/O failure (added to the code); 64 a bad command line (sources, flag gates).`
- inspect: `Exit status: 0 the string would decode (or the share would combine); 2 would not decode, or would not combine (the report is printed); 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.`
- verify: `Exit status: 0 valid (and the phrase matches); 1 the phrase does not match; 2 invalid input; 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.`
- repair: `Exit status: 0 already valid; 20 corrected (16 repaired + 4 verify before use); 22 corrected, but not a card or share (--out not written); 2 uncorrectable, mixed case, or not a card or share; 8 refused (unsafe argument or output); 32 an I/O failure, added to the code, e.g. 52 for a lost corrected report; 64 a bad command line.`
- split: `Exit status: 0 done; 2 invalid input; 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line (K or N out of range).`
- combine: `Exit status: 0 recovered; 2 invalid shares (bad checksum, the secret share, an inconsistent set, too few); 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line.` (combine now has `--out`, so "unsafe ... output", unlike the patch).
- repair `about` doc (first sentence: Daybreak 2026-12-14, MS1-W1): `Type ? for each character after ms1 that you cannot read (up to 8, and then every other character must be right), or let repair fix up to 4 changed characters. Keep the original length and use one case throughout. With --out FILE, stdout carries no corrected string and no report.`
- strict verbs' checksum error (`src/codex32_friendly.rs`, `InvalidChecksum`; decode, verify, inspect, combine,
  derive, hashlock; Daybreak 2026-12-14, MS1-W1): `BCH checksum invalid (short code); engraving error or transcription typo; ms repair --ms1 - may fix it`, and for
  the long code `BCH checksum invalid (long code); engraving error or transcription typo` with no suffix
  (`ms repair` corrects the short code only; T75).
  Tests pin it by `contains("BCH checksum invalid")` only (the `codex32_friendly.rs` unit test,
  `tests/inspect_codex32_parse_failure.rs`), so none changes.

## 2. MS-id -> spec sentence map

| MS-id | spec file : place | sentence (short) |
|---|---|---|
| MS-01 | SPEC_ms_cli_v0_1 §3.1, §5.1, §5.5 (new), §6 row 8; FIX_stdio_contract J8 D7, R16-R25; SPEC_ms_hashlock §4.1, §6 `--out`, `--json`; SPEC_ms_hashlock §6 `--emit-record`; SPEC_ms_v0_2_kofn (combine `--out`) | DP1 text; DP2 public JSON (decode and combine too, Q1 ruled); DP3; DP5; BRIAN-1 and BRIAN-4 (`--replace` on five verbs); Q2 (hashlock record on the card) |
| MS-02 | SPEC_ms_cli_v0_1 §3.4 (new) | derive `--phrase-stdin` refusal text |
| MS-03 | SPEC_ms_cli_v0_1 §3.4 (new) | argv: ms1 accepted with warning; docs |
| MS-04 | SPEC_ms_v0_1 §3.4.1 (new); SPEC_codex32_vendor_fork_cluster (the caller-wrap sentence) | redacted Debug |
| MS-05 | SPEC_ms_v0_1 §3.4.1; SPEC_codex32_vendor_fork_cluster | ZeroizeOnDrop, `into_entropy` with language |
| MS-06 | SPEC_wave2_secret_hygiene_ms (new errata section) | pins held until scrub |
| MS-07 | SPEC_ms_cli_v0_1 §5.6 (new) | `language_defaulted` |
| MS-08 | SPEC_ms_cli_v0_1 §2.4 | verify label |
| MS-09 | SPEC_ms_cli_v0_1 §6.4 (new) | per-kind UNVERIFIED lines |
| MS-10 | SPEC_ms_v0_2_kofn (split/combine) | passphrase note |
| MS-11 | SPEC_ms_cli_v0_1 §3.4 | README relabel |
| MS-12 | SPEC_ms_v0_2_kofn (combine pre-validation) | HRP check, exit 2 |
| MS-13 | SPEC_ms_cli_v0_1 §6.4 | no panic, InvalidLength |
| MS-14 | SPEC_ms_cli_v0_1 §6.4 | repair refuses mixed case |
| MS-15 | SPEC_ms_cli_v0_1 §6.4 | uncorrectable text |
| MS-16 | SPEC_ms_cli_v0_1 §6.4 | `?` erasures |
| MS-17 | SPEC_ms_v0_2_kofn | K ≤ 9 in help |
| MS-18 | SPEC_ms_v0_2_kofn | RNG error exit 32 |

## 3. Breaking changes for callers (triage's 13 rows, as ruled)

| # | change | before (0.24.0 / 0.10.3) | after (0.25.0 / 0.11.0) |
|---|---|---|---|
| 1 | `--out FILE --json` (encode, split, repair, hashlock; decode and combine have no `--out` before) | exit 0, full JSON with the secret | exit 0, public-only JSON (DP2; decode and combine likewise, DP5); no `--also-print-secret` |
| 2 | `repair --out FILE` text | report + corrected string on stdout | stdout empty; stderr `repair: wrote the private file. Corrected symbols: <n>` |
| 3 | existing `--out FILE` | encode, repair, hashlock overwrite | refused, exit 8, unless `--replace` (encode, repair, non-random hashlock; the new decode and combine `--out` likewise, BRIAN-4); split, `--random` unchanged; `hashlock --random --replace` exit 64; a stream, a directory, a socket and a link loop as at base (1.1 *What exists*) |
| 4 | option entries | — | `--replace` on encode, repair, hashlock, decode, combine; `--out` on decode, combine (gui schema total 70 -> 77) |
| 5 | printed texts | — | advisory (DP1), exit-status strings, repair UNVERIFIED lines, passphrase note, derive hint, uncorrectable text, refusal texts |
| 6 | combine phrase JSON | no `language_defaulted` | `language_defaulted` between `language` and `word_count` |
| 7 | verify of a Mnem card | `OK: valid v0.1 entr (...)` | `OK: valid mnem (<lang>) (...)` |
| 8 | repair with `?` | exit 2 (`invalid character '?'` uppercase, `mixed case at character '?'` lowercase) | exit 20 candidate (`was: "?"`) |
| 9 | combine of a non-`ms` HRP set | recovered (exit 0) | exit 2 `wrong HRP` |
| 10 | repair of mixed case | corrected (exit 20) | exit 2 mixed case |
| 11 | panics | inspect long-HRP exit 101; split RNG failure exit 101 | exit 2; exit 32 |
| 12 | Rust API (a by-value `match` on `Payload` becomes E0509; callers per section 1.5) | `Payload` without wiping; Debug prints bytes; `Parts` Debug prints data | `ZeroizeOnDrop`, redacted Debug, `into_entropy` -> `(bytes, Option<lang>)`, `into_preimage`; `RandomnessUnavailable` is not new |
| 13 | versions | ms-codec 0.10.3, ms-cli 0.24.0 | 0.11.0, 0.25.0 |
| 14 | `hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --json --out FILE` | exit 0, `phrase_record` in the stdout JSON | exit 64, the 1.1 DP2 `--out FILE` refusal (Q2) |

## 4. Tests that change (exist at base; the build edits them)

Un-ignored (base `#[ignore]` removed, assertions as section 7):
- `crates/ms-cli/tests/bughunt_t.rs::bughunt_ms_t3_combine_accepts_non_ms_hrp`
- `crates/ms-cli/tests/bughunt.rs::bughunt_ms_08_cli_repair_message_claims_more_than_8`
- `crates/ms-codec/tests/bughunt.rs::bughunt_ms_06_long_hrp_short_data_panics`
- `crates/ms-codec/tests/bughunt.rs::bughunt_ms_08_too_many_errors_bound_is_8`
- `crates/ms-codec/tests/bughunt.rs::bughunt_ms_x1_mixed_case_correction`
- `crates/ms-codec/tests/bughunt_t.rs::bughunt_ms_t1_question_mark_erasure`
- `crates/ms-codec/tests/bughunt_t.rs::bughunt_ms_t1b_eight_erasures_recovered`

Edited (new texts, `--replace` added where the row overwrites, DP2/DP3 shapes):
- `crates/ms-cli/tests/gui_schema_emits_spec_v7_json.rs::the_schema_names_every_flag_p2_added_and_the_total_is_70` -> renamed `..._total_is_77` (asserts `--replace` on encode, repair, hashlock, decode and combine and on no other verb; `--out` on decode and combine; no `--also-print-secret`; the message's arithmetic gains `--out x2` and `--replace x5`)
- `crates/ms-cli/tests/bh1119_ms_out_writes.rs`: `o1_encode_failed_overwrite_keeps_previous_card`, `o2_hashlock_failed_overwrite_keeps_previous_plate`, `o3_repair_failed_overwrite_keeps_previous_card`, `o6_read_only_directory_refuses_and_keeps_file`, `o7_symlink_out_replaces_target_keeps_link`, `o16_text_encode_out_with_stdout_on_it_still_writes`, `o17_stderr_on_the_out_file_keeps_the_card`, `o21_json_out_with_piped_stdout_writes_both`, `o25_json_failed_overwrite_line_on_stderr_no_envelope` (`o8_stdio_alias_onto_a_file_names_no_state` and `o20_fifo_out_written_directly` stay as at base, with no `--replace`: `/dev/stdout` and a FIFO are streams, 1.1 *What exists*)
- `crates/ms-cli/tests/out_flag_private_write.rs`: `an_existing_0644_target_is_tightened_to_0600_and_holds_the_new_artifact`, `out_overwrites_and_leaves_no_stale_tail`, `repair_out_holds_the_corrected_ms1_alone_while_stdout_keeps_the_report` (renamed `repair_out_holds_the_corrected_ms1_alone_and_stdout_is_empty`)
- `crates/ms-cli/tests/single_print.rs`: `hashlock_out_and_json_print_the_preimage_once`, `hashlock_out_and_json_card_carries_no_form_of_the_preimage`
- `crates/ms-cli/tests/hashlock_outputs.rs`: `random_json_with_out_succeeds`, `the_moved_notices_keep_the_machine_output_contract`
- `crates/ms-cli/tests/hashlock_sources.rs::random_out_refuses_to_overwrite_but_other_sources_overwrite`
- `crates/ms-cli/tests/output_errors.rs::full_stdout_after_an_out_file_exits_32_and_keeps_the_file`
- `crates/ms-cli/tests/exit_codes_constellation.rs`: `repair_of_a_corrected_non_card_is_22`, `repair_of_a_share_plate_is_0_or_20`
- `crates/ms-cli/tests/ms_argv_accept_warn.rs::argv_ms1_hashlock_out_value_named_json`
- `crates/ms-cli/tests/argv_remedy_runs.rs::the_phrase_stdin_trap_refuses_and_its_remedy_runs`
- `crates/ms-cli/tests/derive_origin_path_alias.rs::the_phrase_stdin_remedy_prints_origin_path`
- `crates/ms-cli/tests/cli_output_class.rs::byte_parity_advisory_lines`
- Daybreak 2026-12-14 (MS1-W3): every constant that pins the advisory takes `<P>`, the inspect rows `<P0>`:
  `cli_output_class.rs` (`PRIVATE_KEY_LINE`; `byte_parity_advisory_lines` pins all four lines;
  `ms_inspect_no_output_advisory` asserts a whole stderr line == `<P0>`), `ms_argv_accept_warn.rs`
  (`PRIVATE_WARN`; `argv_ms1_inspect_accepted_warned` takes `<P0>`), `bughunt.rs` (`PRIVATE_KEY_ADVISORY`),
  `hashlock_outputs.rs` (`ADVISORY`), `single_print.rs` (`WARNING`), `stdio_contract.rs` (`WARN`), and
  `bh1119_ms_docs.rs` through the README repair example (1.11). MS1-W4:
  `crates/ms-codec/tests/bch_all_lengths.rs::raw_wrong_length_fails_closed_every_length` also accepts
  `NoCardLength`; `src/error.rs` `from_ms_codec_every_variant_has_its_class` gains the `NoCardLength` row (exit 2).
- `crates/ms-cli/tests/f589_stdout_advisory.rs::the_stdout_advisory_fires_only_when_stdout_carries_material`
- `crates/ms-cli/tests/f677_help_matches_behaviour.rs::split_stdout_advisory_fires_only_when_stdout_carries_shares`
- `crates/ms-cli/tests/split_out_refuses_existing.rs::json_mode_refusal_is_the_refused_envelope`
- `crates/ms-cli/tests/bughunt.rs`: `bughunt_ms_04e_combine_to_entropy_entr_has_no_preimage_warning`, `bughunt_ms_07b_repair_names_char_as_typed`
- `crates/ms-cli/tests/stdio_contract.rs` (rows file `design/FIX_stdio_contract.rows.tsv`: R16-R18, R20-R25 gain `--replace`; R24's expected output per section 6)
- `crates/ms-cli/tests/lint_zeroize_discipline.rs` and `crates/ms-codec/tests/lint_zeroize_discipline.rs` (`ZEROIZE_ROWS`: the Payload row's evidence becomes the enum-level `zeroize::ZeroizeOnDrop` derive)
- `crates/ms-cli/tests/hashlock_other_verbs.rs::unreachable_catch_all_count_is_pinned`
- `crates/ms-codec/tests/bip39_integration.rs`: `bip39_12_word_round_trip_english`, `bip39_24_word_round_trip_english`, `bip39_random_entropy_round_trips_at_all_word_counts` (`into_entropy` tuple)
- `crates/ms-codec/tests/bip93_cross_format.rs::bip93_vector_4_payload_round_trips_as_ms_codec_entr`
- `crates/ms-codec/tests/bughunt.rs`: `bughunt_ms_03_non_ascii_read_as_symbol`, `bughunt_ms_07_codec_non_alphabet_is_invalid_char`
- `crates/ms-cli/tests/out_flag_private_write.rs::out_is_on_exactly_the_three_artifact_verbs` (an integration test; A2) becomes `out_is_on_the_artifact_verbs_and_decode_and_combine`: encode, split, repair, decode and combine `--help` document `--out`; decode and combine `--help` also document `--replace`; verify, inspect and derive still exit 64 on `--out`.
- `crates/ms-cli/tests/bh1119_hashlock_emit_record.rs::bh1119_ms_i4_emit_record_no_card_out_refused_before_write` (expects the 1.1 DP2 `--out FILE` refusal text; the other `MSG` tests keep the base text)

## 5. Order of checks (encode, repair, non-random hashlock, decode and combine with `--out FILE`)
Argv guard (8, before clap parses) -> usage checks (64: J6 `--out -` first, then the `--replace` gates in the 1.1
order, then the verb's other gates) ->
stdout alias (8; decode always, combine only under `--json` or `--to phrase`) -> D6 same file (8; the `--in` file,
and on decode and combine also stdin) -> existing FILE without `--replace` (8) -> read input -> work -> write
(`create_new` without `--replace`, `write_artifact` with it) -> `ms: replaced` -> rest. Nothing is read before a
refusal. `--replace` lifts only the existing-FILE refusal. A stream, a directory, a socket or a symbolic-link loop at
FILE is not an existing FILE: it goes to `write_artifact` as at base (1.1 *What exists*).

## 6. FIX_stdio_contract rows (expected, after)

- R16 `ms encode --in - --replace --out p.txt < p.txt`: exit 0, p.txt replaced, stderr `ms: replaced p.txt` then the 3 card lines.
- R17, R18, R20-R23: as at base with `--replace` added to the command.
- R24 `printf old > o.txt; <C> | ms repair --ms1 - --replace --out o.txt`: exit 0, stdout empty, stderr exactly `ms: replaced o.txt` then `repair: wrote the private file. Corrected symbols: 0`, o.txt = `<C>` + `\n`.
- R25 `... | ms hashlock --hex - --replace --out o.txt 2>&1 >/dev/null | head -n 2`: `ms: replaced o.txt`, `THE PREIMAGE -- the secret -- is in o.txt, not on this card. stdout carries only the public digest.`
- New R27 `printf old > o.txt; ... | ms encode --phrase - --out o.txt < p.txt`: exit 8, stderr `error: the --out file already exists; ms encode will not overwrite it (choose another file, or add --replace to overwrite it)`, o.txt `old`.

## 7. TRACE (spec sentence -> test -> expected)

Test files: `crates/ms-cli/tests/daybreak.rs` (D), `crates/ms-cli/tests/decode_combine_out.rs` (O),
`crates/ms-codec/tests/daybreak.rs` (K), or as named.

| row | sentence | test | expected |
|---|---|---|---|
| T01 | 1.1 DP1 | D `advisory_names_encryption_and_owner_only_file` | `ms encode --phrase - < p.txt`: rc 0; stderr's last line == `<P>` |
| T02 | 1.1 DP2 encode | D `encode_out_json_prints_public_fields_only` | rc 0; stdout == `{"schema_version":"1","language":"english","word_count":12}\n`; no `warning:` on stderr; FILE == `<C>\n`, mode 0600 |
| T03 | 1.1 DP2 split | D `split_out_json_prints_no_shares` | rc 0; stdout JSON keys == `schema_version,k,n,id,kind`; no `ms1` substring on stdout; FILE holds 3 shares |
| T04 | 1.1 DP2 repair | D `repair_out_json_prints_positions_only` | rc 20; stdout == the 1.1 repair example; FILE == `<C>\n` |
| T05 | 1.1 DP2 hashlock | D `hashlock_out_json_omits_the_preimage` | rc 0; stdout == the 1.1 hashlock example; stderr has `preimage (ms1):  written to h.ms1` and no 64-zero hex |
| T06 | 1.1 DP3 | D `repair_out_text_prints_no_report` | 1-substitution `<C>`: rc 20; stdout empty; stderr has `repair: wrote the private file. Corrected symbols: 1`; no `warning: stdout` |
| T07 | 1.1 BRIAN-1 | D `existing_out_is_refused_and_names_replace` | for encode, repair, hashlock: rc 8; stderr == `error: the --out file already exists; ms <verb> will not overwrite it (choose another file, or add --replace to overwrite it)\n`; FILE unchanged |
| T08 | 1.1 BRIAN-1 | D `replace_overwrites_with_the_replaced_line` | encode `--replace`: rc 0; stderr first line `ms: replaced o.txt`; FILE == `<C>\n` |
| T09 | 1.1 BRIAN-1 | D `replace_without_out_is_a_usage_error` | `ms repair --ms1 - --replace`: rc 64, stderr `error: --replace requires --out FILE` |
| T10 | 1.1 BRIAN-1 | D `random_preimages_never_offer_replacement_even_with_explicit_opt_in` | `ms hashlock --random --replace` and `ms hashlock --random --replace --out r.ms1`: rc 64 for both; stderr == `error: --random never permits --replace: a random preimage cannot be re-made, so ms never overwrites a file with it. Give --out a new name.\n` for both; r.ms1 absent |
| T11 | 1.1 DP2 | D `also_print_secret_is_not_an_option` | `ms encode --also-print-secret`: rc 64 (clap unknown argument) |
| T12 | 1.1 DP5 | O `do1_text_out_writes_the_phrase_and_keeps_the_language_line` | `ms decode --out f < c.ms1`: rc 0; stdout == `language: english (12 words, default — verify against your records)\n`; f == `<PH>\n`, 0600; no advisory |
| T13 | 1.1 DP5, Q1 | O `do2_json_out_prints_public_fields_only` | `ms decode --out f --json < c.ms1`: rc 0; stdout == `{"schema_version":"1","language":"english","word_count":12,"language_defaulted":true}\n`; no `warning: stdout` on stderr; f == `<PH>\n`, 0600 |
| T14 | 1.1 DP5 | O `do3_out_is_the_in_file` | `ms decode --in c.ms1 --out c.ms1`: rc 8; the D6 text; c.ms1 unchanged |
| T15 | 1.1 DP5 | O `do4_out_is_stdin` | `ms decode --out c.ms1 < c.ms1`: rc 8; stderr == `error: the --out file and standard input are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.\n`; c.ms1 unchanged |
| T16 | 1.1 DP5 | O `do5_out_is_stdout` | `ms decode --out f < c.ms1 > f`: rc 8; the base stdout-alias text |
| T17 | 1.1 DP5, BRIAN-4 | O `do6_existing_out_is_refused_without_replace` | `printf old > f; ms decode --out f < c.ms1`: rc 8; stdout empty; stderr == `error: the --out file already exists; ms decode will not overwrite it (choose another file, or add --replace to overwrite it)\n`; f == `old`; with `--json`: rc 8, stdout is the `Refused` envelope with that message (no `error: `), f == `old` |
| T18 | 1.1 DP5 | O `do7_preimage_card_out_holds_its_hex` | `<PL>` decode `--out f`: f == 64 `0` + `\n`; stdout == the base `ms decode` stdout of `<PL>` without its `preimage:` line (7 lines: `kind:`, `digests:`, four digest rows, the `(a preimage carries no hash kind; match the one your wallet uses)` line); no 64-zero hex |
| T19 | 1.1 DP5 | O `do8_failed_write_is_32_and_writes_nothing` | unwritable dir: rc 32; stdout empty; stderr starts `ms: cannot write the output: ` and ends `Nothing was written.` |
| T20 | 1.1 DP5 | O `co1_phrase_out_keeps_language_and_kind` | combine `--out f`: rc 0; stdout == `language: english (12 words, default — verify against your records)\nkind: entr\n`; f == `<PH>\n` |
| T21 | 1.1 DP5 | O `co2_entropy_out_prints_nothing` | `--to entropy --out f`: stdout empty; f == 32 `0` + `\n` |
| T22 | 1.1 DP5 | O `co3_ms1_out_prints_nothing` | `--to ms1 --out f`: stdout empty; f == `<C>\n` |
| T23 | 1.1 DP5, Q1 | O `co4_json_out_prints_public_fields_only` | Entr set of `<PH>`, `--out f --json`: rc 0; stdout == `{"schema_version":"1","kind":"entr","language":"english","language_defaulted":true,"word_count":12}\n`; `--to entropy` and `--to ms1` (each to a new f): stdout == `{"schema_version":"1","kind":"entr"}\n`; no `warning: stdout` on stderr in any of the three; f holds the `--to` form + `\n` |
| T24 | 1.1 DP5 | O `co5_out_is_an_input` | `--in s.txt --out s.txt`: rc 8, the D6 text |
| T25 | 1.1 DP5 | O `co6_stdout_alias_only_when_stdout_prints` | `--to phrase --replace --out f > f`: rc 8, the base stdout-alias text; `--to ms1 --replace --out f > f`: rc 0, f == `<C>\n`, stderr has `ms: replaced f`; `--to ms1 --out f > f` (the redirect creates f first): rc 8, stderr == the BRIAN-1 text with `ms combine` + `\n`, f empty |
| T26 | 1.1 DP5 | O `co7_out_dash_with_json_is_usage` | `--out - --json`: rc 64 |
| T27 | 1.2 | `argv_remedy_runs.rs::the_phrase_stdin_trap_refuses_and_its_remedy_runs` | rc 64; stderr == the 1.2 block; the printed remedy run on `<PH>` gives rc 0, fingerprint `73c5da0a` |
| T28 | 1.3 | D `private_guidance_avoids_shell_file_examples` | README and `--help` texts: no `< seed.txt`, no "tagged release above predates"; the 1.3 encode paragraph present; no README contains `development build`; the root and ms-codec READMEs contain `**Label the backup “ms1” and record its kind**` |
| T29 | 1.4 | K `private_types_have_structural_debug_only` | `format!("{:?}", payload)` == `Payload { kind: Entr, bytes: "[REDACTED]" }`; Parts Debug has no data symbol |
| T30 | 1.5 | K `transferring_mnemonic_entropy_preserves_the_wiping_allocation` | Mnem payload: `into_entropy()` == `Some((bytes, Some(lang)))`; Entr: `Some((bytes, None))`; Preimage: `None` |
| T31 | 1.6 | parse.rs unit `normalized_buffers_own_their_page_guards_until_scrubbed` | pins released only after the scrub |
| T32 | 1.7 | D `combine_json_language_defaulted_guards_the_phrase` | Entr set: JSON has `"language":"english","language_defaulted":true,"word_count":12`; `<JA>` set: `"language_defaulted":false` |
| T33 | 1.1 BRIAN-1 | O `ms77_out_dangling_symlink_is_refused` | decode, combine, hashlock `--out dl` (a dangling symlink): rc 8; the T07 text; the link stays, no target is made |
| T34 | 1.1 BRIAN-1 | O `ms77_replace_through_a_symlink_writes_the_target` | decode, combine, hashlock `--out l --replace`: rc 0; stderr first line `ms: replaced l`; the link stays; its target holds the new contents |
| T35 | 1.1 BRIAN-1 | O `ms77_late_create_new_refusal_on_decode_and_combine` | FILE made after the pre-input check: rc 8; the T07 text; FILE unchanged |
| T33 | 1.8 | D `verify_labels_a_mnem_card_with_its_language` | `<JA>`: stdout `OK: valid mnem (japanese) (12 words, 51 chars)\n`; `<C>`: `OK: valid v0.1 entr (12 words, 50 chars)\n` |
| T34 | 1.9 | D `erasure_repair_is_unverified_and_advice_matches_kind` | `<PL>` with index 10 changed: rc 20; stderr has the 1.9 hashlock line; `<C>` with one `?`: the seed-card line; the share `ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm` (a split share of `<PH>` with position 12 substituted): rc 20, stderr has the 1.9 share line; `exit_codes_constellation.rs::repair_of_a_corrected_non_card_is_22` asserts the 1.9 not-a-card line byte for byte |
| T35 | 1.10 | D `language_and_separate_passphrase_stay_visible` | split and combine stderr contain the 1.10 note once |
| T36 | 1.12 | `bughunt_t.rs::bughunt_ms_t3_combine_accepts_non_ms_hrp` | the set `xx12vs67qr23cz7seneqty0qstjpc47ywkmmwf4vc2s4z6vcge`, `xx12vs67psmxd8y36p6qvwzq3vkhdgyw4caa4dknw9znum06mk` (a 2-of-3 split of `<PH>` re-checksummed under HRP `xx`) in s.txt, `ms combine --in s.txt`: rc 2; stdout empty; stderr == `note: share 1 of 2 is not an ms1 share string\nnote: share 2 of 2 is not an ms1 share string\nerror: wrong HRP: got "xx", expected "ms"\n` |
| T37 | 1.13 | codec `bughunt.rs::bughunt_ms_06_long_hrp_short_data_panics` | `Err(InvalidLength(13))`, no panic; D `inspect_long_hrp_short_data_is_exit_2`: rc 2, the 1.13 text |
| T38 | 1.14 | codec `bughunt.rs::bughunt_ms_x1_mixed_case_correction` + D `repair_refuses_mixed_case` | `ms10entrSqqq…v7p`: rc 2; stderr == `error: mixed case at character 'S' (codex32 strings must be all-lower or all-upper)\n`; stdout empty |
| T39 | 1.15 | `bughunt.rs::bughunt_ms_08_cli_repair_message_claims_more_than_8` + codec `bughunt_ms_08_too_many_errors_bound_is_8` | 5 substitutions: rc 2, stderr == `error: uncorrectable: repair fixes up to 4 changed characters, or up to 8 characters marked '?' at known positions, not both\n` |
| T40 | 1.16 | codec `bughunt_t.rs::bughunt_ms_t1_question_mark_erasure`, `bughunt_ms_t1b_eight_erasures_recovered` | 1 and 8 `?` recovered |
| T41 | 1.16 | D `missing_share_symbols_produce_an_unverified_candidate_only` | 8 `?` at positions 6-13 of `<C>`: rc 20; JSON 8 `corrected_positions` each `was` `"?"`, `now` `"q"`; never rc 0 |
| T42 | 1.16 | D `eight_erasures_plus_one_substitution_is_never_exit_0` | `ms10entrs????????qqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p` and `ms10entrs????????qqqqpqqqqqqqqqqqqqqqcj9sxraq34v7f`: rc 2 and stderr == the 1.15 text + `\n`, for both strings (measured on the patch: rc 2, both) |
| T43 | 1.16 | D `nine_erasures_or_wrong_length_is_uncorrectable` | 9 `?` in a row: rc 2, stderr == the 1.15 long-gap text for 9 + `\n` (deep read 2026-12-25); `ms10entrsqqqqqqqqqqq?qqqqqqqqqqqqqqqqcj9sxraq34v7` (49, one `?`): rc 2, stderr == the T70 text for 49 |
| T44 | 1.16 | K `erasures_are_explicit_even_when_the_missing_symbol_was_zero` | as the patch |
| T45 | 1.16 | D `strict_verbs_name_question_mark_as_invalid_character` | `ms decode -` with `ms10entrs?qqq…v7f`: rc 2, stderr == `error: invalid character '?' (not in codex32 alphabet)\n`; same for verify, inspect; the uppercase `MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F` on `ms combine -`, `ms derive -` and `ms hashlock --kind sha256 --in -`: rc 2, stderr's last line == `error: invalid character '?' (not in codex32 alphabet)` |
| T46 | 1.17 | D `split_help_states_the_k_bound` | `ms split --help` contains `Bounds: 2 ≤ K ≤ 9 and K ≤ N ≤ 31.` |
| T47 | 1.18 | codec unit `failure_of_identifier_or_any_defining_share_is_an_error` | injected RNG failure -> `Err(RandomnessUnavailable)` |
| T48 | 1.19 | D `exit_status_help_strings` | each verb's `--help` ends with its 1.19 string; `ms repair --help` contains the 1.19 repair `about` text |
| T49 | 1.1 R27 | `stdio_contract.rs` row R27 | section 6 |
| T50 | 1.1 DP5, Q1 | O `do9_preimage_json_out_omits_the_hex` | `<PL>` on stdin, `ms decode --out f --json`: rc 0; stdout == the 1.1 DP5 preimage example + `\n`; no 64-zero run on stdout or stderr; f == 64 `0` + `\n` |
| T51 | 1.1 DP2, Q2 | D `hashlock_emit_record_out_json_keeps_the_record_on_the_card` | `ms hashlock --hashlock-phrase-stdin --emit-record --out h.ms1 --json` (stdin `trail`): rc 0; stdout JSON keys == `digest,digests_by_kind,hash_operand,hash_record,kind,kind_specified,method,phrase_chars,source`; stderr line 1 == the 1.1 DP2 `--emit-record` line 1 with P = `h.ms1`; stderr has `record (phrase): phrase:68617264656e65642c747261696c`; no `warning: stdout` |
| T52 | 1.1 DP2, Q2 | D `hashlock_emit_record_without_card_and_out_file_is_usage` | `--hashlock-phrase-stdin --emit-record --no-engraving-card --out h.ms1`: rc 64, stdout empty, stderr == `error: ` + the 1.1 DP2 `--out FILE` refusal + `\n`; the same plus `--json`: rc 64, stdout is the Usage envelope with that message, stderr empty; h.ms1 absent in both; `--json --no-engraving-card` without `--out`: rc 0, `phrase_record` == `phrase:68617264656e65642c747261696c` (base pin) |
| T53 | 1.1 DP5, BRIAN-4 | O `do10_replace_overwrites_with_the_replaced_line` | `printf old > f; ms decode --replace --out f < c.ms1`: rc 0; stderr first line `ms: replaced f`; f == `<PH>\n`, mode 0600; stdout == the T12 language line |
| T54 | 1.1 DP5, BRIAN-4 | O `co8_existing_out_is_refused_without_replace` | `printf old > f; ms combine --in s.txt --out f`: rc 8; stdout empty; stderr == `error: the --out file already exists; ms combine will not overwrite it (choose another file, or add --replace to overwrite it)\n`; f == `old` |
| T55 | 1.1 DP5, BRIAN-4 | O `co9_replace_overwrites_with_the_replaced_line` | `printf old > f; ms combine --in s.txt --replace --out f`: rc 0; stderr has the line `ms: replaced f` exactly once; f == `<PH>\n`, mode 0600 |
| T56 | 1.1 DP5, BRIAN-4 | O `do11_replace_requires_out_file` | `ms decode --replace < c.ms1`: rc 64, stdout empty, stderr == `error: --replace requires --out FILE\n`; `ms combine --in s.txt --out - --replace`: rc 64, the same stderr |
| T57 | 1.1 DP5, BRIAN-4 | O `do12_replace_never_lifts_a_same_file_refusal` | `ms decode --replace --out c.ms1 < c.ms1`: rc 8, stderr == the T15 text, c.ms1 unchanged; `ms combine --in s.txt --replace --out s.txt`: rc 8, the D6 text, s.txt unchanged; `ms decode --replace --out f < c.ms1 > f`: rc 8, the base stdout-alias text |
| T58 | 1.1 BRIAN-1 | `out.rs` unit `exclusive_write_refuses_a_file_that_appeared_after_the_check` | the non-`--replace` write function on a path that exists (created after any early check): `Err(Refused)` whose message is the BRIAN-1 text for the verb given; the file is byte-identical afterwards |
| T59 | 1.1 *What exists* | D `out_directory_socket_or_link_loop_is_a_write_failure` | `mkdir dd; ms encode --phrase - --out dd < p.txt`: rc 32; stderr contains `ms: cannot write the output: the --out file: Is a directory (os error 21)` and no `--replace`; the same with `--replace`: rc 32, no `ms: replaced`; `ln -s dl dl` then `--out dl`: rc 32, stderr contains `ms: cannot write the output: the --out file: ` and `(os error 40)`, the C library's text between them (glibc `Too many levels of symbolic links`, musl `Symbolic link loop`), no `--replace`; a bound Unix socket `so` as `--out so`: rc 32; `ms decode --out dd < c.ms1`: rc 32 |
| T60a | 1.1 *What exists* | FIFO mode | With io-lib 0.1.7 use an owned FIFO with no group or other access. Opening a named FIFO with mode 0644 and a waiting reader fails with exit 32. This check does not apply to the stdout stream alias. A device belonging to another user is also refused. |
| T60 | 1.1 *What exists* | D `out_fifo_is_a_stream_written_without_replace` | `mkfifo -m 600 ff`, a reader on ff, `ms encode --phrase - --out ff < p.txt`: rc 0; the reader gets `<C>\n`; stderr has no `ms: replaced` and no `already exists`; the same with `--replace`: rc 0, no `ms: replaced` |
| T61 | 1.1 *What exists* | D `out_dev_null_is_not_an_existing_file` | `ms encode --phrase - --out /dev/null < p.txt`: stderr has no `already exists`; rc 0 with io-lib 0.1.7 |
| T62 | 1.8 | D `verify_json_message_names_mnem` | `<JA>` on stdin, `ms verify - --json`: rc 0; stdout == `{"schema_version":"1","status":"valid","message":"valid mnem (japanese) (12 words, 51 chars)"}\n` |
| T63 | 1.10 | D `passphrase_note_places` | `<PH>` on stdin, `ms split --phrase - -k 2 -n 3`: stderr has the 1.10 note exactly once, on the line after `share 3 of 3:`; the same with `--json`: once; `ms combine --in s.txt --to T --json` for T in phrase, entropy, ms1: stderr line 1 == the note; and `printf old > f; ms combine --in s.txt --replace --out f`: rc 0, stderr line 1 == `ms: replaced f`, line 2 == the note (Daybreak 2026-12-14, ms#78 review s1 I1) |
| T64 | 1.7 | D `language_defaulted_only_in_phrase_mode` | `ms combine --in s.txt --to entropy --json` and `--to ms1 --json`: stdout has no `language_defaulted` key |
| T65 | 1.13 | D `combine_long_hrp_short_data_is_exit_2` | `laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x` on stdin, `ms combine -`: rc 2; stderr's last line == the 1.13 text |
| T66 | 1.16 | D `uppercase_erasure_is_filled` | `MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F` on stdin, `ms repair --ms1 -`: rc 20; stdout contains `'?' -> 'q'`; stderr has the 1.9 seed-card line |
| T67 | 1.1 DP1, *What exists* | D `out_naming_stdout_fires_the_advisory` | `ms encode --phrase - --out /dev/stdout < p.txt` with stdout a pipe: rc 0; stdout == `<C>\n`; stderr contains `<P>` exactly once; no `ms: replaced`; the same with `ms combine --in s.txt --to ms1 --out /dev/stdout` and `ms encode --phrase - --json --out /dev/stdout`: the advisory once each; `ms combine --in s.txt --to ms1 --replace --out f > f`: no advisory |
| T68 | 1.1 DP1 (MS1-W3) | D `inspect_advisory_has_no_out_clause` | `ms inspect - < c.ms1` (stdout a pipe): rc 0; one stderr line == `<P0>`; stderr does not contain `--out` |
| T69 | 1.1 DP1 (MS1-W3) | D `terminal_advisory_names_the_screen` (`#[cfg(target_os = "linux")]`; util-linux `script`) | `script -qec "ms encode --phrase - < p.txt" /dev/null`: its output, `\r` removed, has one line containing `private key material`, and it ends with `<T>`; `script -qec "ms inspect - < c.ms1" /dev/null`: the same, ending with `<T0>` |
| T70 | 1.15 (MS1-W4) | D `repair_names_a_wrong_length` | `ms repair --ms1 -`, stdin `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7xf` (`<C>` with an `x` before its last character, 51): rc 2, stdout empty, stderr == `error: 51 characters is not a length this card can have (50, 56, 62, 69 or 75): a character is extra or missing (look for a correction mark)\n`; stdin `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7` (49): the same text with 49; the 51 string with `--json`: rc 2, stdout == `{"schema_version":"1","error":{"kind":"NoCardLength","message":"51 characters is not a length this card can have (50, 56, 62, 69 or 75): a character is extra or missing (look for a correction mark)","exit_code":2,"details":{"card_lengths":[50,56,62,69,75],"length":51}}}\n` |
| T71 | 1.15 (MS1-W4) | D `repair_wrong_length_lists_the_kinds_lengths` | `ms repair --ms1 -`, stdin `ms10entrsqgqsqqqqqqqqqqqqqqqqqxqqqqqqqqj9tawneveyd9j` (`<JA>` with an `x` added, 52): rc 2, stderr == `error: 52 characters is not a length this card can have (51, 58, 64, 70 or 77): a character is extra or missing (look for a correction mark)\n`; stdin `ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqxqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk` (`<PL>` with an `x` added, 76): rc 2, stderr == `error: 76 characters is not a length this card can have (75): a character is extra or missing (look for a correction mark)\n` |
| T72 | 1.15 (MS1-W4) | D `prefix_substitution_on_a_mnem_card_still_repairs` | `ms repair --ms1 -`, stdin `ms10entrsqqqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j` (`<JA>` with its `g` read as `q`: 51, an Entr prefix): rc 20; stdout's last line == `<JA>` |
| T73 | 1.19 (MS1-W1) | D `checksum_error_points_to_repair` | stdin `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7xf`, `ms verify -` and `ms decode -`: rc 2, stderr == `error: BCH checksum invalid (short code); engraving error or transcription typo; ms repair --ms1 - may fix it\n`; `ms repair --help` contains `Type ? for each character after ms1 that you cannot read (up to 8, and then every other character must be right), or let repair fix up to 4 changed characters.` |
| T74 | 1.15 (MS1-W4) | D `combine_note_for_a_wrong_length_share` | s.txt holds a 2-of-3 share of `<PH>` with its last character removed, then a whole share: `ms combine --in s.txt`: rc 2; stderr's first line == `note: share 1 of 2: 49 characters is not a length this card can have (50, 51, 56, 58, 62, 64, 69, 70, 75 or 77): a character is extra or missing (look for a correction mark)`, and `ms repair` of that share prints the same sentence |
| T75 | 1.19 (MS1-W1) | D `long_code_checksum_error_names_no_repair` | stdin `ms1` + 123 `q` (126 characters), `ms inspect -`: rc 2, stderr == `error: BCH checksum invalid (long code); engraving error or transcription typo\n` |

## 8. Plan inputs (not a plan)
Step order suggestion for the plan author: codec (MS-04/05/13/14/15/16/18, 12) -> CLI texts
(MS-02/08/09/10/15/17, 1.19) -> `--out` (BRIAN-1, DP2, DP3) -> DP5 -> docs (DP4, MS-03, MS-11) ->
version bumps.

## 9. tk-R (mnemonic-toolkit) lockstep list
- `Cargo.toml` ms-codec rev -> the ms-1 merge; `Cargo.lock`; vendor refresh. `install.sh` pin `ms-cli-v0.25.0`.
- `docs/manual/src/40-cli-reference/43-ms.md`: the patch's hunks minus every `--also-print-secret` row;
  `--replace` rows on encode, repair, hashlock, decode and combine (the 1.1 BRIAN-1 `--replace` help text, the same on
  all five); decode and combine `--out` rows (the 1.1 DP5 help texts as ruled 2026-12-13: new file, refused unless
  `--replace`, public-only `--json`); the G-8 `--allow-argv-secret` row text (1.3); the output paragraph rewritten to DP2, DP3, DP5 and BRIAN-1/BRIAN-4
  (section 1.1 README bullets are the reference); the repair `?` paragraph (1.16); the
  exit-status strings (1.19).
- Every advisory line quoted in the taken `43-ms.md` hunks reads the 1.1 DP1 line a captured run prints
  (`<P>`; `<P0>` for inspect) (the patch quotes its own).
- The `43-ms.md` hashlock `--out` row: the 1.1 hashlock `--out` help text.
- The `43-ms.md` hashlock `--json` row (the cell beginning "one JSON object on stdout in place of the `hash:` line";
  :430 at toolkit 85b5426a) reads: "one JSON object on stdout in place of the `hash:` line; without `--out FILE` it
  carries the secret, so the private-key-material advisory fires and the stderr card names the JSON fields instead
  of printing the preimage; with `--out FILE` it carries only public fields, no advisory fires, and the card says
  the preimage is in FILE".
- `43-ms.md` `--emit-record` paragraph (beginning "**`ms hashlock --emit-record` writes the `phrase:` record.**";
  :738-743 at toolkit 85b5426a): its last sentence becomes "The record carries the phrase, so it
  goes on the card and never in the stdout `hash:` line; under `--json` without `--out FILE` it is in the object
  (`phrase_record`) and the card names it there, and under `--out FILE --json` it stays on the card, because the JSON
  then carries only public fields."
- `mnemonic repair --ms1 --out FILE` (`crates/mnemonic-toolkit/src/cmd/repair.rs` and its `--out` help; SECRET `tk-repair-ms1-out-stdout-secret`):
  in text mode stdout carries no report and no corrected string; `--json` prints only the 1.1 DP2 repair-row public
  fields; stderr gets `repair: wrote the private file. Corrected symbols: <n>`; the help drops "With --ms1, stdout
  still carries the report and the repaired string, as `ms repair --out` does". The 1.9 per-kind UNVERIFIED lines
  and the 1.15 text are taken for ms1. `tests/cli_repair_parity.rs`: `uncorrectable()` also matches the 1.15 text,
  and the harness passes with `MS_BIN` = ms-cli 0.25.0 (the run is recorded in the tk-R PR).
- New RED rows for `mnemonic repair --ms1` with `?` and with mixed case (repair.rs); SPEC_repair_move
  gains the ms1 `?` sentence.
- MS-06 carry-over: check the toolkit's own readers for the read-scope pin.
- Daybreak 2026-12-14 (MS1-W3): `src/secret_advisory.rs` carries the four 1.1 DP1 lines byte for byte, picked
  by `std::io::stdout().is_terminal()` and by whether the verb takes `--out FILE` (only `mnemonic repair` does;
  every other PrivateKeyMaterial verb prints `<T0>` or `<P0>`). They replace the tk-1 R1 line. Re-pinned:
  `tests/bughunt_1119_unbounded_args.rs` (`ADVISORY`), `tests/bughunt_s5.rs` and `tests/cli_ms_shares_consume.rs`
  (`PK_ADVISORY`), `tests/cli_stdio_contract.rs` (`BEARER`; the umask in its setup commands is the test's own
  shell and stays), the `secret_advisory.rs` unit literals; `docs/manual/src/40-cli-reference/41-mnemonic.md`,
  `24-recover.md` and `43-ms.md`, and every regenerated transcript that holds the line. `MNEMONIC_FORCE_TTY`
  does not change the advisory (it gates auto-repair only).
- Daybreak 2026-12-14 (MS1-W4): `src/repair.rs` `repair_via_ms_codec` maps `ms_codec::Error::NoCardLength` to a
  new `RepairError::NoCardLength { chunk_index, detail }`, printed `repair: chunk <i>: <the codec text>`, which
  `is_indel_trigger` counts (so `--max-indel 1` still searches); `src/error.rs` `ms_codec_exit_code` classifies
  `NoCardLength` as INVALID (2) and `src/friendly.rs` `friendly_ms_codec` prints its Display.
  `tests/cli_repair_parity.rs`: the T70 51-character string exits 2 in both and both name the length.

## 10. gui-R (mnemonic-gui) obligations
- `pinned-upstream.toml` -> `ms-cli-v0.25.0`.
- Take the patch's gui hunks minus the 4 `--also-print-secret` rows.
- Rows for `--replace` (encode, repair, hashlock, decode, combine) and Save rows for decode and combine `--out`
  (`src/schema/ms.rs` `DECODE_FLAGS` and `COMBINE_FLAGS`; :215 and :677 at gui 41b4f9f). The mirrored help texts are 1.1's.
- **G-1:** when the holder answers Replace? for the `--out` Save row of encode, repair, non-random hashlock, decode
  or combine, the argv gains `--replace` (`replace_question.rs`). Without it the run exits 8. Split and
  `hashlock --random` never get `--replace` (`--random --replace` is exit 64).
- The gui parses no ms JSON, so DP2's field lists need no gui change. Build-first track, class B review.
- Daybreak 2026-12-14 (MS1-W3): no gui code change. The gui runs ms and mnemonic with stdout piped, so its
  stderr pane shows `<P>` or `<P0>`; the tutorial snapshots that hold the line (`tests/snapshots/tutorial/*.stderr.txt`)
  re-record on the pin move. FOLLOWUPS F6.
- **G-10:** `src/form/conditional.rs` `form_notices` (ms hashlock; :1328 at gui 41b4f9f) shows `--json: stdout then carries the
  secret` only when `--json` is ticked and `--out` holds no path (empty or `-`); with an `--out` path the note is
  not shown, because the JSON then carries only public fields. `tests/part_b_forms.rs:297` keeps its case and gains
  the `--out` one.
- `src/schema/ms.rs` `--emit-record` help mirror (:893 at gui 41b4f9f) reads `Also print a `phrase:` record on the card (under
  --json without --out FILE, in the object instead), for `me sysw pack --pack-preimage`. Phrase source only.`
- **Manual-gui pin move (mnemonic-toolkit repo, after gui-R tags a gui release that pins `ms-cli-v0.25.0`; tk
  architect R8 and X-3).** One toolkit change moves `docs/manual-gui/pinned-upstream.toml` to that gui tag and the
  `.github/workflows/manual-gui.yml` ms-cli install (`--tag ms-cli-v0.24.0 ms-cli`) to `ms-cli-v0.25.0`, regenerates
  the ms-produced manual-gui transcripts, and applies to `docs/manual-gui/src/60-ms/*` the `43-ms.md` changes of
  section 9. In `6c-hashlock.md` (`:48` and `:161-162` at toolkit 85b5426a) "carries the secret" gains "unless
  `--out` names a file", and the quoted form note follows G-10.

## 11. Proposed records (direct-pushed after merge; not in this PR)
- W1 (WORDING_REVIEW): the four DP1 advisory lines `<T>`, `<T0>`, `<P>`, `<P0>` (1.1; MS1-W3, walk ruling "Screen-aware"), byte-identical in the toolkit; they supersede the tk-1 R1 text and tk TK1DB-W1.
- W2 (WORDING_REVIEW): the 1.15 uncorrectable text.
- W3 (WORDING_REVIEW): the BRIAN-1 refusal, `--replace` help, `--random --replace` text, the stdin
  same-file text, the `repair: wrote the private file` line, the hashlock card line 1 under `--out FILE --json`,
  the hashlock card line 1 with `--emit-record` under `--out FILE --json`, the
  `--emit-record --no-engraving-card` `--out FILE` refusal, the hashlock `--json`, `--out` and `--emit-record` help texts,
  the decode and combine `--out` help texts as ruled 2026-12-13, the BRIAN-1
  refusal with `ms decode` / `ms combine`.
- F1 (FOLLOWUPS, secret-criticals): the MS-01 row (grade's "new secret-criticals row needed").
- F2 (FOLLOWUPS): the MS-13 message names the data part's length as the "string length".
- W4 (WORDING_REVIEW): the 1.11 README texts (root, ms-codec) and the DP4 `## Quickstart` heading.
- F3 (FOLLOWUPS, mnemonic-toolkit, secret-criticals): `tk-repair-ms1-out-stdout-secret` (section 9, tk-R).
- W5 (WORDING_REVIEW): the 1.15 wrong-length text (MS1-W4, walk ruling "Name the length").
- W6 (WORDING_REVIEW): the 1.19 repair `about` first sentence and the strict-verb checksum text (MS1-W1).
- F4 (FOLLOWUPS, mnemonic-toolkit): `tk-manual-ms1-x-is-a-character` (MS1-W5).
- F5 (FOLLOWUPS): `ms-repair-length-share-and-prefix` (MS1-W4).
- F6 (FOLLOWUPS, mnemonic-gui): `gui-ms-advisory-piped-text` (MS1-W3).
- Closures (after merge): `ms-hashlock-random-json-only-copy`, `ms-decode-combine-out`,
  `ms-derive-phrase-arm-no-one-liner`, `ms-argv-guard-accept-warn`, `cc1205-ms4-parts-debug-prints-data`,
  `ms-codec-payload-zeroize-public-api`, `ms-verify-mnem-labelled-entr`, `cc1205-ms4-verify-says-entr`,
  `ms-repair-exit4-unverified-line-for-hashlock-plate`, `ms-combine-accepts-non-ms-hrp`,
  `ms-codex32-parts-short-data-panic`, `ms-repair-accepts-mixed-case-with-typo`,
  `ms-too-many-errors-says-more-than-8`, `impl-bch-erasure-decoding-ms`, `cc1205-ms4-split-rng-panic`.

## 12. Gate
`scripts/spec-gate-daybreak-ms1.sh` checks the `gate` block below: each `cite` line's text is on that
line of that file at base; each `pcite` text is an added line of the patch; each `slug` is open in
base FOLLOWUPS; each `run` command, run against the base or patched binary, exits as stated and its
output contains each `out` text; every MS-01..MS-18 has a `Daybreak 2026-12-13 (MS-xx)` line in the
edited specs; TRACE test names are unique; every section 4 name is a `fn` at base. `--self-test`
plants a bad cite and must fail.
**Not covered:** behaviour that differs from both base and patch (DP2 shapes, BRIAN-1 and BRIAN-4
texts, `--replace` on decode and combine, the exclusive write (T58), the rewritten T25, the Q2
hashlock refusal text and card under `--out FILE --json`, the 1.15 and 1.16 strict-verb texts, DP5, the 1.9
hashlock line's `--no-engraving-card`, the 1.11 README edits, the T67 advisory; the patch refuses a stream, a
directory and a link loop with exit 8, so 1.1 *What exists* runs on base only) is
not executed: no binary has it yet; the plan's RED rows carry it. What the gate does run for the
2026-12-13 fold: the public-only JSON examples of T13, T23 and T50 (as `jq del(...)` of base or patch
output), the base card and record pins T51 and T52 cite, and grep checks (the tk-1 R1 advisory bytes in
two files, no open-question marker, the 70 -> 77 total, the BRIAN-1 text for decode and combine, TRACE ids
T01..T67 once each). Prose judgement, wording quality and the toolkit/gui lists are not checked.

```gate
cite base crates/ms-cli/src/out.rs:99 already exists; {what} will not overwrite it (choose another file, or move the old one first)
cite base crates/ms-cli/src/out.rs:88 and standard output are the same file (the same path, a symlink or a hard link)
cite base crates/ms-cli/src/out.rs:75 cannot write the output: {}: {}{}
cite base crates/ms-cli/src/codex32_friendly.rs:19 not a valid codex32 length (need 48-93 short or 125-127 long)
cite base crates/ms-cli/src/codex32_friendly.rs:22 invalid character '{}' (not in codex32 alphabet)
cite base crates/ms-codec/src/error.rs:189 wrong HRP: got {:?}, expected \"ms\"
cite base design/SPEC_ms_cli_v0_1.md:207 OK: valid v0.1 entr (<N> words, <M> chars)
cite base design/FIX_stdio_contract.md:88 does not write into a file it reads its input from. Write to a new name.
slug base ms-hashlock-random-json-only-copy
slug base ms-decode-combine-out
slug base ms-argv-guard-accept-warn
slug base cc1205-ms4-parts-debug-prints-data
slug base ms-verify-mnem-labelled-entr
slug base cc1205-ms4-verify-says-entr
slug base ms-repair-exit4-unverified-line-for-hashlock-plate
slug base ms-combine-accepts-non-ms-hrp
slug base ms-codex32-parts-short-data-panic
slug base ms-repair-accepts-mixed-case-with-typo
slug base ms-too-many-errors-says-more-than-8
slug base cc1205-ms4-split-rng-panic
heading base ms-derive-phrase-arm-no-one-liner
heading base ms-codec-payload-zeroize-public-api
heading base impl-bch-erasure-decoding-ms
pcite pub(super) const PASSPHRASE_NOTE: &str = "note: these shares do not contain a BIP-39 passphrase. If you used one, back it up separately and check the recovered wallet.";
pcite language_defaulted: Some(kind == "entr"),
pcite "the OS random source is unavailable. No result was produced"
pcite /// share-set so the wordlist language survives the split. Bounds: 2 ≤ K ≤ 9 and K ≤ N ≤ 31.
pcite Label the backup **ms1** with its payload kind.
pcite repair: correction UNVERIFIED — do not use or engrave this result
pcite repair: wrote the private file. Corrected symbols: {}
run base 0 printf '%s\n' "$PH" | ms encode --phrase -
out stderr warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
run base 101 printf '%s\n' laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x | ms inspect -
run patch 2 printf '%s\n' laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x | ms inspect -
out stderr error: string length 13 not a valid codex32 length (need 48-93 short or 125-127 long)
run base 2 printf '%s\n' ms10entrs?qqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode -
out stderr error: mixed case at character '?' (codex32 strings must be all-lower or all-upper)
run patch 2 printf '%s\n' ms10entrs?qqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode -
out stderr error: mixed case at character '?' (codex32 strings must be all-lower or all-upper)
run base 2 printf '%s\n' MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F | ms decode -
out stderr error: invalid character '?' (not in codex32 alphabet)
run base 20 printf '%s\n' ms10entrSqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p | ms repair --ms1 -
run patch 2 printf '%s\n' ms10entrSqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p | ms repair --ms1 -
out stderr error: mixed case at character 'S' (codex32 strings must be all-lower or all-upper)
run base 2 printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | sed 's/qqqqq/ppppp/' | ms repair --ms1 -
run patch 20 printf '%s\n' ms10entrs?qqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 -
out stdout '?' -> 'q'
out stderr repair: correction UNVERIFIED — a corrected seed card cannot be self-verified; confirm the derived address/xpub against a known-good copy before use; BIP-93 recommends confirming a corrected codex32 string
run patch 20 printf '%s\n' 'ms10entrs????????qqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f' | ms repair --ms1 - --json
out stdout "was":"?","now":"q"
run patch 2 printf '%s\n' 'ms10entrs????????qqqqqqqqqqqqqqqqqqqqcj9sxraq34v7p' | ms repair --ms1 -
run patch 2 printf '%s\n' 'ms10entrs????????qqqqpqqqqqqqqqqqqqqqcj9sxraq34v7f' | ms repair --ms1 -
run patch 2 printf '%s\n' 'ms10entrs?????????qqqqqqqqqqqqqqqqqqqcj9sxraq34v7f' | ms repair --ms1 -
run patch 64 ms derive --phrase-stdin
out stderr       ms derive --phrase - --origin-path <NAME>
run patch 0 printf '%s\n' "$PH" | ms derive --phrase - --origin-path bip84
out stdout 73c5da0a
run patch 0 printf '%s\n' ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j | ms verify -
out stdout OK: valid mnem (japanese) (12 words, 51 chars)
run patch 0 printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms verify -
out stdout OK: valid v0.1 entr (12 words, 50 chars)
run patch 20 printf '%s\n' ms10hashsqvqpqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk | ms repair --ms1 -
out stderr repair: correction UNVERIFIED — use `ms hashlock --kind <TYPE> --in FILE`
run patch 0 printf '%s\n' ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk > hl.ms1 && ms hashlock --kind sha256 --in hl.ms1
out stdout hash:66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925
run patch 0 printf '%s\n' "$PH" | ms split --phrase - -k 2 -n 3 2>/dev/null > s.txt && ms combine --in s.txt --json 2>/dev/null
out stdout "language":"english","language_defaulted":true,"word_count":12
run patch 4 printf '%s\n' "$PH" | ms split --phrase - -k 2 -n 3 2>/dev/null > s.txt && ms combine --in s.txt --json 2>/dev/null > c.json; { jq -e '.language_defaulted == true' c.json >/dev/null || exit 9; } && jq -e 'select(.language_defaulted == false) | .phrase' c.json
run patch 0 printf '%s\n' ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j | ms decode - 2>/dev/null | sed -n 's/^phrase: //p' > ja.txt && ms split --phrase - --language japanese -k 2 -n 3 < ja.txt 2>/dev/null > sj.txt && ms combine --in sj.txt --json 2>/dev/null | jq -e 'select(.language_defaulted == false) | .phrase'
out stdout あいこくしん
run patch 0 printf '%s\n' "$PH" | ms split --phrase - -k 2 -n 3
out stderr note: these shares do not contain a BIP-39 passphrase. If you used one, back it up separately and check the recovered wallet.
run patch 0 ms split --help
out stdout Bounds: 2 ≤ K ≤ 9 and K ≤ N ≤ 31.
run patch 0 ms decode ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
out stderr warning: argument 2 (50 characters) looks like a secret (an ms1 share); it is now in your shell history. It was taken as ms1 input.
run patch 64 ms hashlock --kind sha256 --random --replace --out z.txt
run patch 64 printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms repair --ms1 - --replace
out stderr error: --replace requires --out FILE
run base 0 printf '%s\n' ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f | ms decode - --json 2>/dev/null | jq -c 'del(.phrase,.entropy_hex)'
out stdout {"schema_version":"1","language":"english","word_count":12,"language_defaulted":true}
run base 0 printf '%s\n' ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk | ms decode - --json 2>/dev/null | jq -c 'del(.preimage_hex)'
out stdout {"digest":"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925","digest_kind":"sha256","digests_by_kind":{"hash160":"b8bcb07f6344b42ab04250c86a6e8b75d3fdbbc6","hash256":"2b32db6c2c0a6235fb1397e8225ea85e0f0e6e8c7b126d0016ccbde0e667151e","ripemd160":"d1a70126ff7a149ca6f9b638db084480440ff842","sha256":"66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925"},"kind":"preimage"}
run patch 0 printf '%s\n' "$PH" | ms split --phrase - -k 2 -n 3 2>/dev/null > s.txt && for t in phrase entropy ms1; do ms combine --in s.txt --to $t --json 2>/dev/null | jq -c 'del(.phrase,.entropy_hex,.ms1)'; done
out stdout {"schema_version":"1","kind":"entr","language":"english","language_defaulted":true,"word_count":12}
out stdout {"schema_version":"1","kind":"entr"}
run base 0 printf '%s\n' trail | ms hashlock --hashlock-phrase-stdin --emit-record --out h.ms1
out stderr THE PREIMAGE -- the secret -- is in h.ms1. THIS CARD CARRIES THE PHRASE RECORD -- also secret.
out stderr record (phrase): phrase:68617264656e65642c747261696c
run base 0 printf '%s\n' trail | ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --json 2>/dev/null | jq -r .phrase_record
out stdout phrase:68617264656e65642c747261696c
run base 64 printf '%s\n' trail | ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --out h.ms1
out stderr error: --emit-record has nowhere to print the `phrase:` record under --no-engraving-card: in text mode the record goes on the card
run base 32 printf '%s\n' "$PH" > p.txt && mkdir dd && ms encode --phrase - --out dd < p.txt
out stderr ms: cannot write the output: the --out file: Is a directory (os error 21)
run base 32 printf '%s\n' "$PH" > p.txt && ln -s dl dl && ms encode --phrase - --out dl < p.txt
out stderr ms: cannot write the output: the --out file: Too many levels of symbolic links (os error 40)
run base 0 printf '%s\n' "$PH" > p.txt && mkfifo -m 600 ff && { timeout 10 cat ff > got & } && ms encode --phrase - --out ff < p.txt && wait && cat got
out stdout ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
run base 32 printf '%s\n' "$PH" > p.txt && ms encode --phrase - --out /dev/null < p.txt
out stderr ms: cannot write the output: the --out file: Operation not permitted (os error 1)
run base 8 ms encode --phrase "$PH" --out - --json
run base 0 printf '%s\n%s\n' xx12vs67qr23cz7seneqty0qstjpc47ywkmmwf4vc2s4z6vcge xx12vs67psmxd8y36p6qvwzq3vkhdgyw4caa4dknw9znum06mk > s.txt && ms combine --in s.txt
out stdout abandon abandon abandon
run patch 2 printf '%s\n%s\n' xx12vs67qr23cz7seneqty0qstjpc47ywkmmwf4vc2s4z6vcge xx12vs67psmxd8y36p6qvwzq3vkhdgyw4caa4dknw9znum06mk > s.txt && ms combine --in s.txt
out stderr note: share 1 of 2 is not an ms1 share string
out stderr note: share 2 of 2 is not an ms1 share string
out stderr error: wrong HRP: got "xx", expected "ms"
run patch 20 printf '%s\n' ms12j22wq7f3qw66rtt202q3w2dlsfg5x0znh87ch7e7k2pxdm | ms repair --ms1 -
out stderr repair: correction UNVERIFIED — a corrected K-of-N share cannot be self-verified; recombine it with the other shares (ms combine) and confirm the recovered seed's address/xpub or the preimage's ms hashlock digest against a trusted policy before use; BIP-93 recommends confirming a corrected codex32 string
run patch 0 ms inspect --help
out stdout Exit status: 0 the string would decode (or the share would combine); 2 would not decode, or would not combine (the report is printed); 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.
run patch 0 ms verify --help
out stdout Exit status: 0 valid (and the phrase matches); 1 the phrase does not match; 2 invalid input; 8 refused (prohibited argument); 32 an I/O failure (added to the code); 64 a bad command line.
run patch 0 ms split --help
out stdout Exit status: 0 done; 2 invalid input; 8 refused (unsafe argument or output); 32 an I/O failure (added to the code); 64 a bad command line (K or N out of range).
run patch 0 printf '%s\n' ms10entrsqgqsqqqqqqqqqqqqqqqqqqqqqqqqqj9tawneveyd9j | ms verify - --json
out stdout {"schema_version":"1","status":"valid","message":"valid mnem (japanese) (12 words, 51 chars)"}
run patch 2 printf '%s\n' laaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa12e0ds56ptqt4x | ms combine -
out stderr error: string length 13 not a valid codex32 length (need 48-93 short or 125-127 long)
run patch 20 printf '%s\n' MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F | ms repair --ms1 -
out stdout '?' -> 'q'
run patch 2 printf '%s\n' MS10ENTRS?QQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F | ms combine -
out stderr error: invalid character '?' (not in codex32 alphabet)
run patch 0 printf '%s\n' ms10hashsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqhw8rk80wzr5sk > hl.ms1 && ms hashlock --kind sha256 --in hl.ms1 --no-engraving-card > o.txt 2>&1; rc=$?; ! grep -q 0000000000000000000000000000000000000000000000000000000000000000 o.txt && exit $rc
```

The `os error 40` sample above is glibc's text. On musl the words are `Symbolic link loop`; the error number
(40 on Linux) and exit 32 are the same.
