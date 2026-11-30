# FIX: an ms1 share on argv is accepted with a warning, no longer refused (ms-argv-guard-accept-warn)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-30. Small-fix track, after W3. FOLLOWUPS slug
`ms-argv-guard-accept-warn` (`design/FOLLOWUPS.md` L1472). Base: `origin/master` `f4b93cf` (ms-cli 0.21.0).

Binding sources:
- Brian, 2026-11-29, Batch 5 and 5b(3) (`coordinator/memory/brian-pr-rulings-1129.md` L47-61): "A secret ms1 share on
  argv: also accept + warn (was refused 8); ms's own argv guard changes in lockstep after W3." Batch 5: processed as
  given, normal result and exit code; a stderr warning that never echoes the value, plus the existing purge block and
  the `-` / `--in FILE` form; lines read from `-` / `--in` are not warned.
- The wording source: `mnemonic-toolkit` `origin/master` `6295452d` `design/SPEC_repair_move.md` section 3.2
  (L280-L457; the FOLLOWUPS line cites it as `#32`), items 4 (L374-L388), 5 (L389-L402) and 6 (L403-L416). The brief
  says to reuse that wording and mirror it exactly in ms.
- Principle `coordinator/memory/expressive-output-permissive-input.md`.

Every "today" statement below was measured on a debug build of `f4b93cf`
(`cargo build --locked -p ms-cli`, cargo 1.85.0). To find the tests that change, a throwaway prototype of rules
W1-W4 was applied, the suite was run, and the prototype was reverted, not committed (diff kept outside the repo as a
reference only: `/scratch/cache/ms-fix-argv-1130-runs/proto.diff`, sha256
`0ebdfec1faf363f86c9af0a4d2b0a113a3b1e0697ab423bff0d4c698af5d9f7d`). Base suite: `905 tests run: 905 passed,
22 skipped`. Prototype: `905 tests run: 895 passed, 10 failed, 22 skipped` (section 5).

**Rulings folded (2026-11-30, second pass).** Q1, Q2 and Q3 of the first draft are closed by the architect's report
(`coordinator/agent-reports/architect-argv-batch5-1130.md`, section B; table in section 9). Everything below states the
ruled text. Q4 (the runnable `--in`/`--out` command lines in `cmd/encode.rs`) is RULED too (third pass, 2026-11-30, architect
`coordinator/agent-reports/architect-argv-c-1130.md` Q-ms4); no point stays open.** The architect's four ms rows are
added (23 -> 27 rows), the six Q4 rows (27 -> 33 rows) and the two no-verb / mistyped-verb rows of review rv-fix-ms-argv-c-1130 I3 (33 -> 35 rows).

## 1. Summary

Today the guard refuses (exit 8, nothing read) any argv token shaped like an ms1 string, whether it is a positional,
the value of `--ms1`, or anything else. Under `--allow-argv-secret` it admits the token silently. After the fix an
ms1-shaped token is accepted on every verb, with or without the override (an ms1-shaped `--in`/`--out` value is used as the path, with the
same warning, and every ms message that shows it names it by position and length): it is handed to the verb's ms1 reader, the
verb gives its normal output and exit code, and stderr first gets one warning per such token that never echoes it,
then the private-channel lines and the purge block once per call. A token the verb has no reader for gets the same
warning with a different last sentence, and the verb answers it as it already does under the override (exit 64 from
clap, which sees `-` in its place, never the value). Nothing else in the guard changes: phrases, hex, passphrases and
hashlock phrases on argv are refused as today.

## 2. Spec delta (holder-visible behaviour, decided)

**W1. Which tokens are ms1 tokens.** A token at argv index >= 1 is an ms1 token when `looks_like_ms1` (the guard's
existing predicate, `argv_guard.rs:156`, delegating to `ms_codec::hashlock::looks_like_ms1`) is true for any of its
`argv_candidates` (the whole token and each `=`-split part, trimmed and lowercased, `argv_guard.rs:119`), except:
- the value of `--phrase`, `--hex`, `--passphrase` or `--hashlock-phrase` (the next token, or the part after the
  first `=` of `--flag=value`): those keep the flag-keyed verdict of today (refused, 8, without the override; admitted
  silently with it). This mirrors the toolkit's "a value the flag-keyed guard judged secret keeps that verdict";
- the token `--allow-argv-secret` itself.

**The value of `--in` / `--out` is an ms1 token too (ruled Q1(b), architect B).** Today it is refused 8 without the
override and a path under it (bh-ms-C1). After the fix, `--in <ms1>`, `--in=<ms1>`, `--out <ms1>` and `--out=<ms1>`
(before any `--`) are judged by the same predicate, warned (always "not taken": no `--in`/`--out` is an ms1 reader),
and **used as the path as given, with or without the override**. N is the token's argv index (for the `=` spelling, the
index of the one token) and L the character count of the whole token, as for every ms1 token.

`--ms1 <v>` and `--ms1=<v>` whose value is ms1-shaped are ms1 tokens (the toolkit's "a table value holding one
(`--ms1 <ms1>` ...) is judged by item 4"). A `--ms1` value that is not ms1-shaped (for example `ms1qqqqqqqq`, fewer
than 48 characters) keeps today's flag-keyed verdict: refused, 8, without the override (control row C2). The guard
still honours no `--`: a token after `--` is judged (row `argv_ms1_after_dashdash_accepted_warned`).

**W2. Accepted, with or without the override.** Every ms1 token is replaced by `-` in the argv handed to clap (for
`--ms1=<v>`, the two tokens `--ms1` `-`, as `substitute` does today) and its exact bytes go into the admitted side
channel: a `--ms1` value under `--ms1`, everything else under `<positional>` in argv order. **Exception (Q1(b)):** an
ms1-shaped `--in`/`--out` value is neither replaced nor put in the admitted map: clap receives it as given, and it is a
path (today's override branch, `argv_guard.rs:338-351`, now taken without the override too). This is today's override
path (`substitute`, `argv_guard.rs:321`; read back by `parse.rs:69/78/99` and `combine.rs:107`), now taken for ms1
tokens without the override as well. `--allow-argv-secret` no longer changes anything for an ms1 token (toolkit item
6); it still governs every other kind. Exit 8 is never returned because of an ms1 token.

**W3. Taken or not taken.** A token is *taken* when clap parses the substituted argv without error and the value clap
binds to the verb's ms1 argument comes from that token: the positional `[MS1]` of `decode`, `inspect`, `verify`,
`derive`, `hashlock`, the positional `<SHARES>...` of `combine`, or `--ms1` of `repair` (the builder checks the
binding with `ArgMatches::indices_of` against the token's argv index). Every other ms1 token is *not taken*: a verb
with no ms1 reader (`encode`, `split`, `vectors`, `gui-schema`, `gen-man`, `help`, no verb at all), `repair` given a
positional, a second positional on a one-positional verb, a value of a non-secret flag (`derive --account <ms1>`), or
the value of `--in`/`--out` (a path), or any call where clap returns an error (including `--help` and `--version`)
or where the guard itself ends the call before the verb reads (the call-level refusal below, or the guard's
flag-shaped-value usage error, exit 64). **A call the guard still refuses for another token (ruled Q2(a), architect
B, the shared rule "NEW (all three)")**, for example `ms verify <ms1> --phrase "<12 words>"`: every ms1 token in it is
*not taken* (it is not handed over). The flag-keyed scan skips ms1 tokens, so the refusal names the other token
(`ms: argument 4 on ARGV ... is a BIP-39 mnemonic.`). stderr prints one not-taken warning per ms1 token in argv order,
the header, the channel lines at eight spaces, an empty line, and then today's refusal for the other token
**unchanged**, which carries the call's one purge block; W4's own purge block is not printed. Exit 8 (exit spec R2).

**W4. What stderr shows, in this order, before any other output of the call** (before clap's error or help, before
the verb's own notes). One line per ms1 token, in argv order, N = its argv index (0 is `ms`, as in every `ms` argv
message today), L = `chars().count()` of the whole argv token (for `--ms1=<v>` that includes `--ms1=`); the value is
never printed:

    warning: argument N (L characters) looks like a secret (an ms1 share); it is now in your shell history. It was taken as ms1 input.

and, for a not-taken token, the last sentence is instead exactly `It was not taken as ms1 input; the channel below
names what reads it.` (toolkit item 4, verbatim). Then, once per call:

    "  Use a private channel next time:"
    one line per channel line of `private_channels(verb, "an ms1 string", true)` (argv_guard.rs:519), with its
      leading four spaces replaced by eight
    an empty line
    six spaces, then the block `mnemonic_io_lib::remedy::history_purge_block("<surface>")` returns, verbatim
      (`<surface>` from `argv_surface`, argv_guard.rs:220: `ms <verb>` for an allowlisted verb, else `ms`)
    when argv[1] is not one of `SUBCOMMANDS`: after the purge block, a newline, then exactly the line
      `            (The first word of this invocation … exited 0.)` (12 spaces, as today's refusal prints it; the
      sentence text is `refusal`'s, argv_guard.rs:624-631) and a newline; nothing else (no trailing spaces). When
      the call ends at a flag-keyed refusal (Q2), that refusal's own breadth paragraph is the only one.

The channel lines are today's ms1 lines, per verb (measured in today's refusals):
- `decode`, `inspect`, `verify`, `derive`, `combine`, `hashlock`: `ms <verb> --in FILE      # read the ms1 from a
  file` and `ms <verb> -              # or pipe it on stdin`;
- `repair`: `ms repair --in FILE      # read the ms1 from a file` and `ms repair --ms1 -        # or pipe it on
  stdin`;
- every other allowlisted verb V (the refusal path keeps today's `none` line unchanged): the single line
  ``        none on `ms V`, which takes no ms1 card; `ms inspect -` and `ms decode -` read one from stdin``;
- with no allowlisted verb (argv[1] not in `SUBCOMMANDS`): the single line
  ``        `ms inspect -` or `ms decode -` (stdin)``.
  (Review rv-fix-ms-argv-c-1130 I1: the not-taken sentence promises that "the channel below names what reads it", so
  the line must name a reader; both commands were run as printed, `echo S | ms inspect -` and `echo S | ms decode -`
  rc 0. The words follow the toolkit `ms1_channel` fallback, argv_shape.rs:598-603.)

When the call ends at a refusal that carries its own purge block (Q2 above), the order is: warnings, header, channel
lines, empty line, that refusal, and no second purge block.

**A value the message must show (Q1(b)).** Every ms message that would print an `--in` or `--out` value that was warned
prints instead `the --in value (argument N, L characters)` (`the --out value ...` likewise): no backticks, N and L as
in the warning. The read error becomes `error: failed to read the --in value (argument N, L characters): <io error>`
(`parse.rs:128`, now with the warning's N and L); the same name replaces the value in every other message that shows
it (sites in section 3). The name carries nothing secret. `--out <ms1>` creates a file whose name is the share
(engrave I-5 and the toolkit's "every token" rule accept this; it is a secret finding below, not a refusal).

**Inside a printed command (Q4).** Where a message puts a warned value into a command the holder is to run
(`cmd/encode.rs:357-370` the `--in` note, reached from `encode` and `split` through `resolve_secret_payload`, and
`note_verb` `:379-383`), the prose names it as above (`If the --in value (argument N, L characters) holds hex entropy,
use the hex channel:`) and the command writes the literal placeholder `FILE` (unquoted) for a warned `--in` value and
the literal `OUT` (unquoted, `--out=OUT`) for a warned `--out` value; `OUT`, not `FILE`, because `--in` and `--out`
both have `value_name = "FILE"` and one name for two files invites writing over the input. An ordinary path keeps
today's text byte for byte (`sh_quote`d). Lines, 10-space indent as today (N, L per W4):

    note: --in reads a PHRASE and never sniffs the file's contents. If the --in value (argument 3, 50 characters) holds hex entropy, use the hex channel:
              ms encode --hex - < FILE

`--out` warned, `--in` ordinary: `          ms encode --out=OUT --hex - < 'hex.txt'`; both warned on split:
`          ms split -k 2 -n 3 --out=OUT --hex - < FILE`. Each line run with the placeholders filled in: rc 0.

Nothing is printed after the purge block by the guard; the verb's own stderr follows directly. A line read from `-`
or `--in` is never warned about (it is not in argv); unchanged.

**W5. Unchanged.** Every other refusal text and exit code of the guard; `Decision::Usage` (the flag-shaped value
check, exit 64); the non-dumpable hardening; the predicate `looks_like_ms1` and the 48-character floor (so `ms1`,
`ms1x`, `ms1-2026-08-23-backup.txt` get no warning, control C3).

## 3. Code paths the guard covers (every call site)

- `crates/ms-cli/src/main.rs:245` `argv_guard::decide(&argv)`: the one entry; arms at :246 (Refuse, prints `ms: ` +
  text, exit 8), :250 (Usage, exit 64), :254 (Proceed). The clap parse at :257 (`Cli::try_parse_from`) is where W3's
  taken/not-taken is known; the warnings print between :254 and the first output of :257's error arm or of the verb.
- `crates/ms-cli/src/argv_guard.rs`: `decide` :278, `override_applies` :299, `substitute` :321, `find_argv_material`
  :460 (must skip ms1 tokens per W1), `material_class` :130 (the ms1 branch :133), `looks_like_ms1` :156,
  `argv_candidates` :119, `argv_surface` :220, `private_channels` :519, `refusal` :607, `ADMITTED` :249 / `admitted`
  :259 (`OnceLock`: one `set` per process, so the ms1 tokens and the override's tokens go into one map).
- Messages that show an `--in`/`--out` value today (all become the named form of W4 when the value was warned; `p` is
  the path): `parse.rs:75` (empty input, `--in {p}`), `:91` (two sources), `:128` (read failure, ruled), `combine.rs:85`
  and `:98` (two sources; no shares), `out.rs:67` and `:76` (write failure), `:89` (`--out` is stdout), `:100`
  (exists), `repair.rs:281` (`--out` not written), `hashlock.rs:540` and `:607/:608` (card line `written to {p}`),
  `split.rs`/`encode.rs` write paths that reuse `out.rs`. The builder greps `.display()` and every `--out`/`--in`
  interpolation in `crates/ms-cli/src`, and the rows assert the value is on neither stream. **Two sites print the value
  inside a command the holder is to run (`cmd/encode.rs:357-370`, `:379-383`): ruled Q4, W4 "Inside a printed command":
the literal `FILE` for a warned `--in` value, `OUT` for a warned `--out` value. These are the only two sites that run
a value (grep of `crates/ms-cli/src` for `sh_quote`, `< {`, `--in {`, `--out {`: every other hit is prose, above).**
- Admitted readers (unchanged code, now also fed without the override): `crates/ms-cli/src/parse.rs:69`
  (`reads_stdin`), `:78` (`empty`), `:99` (`read_raw`); the ms1 channels `cmd/decode.rs:64`, `cmd/inspect.rs:61`,
  `cmd/verify.rs:72`, `cmd/derive.rs:438`, `cmd/hashlock.rs:178` and `:333`, `cmd/combine.rs:107`,
  `cmd/repair.rs:152` (`--ms1`). Other admitted channels, untouched: `cmd/derive.rs:419` (`--passphrase`),
  `cmd/hashlock.rs:166/173/216` (`--hashlock-phrase`, `--hex`).

## 4. RED rows

`S` = `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f` (BIP-93-format card of 16 zero bytes, public; 50
characters). `A`, `B` = two shares of a 2-of-3 split of 16 zero bytes, made at run time by
`ms split -k 2 -n 3 --hex -` with `00000000000000000000000000000000` on stdin, display separators removed (measured:
`ms12cvxfq392lf6cut53j6ndrt3j2usfy4y5q3mrmqcrmmmg3m`, `ms12cvxfpxemnt2drvlxk2p9svxkmr3twgwlqjac9fssmey97e`, 50
characters each; the split's identifier is random, so the test makes its own). Every row runs the built `ms` with
stdin `/dev/null`. `TODAY-8(n, verb)` = exit 8, stdout empty, stderr the guard's refusal, first line
``ms: argument n on ARGV (arguments count from 0, and 0 is `ms` itself) is an ms1 string (or one share of an ms1
share-set).`` (the full refusal for `decode S` is in `/scratch/cache/ms-fix-argv-1130-runs/red-decode-full.txt`).
`W(n, L)` / `Wn(n, L)` = the W4 warning line, taken / not taken. `CH(verb)` = W4's header, channel lines, empty line
and purge block for that verb. Every "expected" stdout, exit code and verb or clap text after the W4 block was measured today on the same command
with `--allow-argv-secret` added (`vectors` excepted: the override does not apply there, so its clap text was
measured on `ms vectors -`). Every row asserts that stderr does not contain the token's value (nor, for a grouped token, any
5-character group after the HRP), and that stdout does not either, except the two `repair --ms1` rows: there stdout is
exactly `S` and a newline (repair's normal output for a clean card), and the row asserts that instead.

| row (test function) | command (after `ms`) | today at `f4b93cf` | expected after the fix |
|---|---|---|---|
| argv_ms1_decode_accepted_warned | `decode S` | TODAY-8(2, decode) | rc 0; stdout `entropy: 00000000000000000000000000000000` / `phrase: abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about` / `language: english (12 words, default — verify against your records)`; stderr W(2, 50), CH(decode), then `note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.` and `warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '\| age -e ...')` |
| argv_ms1_inspect_accepted_warned | `inspect S` | TODAY-8(2, inspect) | rc 0; stdout begins `OK: would decode v0.1`, contains `checksum_valid: true`; stderr W(2, 50), CH(inspect), the stdout-private warning |
| argv_ms1_verify_accepted_warned | `verify S` | TODAY-8(2, verify) | rc 0; stdout `OK: valid v0.1 entr (12 words, 50 chars)`; stderr W(2, 50), CH(verify), nothing else |
| argv_ms1_derive_accepted_warned | `derive S` | TODAY-8(2, derive) | rc 0; stdout contains `master_fingerprint:  73c5da0a`; stderr W(2, 50), CH(derive), then the two `note:` lines `derive --allow-argv-secret S` prints today |
| argv_ms1_hashlock_taken_verb_answers | `hashlock S` | TODAY-8(2, hashlock) | rc 2; stdout empty; stderr W(2, 50), CH(hashlock), then `error: that is a seed backup, not a hashlock preimage; a preimage plate reads ms10hash... (32 bytes, 64 hex characters)` |
| argv_ms1_combine_one_warning_per_share | `combine A B` | TODAY-8(2, combine) | rc 0; stdout `entropy: 00000000000000000000000000000000`, the abandon...about phrase, `kind: entr`; stderr W(2, 50), W(3, 50), CH(combine) once, then the verb's `note:` and stdout-private lines |
| argv_ms1_repair_flag_space_accepted_warned | `repair --ms1 S` | TODAY-8(3, repair) | rc 0; stdout `S`; stderr W(3, 50), CH(repair), the stdout-private warning |
| argv_ms1_repair_flag_equals_accepted_warned | `repair --ms1=S` | exit 8; first line ``ms: argument 2 on ARGV (...) is an ms1 string.`` | rc 0; stdout `S`; stderr W(2, 56), CH(repair), the stdout-private warning |
| argv_ms1_grouped_spelling_accepted_warned | `decode "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qqcj9 sxraq 34v7f"` | TODAY-8(2, decode) | as argv_ms1_decode_accepted_warned with W(2, 59) |
| argv_ms1_uppercase_spelling_accepted_warned | `decode MS10ENTRSQQQQQQQQQQQQQQQQQQQQQQQQQQQQCJ9SXRAQ34V7F` | TODAY-8(2, decode) | as argv_ms1_decode_accepted_warned with W(2, 50) |
| argv_ms1_after_dashdash_accepted_warned | `decode -- S` | TODAY-8(3, decode) | as argv_ms1_decode_accepted_warned with W(3, 50) |
| argv_ms1_override_now_warned | `decode --allow-argv-secret S` | rc 0, the decode stdout; stderr only the `note:` and stdout-private lines (no warning) | rc 0, same stdout; stderr W(3, 50), CH(decode), then the same two lines |
| argv_ms1_encode_not_taken | `encode S` | TODAY-8(2, encode), channel line ``ms encode --help      # `ms encode` has no channel for an ms1 string`` | rc 64; stdout empty; stderr Wn(2, 50), CH(encode) whose channel line is ``        none on `ms encode`, which takes no ms1 card; `ms inspect -` and `ms decode -` read one from stdin``, then `error: unexpected argument '-' found`, empty line, `Usage: ms encode [OPTIONS] <--phrase <PHRASE>\|--hex <HEX>\|--in <FILE>>`, empty line, `For more information, try '--help'.` (clap's text, measured today on `encode --allow-argv-secret S`) |
| argv_ms1_second_positional_not_taken | `decode S S` | TODAY-8(2, decode) | rc 64; stderr Wn(2, 50), Wn(3, 50), CH(decode), then `error: unexpected argument '-' found`, empty line, `Usage: ms decode [OPTIONS] [MS1]`, empty line, `For more information, try '--help'.` |
| argv_ms1_repair_positional_not_taken | `repair S` | TODAY-8(2, repair) | rc 64; stderr Wn(2, 50), CH(repair), then `error: unexpected argument '-' found`, empty line, `Usage: ms repair [OPTIONS] <--ms1 <MS1>\|--in <FILE>>`, empty line, `For more information, try '--help'.` |
| argv_ms1_vectors_not_taken | `vectors S` | TODAY-8(2, vectors), channel line ``ms vectors --help      # `ms vectors` has no channel for an ms1 string`` | rc 64; stderr Wn(2, 50), CH(vectors) whose channel line is ``        none on `ms vectors`, which takes no ms1 card; `ms inspect -` and `ms decode -` read one from stdin``, then `error: unexpected argument '-' found`, empty line, `Usage: ms vectors [OPTIONS]`, empty line, `For more information, try '--help'.` |
| argv_ms1_flag_value_not_taken | `derive --account S` | TODAY-8(3, derive) | rc 64; stderr Wn(3, 50), CH(derive), then `error: invalid value '-' for '--account <ACCOUNT>': invalid digit found in string`, empty line, `For more information, try '--help'.` |
| argv_ms1_help_not_taken | `decode S --help` | TODAY-8(2, decode) | rc 0; stdout = the stdout of `ms decode --help`; stderr Wn(2, 50), CH(decode), nothing else |
| argv_ms1_no_verb_not_taken | `S` | rc 8 (argument 1) | rc 64; stderr Wn(1, 50), header, ``        `ms inspect -` or `ms decode -` (stdin)``, empty line, purge block (surface `ms`), the breadth line, then `error: unrecognized subcommand '-'` and clap's remaining text as measured on `ms -`; S on neither stream |
| argv_ms1_mistyped_verb_not_taken | `encoed S` | rc 8 (argument 2) | rc 64; stderr Wn(2, 50), the same block, then `error: unrecognized subcommand 'encoed'` and clap's remaining text as measured on `ms encoed -`; S on neither stream |
| argv_ms1_in_value_not_taken | `decode --in S` (cwd without a file named S) | TODAY-8(3, decode) | rc 32; stdout empty; stderr Wn(3, 50), CH(decode), then `error: failed to read the --in value (argument 3, 50 characters): No such file or directory (os error 2)`, nothing else (architect B) |
| argv_ms1_in_value_override_no_echo | `decode --allow-argv-secret --in S` | rc 32, `error: failed to read --in S: No such file or directory (os error 2)` (echoes the share) | rc 32; stderr Wn(4, 50), CH(decode), then the same named-value line with argument 4; the value on neither stream |
| argv_ms1_out_value_used_as_path | `encode --hex - --out S`, stdin `00000000000000000000000000000000`, temp cwd | TODAY-8(5, encode), no file | rc 0; stderr Wn(5, 50), CH(encode) and encode's own stderr lines; a file named `S` exists (mode 0600) |
| argv_ms1_with_refused_phrase | `verify S --phrase "<12 words>"` | TODAY-8(2, verify), the ms1 named | rc 8; stderr Wn(2, 50), header, `ms verify` ms1 channel lines at 8 spaces, an empty line, then `ms: argument 4 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.` and today's rest of that refusal, its purge block once; no `warning: argument` line beyond the one |

Control rows (the same output before and after; they pin W1's exceptions and W5):

| row (test function) | command (after `ms`) | expected, both builds |
|---|---|---|
| argv_ms1_c1_phrase_flag_keeps_refusal | `encode --phrase S` | rc 8, stdout empty, stderr first line ``ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.``, no `warning: argument` line |
| argv_ms1_c2_short_ms1_flag_value_keeps_refusal | `repair --ms1 ms1qqqqqqqq` | rc 8, first line ``ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is an ms1 string.``, no `warning: argument` line |
| argv_ms1_c3_hrp_filename_not_warned | `decode ms1-2026-08-23-backup.txt` | rc 2, stderr exactly `error: string length 21 not in v0.1 set [50, 56, 62, 69, 75]` |
| argv_ms1_c4_stdin_line_not_warned | `decode -` with `S` and a newline on stdin | rc 0, the decode stdout; stderr only the `note:` and stdout-private lines |
| argv_ms1_c5_quoted_phrase_still_refused | `encode "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"` | rc 8, first line ``ms: argument 2 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.`` |

Every row above, run on the unmodified base `f4b93cf` (the debug build `ms 0.21.0`, run by
`/scratch/cache/fold-ms-argv-b-runs/rows.sh`, output kept in `base-rows.txt` there): the first 24 RED rows exit 8 (or 32 for
`argv_ms1_in_value_override_no_echo`, 0 for `argv_ms1_override_now_warned`) with no `warning: argument` line; the 5
control rows give the control column. Expected RED on the base: 24 of 29 fail, the 5 controls pass; GREEN: 29 pass. With the Q4 rows below: 29 of 35 fail,
the 6 controls pass; GREEN: 35 pass.

### Q4 rows (the `--in`/`--out` note)

cwd holds a file named `S` and a file `hex.txt`, both containing `00000000000000000000000000000000`; `Sx` = `S` + `x`.
Every row runs with stdin `/dev/null`. GREEN for each RED row: rc 2; the two note lines exactly as in the table
(the second line is indented 10 spaces); `S` on neither stream; stderr ends with `error: BIP-39 word count 1 invalid
(must be 12, 15, 18, 21, or 24)`. Measured on the base `f4b93cf` (debug build, `ms 0.21.0`) by
`/scratch/cache/fold-q4-runs/rows.sh` (output `base.txt` there; the runner is the architect's `q4rows.sh` plus the
first row):

| row (test function) | command (after `ms`) | today at `f4b93cf` (measured) | GREEN note line 1 tail / line 2 |
|---|---|---|---|
| argv_ms1_in_value_hex_note_placeholder | `encode --in S` | rc 8, guard refusal (``ms: argument 3 on ARGV ... is an ms1 string``) | `the --in value (argument 3, 50 characters) holds hex entropy, use the hex channel:` / `ms encode --hex - < FILE`; after the Wn(3, 50) block (not taken), whose channel line is the `none on `ms encode`, which takes no ms1 card; ...` line of W4 |
| argv_ms1_in_value_hex_note_override | `encode --allow-argv-secret --in S` | rc 2, `S` printed twice (`If S holds ...`, `< 'S'`) | `(argument 4, 50 characters)` / `ms encode --hex - < FILE` |
| argv_ms1_in_equals_hex_note_placeholder | `encode --allow-argv-secret --in=S` | rc 2, `S` printed twice | `(argument 3, 55 characters)` / `ms encode --hex - < FILE` |
| argv_ms1_out_value_hex_note_placeholder | `encode --allow-argv-secret --in hex.txt --out Sx` | rc 2, `--out='Sx'` | `If hex.txt holds hex entropy, use the hex channel:` / `ms encode --out=OUT --hex - < 'hex.txt'` |
| argv_ms1_split_in_and_out_hex_note_placeholders | `split -k 2 -n 3 --allow-argv-secret --in S --out Sx` | rc 2, `S` and `Sx` printed | `(argument 8, 50 characters)` / `ms split -k 2 -n 3 --out=OUT --hex - < FILE` |
| ctl_plain_paths_keep_quoted_form (control) | `encode --in hex.txt --out out.card` | rc 2, unchanged | `If hex.txt holds hex entropy, use the hex channel:` / `ms encode --out='out.card' --hex - < 'hex.txt'` |

Base run (`rows: 6 pass=1 fail=5`; only the control passes). Row 2 on the base, pasted (S shortened):

    FAIL argv_ms1_in_value_hex_note_override rc=2 echo=2
       got1: note: --in reads a PHRASE and never sniffs the file's contents. If S holds hex entropy, use the hex channel:
       got2:           ms encode --hex - < 'S'

## 5. Tests that change

Measured with the prototype (the note above section 1, which implemented Q1(a); under the ruled Q1(b) the builder
re-runs the suite on the first GREEN build and appends any further test it finds to this list in its report): these ten
fail and nothing else does. Read, not run: `tests/bh1119_argv_substitute.rs::argv_sub_in_ms1_shaped_name_reads_named_file`
asserts the exit code and the first stdout line only, so it is expected to keep passing. Each asserts today's exit 8 or
today's refusal text for an ms1 token, and is rewritten to the W1-W4 behaviour (an ms1 row moves from "refused, 8,
leaks nothing" to "accepted or answered, warned, leaks nothing"; the no-leak assertions stay):

- `crates/ms-cli/tests/argv_guard_cross_product.rs::every_argv_channel_refuses_with_the_guards_own_text_and_leaks_nothing`
  (L275): its ms1 rows leave the refusal set; the phrase / hex / passphrase rows stay.
- `crates/ms-cli/tests/argv_guard_cross_product.rs::end_of_options_does_not_buy_past_the_guard` (L330): `decode -- S`
  becomes the warned, accepted case; keep the end-of-options assertion on a phrase.
- `crates/ms-cli/tests/argv_remedy_runs.rs::a_repair_ms1` (L376), `::k_decode_ms1` (L456), `::k_verify_ms1` (L460),
  `::k_hashlock_plate` (L468), `::z_a_channel_is_named_where_one_exists` (L613): they read the channel lines out of
  the refusal; they now read them out of the warning block (W4) and still run each printed line.
- `crates/ms-cli/tests/cli_combine.rs::grouped_shares_re_ingest_privately_and_are_refused_on_argv` (L67): the argv
  half becomes accept + warn; the function is renamed
  `grouped_shares_re_ingest_privately_and_are_warned_on_argv`.
- `crates/ms-cli/tests/exit_codes_constellation.rs::secret_on_argv_is_refused_8` (L152): its secret becomes a phrase
  (still 8) instead of an ms1.
- `crates/ms-cli/tests/history_purge.rs::every_material_verbs_refusal_carries_its_own_verb_qualified_block` (L342):
  the ms1 verbs' block is now in the warning; assert it there.

New: `crates/ms-cli/tests/ms_argv_accept_warn.rs`, one `#[test]` per row of section 4 (all three tables), named exactly
as the row, built with `assert_cmd` as `allow_argv_secret.rs` is. The builder runs it on the base first and records
that exactly the 27 RED functions fail and the 6 control functions pass. Unit rows in `argv_guard.rs` `mod tests`
that assert on `refusal` for an ms1 stay valid only if they still call `refusal` directly; the prototype left all of
them passing.

## 6. Documents that change

In this repository (proposed texts; the CHANGELOG line is holder-visible and goes to review with this document):
- `CHANGELOG.md` `## ms-cli [Unreleased]`, new `### Changed` bullet: "**An ms1 string or share on the command line is
  accepted with a warning, no longer refused** (Brian, 2026-11-29). It is used as given, with the verb's normal output
  and exit code; stderr says which argument it was and how long, never its value, names the private channel and
  prints the history purge block. An ms1-shaped `--in` or `--out` value is used as the path, and ms names it by
  position and length in its messages instead of echoing it. `--allow-argv-secret` is no longer needed for it. Phrases, hex, passphrases and
  hashlock phrases on the command line are still refused (8)."
- `CHANGELOG.md:36` (0.21.0 entry, `8` row) is history; unchanged.
- `design/SPEC_ms_cli_v0_1.md:457` (exit-code table, row 8): "a secret on argv" becomes "a secret on argv other than
  an ms1 string (an ms1 string is accepted with a warning)".
- `design/SPEC_ms_hashlock.md:331` ("the argv guard's own remedy for a refused plate string"): a plate string on argv
  is now accepted with a warning; the sentence names the warning's channel lines instead.
- `README.md`: no line states the ms1 refusal (grep `argv` in README.md: no hit); unchanged.
- `argv_guard.rs` module and item doc comments that say an ms1 is refused (L1-L52, L145-L156): builder updates.

In `mnemonic-toolkit` (NOT in this repository; the toolkit PR that moves ms-cli to 0.22.0, W4 R6, carries them; the
manual mirrors `ms-cli`): `docs/manual/src/40-cli-reference/43-ms.md`. Ruled Q3, texts given by the architect (B):
- L18-26: replace the first sentence with `Since ms-cli 0.17.0, \`ms\` refuses to start when a BIP-39 phrase or raw hex
  entropy sits on its command line, whether positional or after a flag.` and append after `...purge the line from
  history.`: `Since ms-cli 0.22.0 an ms1 string or share on the command line is used as given instead: the verb gives its
  normal result and exit code, and stderr first warns, by position and length only, that it is now in your shell
  history, then names the private channel and prints the same recipe.`
- L38-40: `**\`--allow-argv-secret\`** (accepted by every verb that reads a secret) proceeds anyway for a phrase or hex; an
  ms1 string needs no override. Use it only where argv is safe — a single-user air-gapped box, or an amnesic Tails
  session.`
- L134: `the ms1 string; \`-\` or omitted reads it from stdin (on argv it is used with a warning — see
  [above](#ms-argv-guard))`; L325 and L371 the same without the link.
- L136, L327, L787: `accepted; an ms1 string on argv needs no override`.
- L180: `...(each of those on stdin via \`-\`; on argv the hex and the phrase are refused and an ms1 string is used with a
  warning — see [above](#ms-argv-guard))...`; L188: `admit hex or a phrase on argv (an ms1 string needs no
  override)`.
- L289: `... On argv they are used with a warning (see [above](#ms-argv-guard))`; L291: `accepted; shares on argv need no
  override`; L373: `admit a phrase on argv (an ms1 string needs no override)`.
- L784 (missed by the first draft): `... A literal ms1 here is used with a warning (see [above](#ms-argv-guard))`;
  L799 (missed): `refused: \`--out\` naming stdout.`
Transcripts that need the new ms build are waived until W4. `--help` text: unchanged (ruled Q3; every ms `--help` line
says `8 refused (a secret on argv)`, still true for phrase and hex). mnemonic-gui: no change.

## 7. Coverage map (rule -> rows)

| rule | rows |
|---|---|
| W1 | argv_ms1_in_value_not_taken, argv_ms1_in_value_override_no_echo, argv_ms1_out_value_used_as_path, argv_ms1_repair_flag_equals_accepted_warned, argv_ms1_grouped_spelling_accepted_warned, argv_ms1_uppercase_spelling_accepted_warned, argv_ms1_after_dashdash_accepted_warned; controls c1, c2, c3 |
| W2 | every RED row (exit never 8, value never on stderr; never on stdout except the repair rows' card); argv_ms1_override_now_warned |
| W3 taken | argv_ms1_decode/inspect/verify/derive_accepted_warned, argv_ms1_hashlock_taken_verb_answers, argv_ms1_combine_one_warning_per_share, argv_ms1_repair_flag_space/equals_accepted_warned |
| W3 not taken | argv_ms1_no_verb_not_taken, argv_ms1_mistyped_verb_not_taken, argv_ms1_with_refused_phrase (call-level refusal), argv_ms1_in_value_not_taken, argv_ms1_out_value_used_as_path, argv_ms1_encode_not_taken, argv_ms1_second_positional_not_taken, argv_ms1_repair_positional_not_taken, argv_ms1_vectors_not_taken, argv_ms1_flag_value_not_taken, argv_ms1_help_not_taken |
| W4 | every RED row (order, N, L, sentence variant, channel lines, purge block once); argv_ms1_combine_one_warning_per_share (one line per token, block once); argv_ms1_with_refused_phrase (refusal's own block, none doubled); argv_ms1_in_value_not_taken and argv_ms1_in_value_override_no_echo (the named value) |
| W4 inside a printed command (Q4) | argv_ms1_in_value_hex_note_placeholder, argv_ms1_in_value_hex_note_override, argv_ms1_in_equals_hex_note_placeholder, argv_ms1_out_value_hex_note_placeholder, argv_ms1_split_in_and_out_hex_note_placeholders; control ctl_plain_paths_keep_quoted_form |
| W5 | controls c1, c4, c5; the unchanged suite |

## 8. Gate

`coordinator/scripts/build-gate.sh <worktree> origin/master --rows 'binary(ms_argv_accept_warn)' --rows-expect 35
--no-mutation` on the exact head, once, output to a file, then grep it (exit 3 alone is a pass); its steps are the
`[mnemonic-secret]` section of `coordinator/scripts/build-gate.conf` (toolchain pin, fmt, clippy `-D warnings`,
nextest `--locked`, the conf extras). Expected: 905 base tests plus the 35 new rows, all passing. Not
covered: the macOS, musl, release, miri, FreeBSD and fuzz CI legs, and the toolkit manual transcripts (waived until
W4).

## 9. Decisions

Closed by `coordinator/agent-reports/architect-argv-batch5-1130.md` section B (ruling cited per point; the first draft's
STOP points are Q1-Q3):

| first-draft point | closed by | ruling folded into |
|---|---|---|
| Q1 an ms1-shaped `--in`/`--out` value | "Q1 RULED (b), not the author's (a)": W-s not taken, channel block and purge block, used as the path; every message shows `the --in value (argument N, L characters)` (`--out` likewise); parse.rs:128 and :89 | W1, W2, W3, W4, section 3, rows `argv_ms1_in_value_not_taken`, `argv_ms1_in_value_override_no_echo`, `argv_ms1_out_value_used_as_path` |
| Q2 an ms1 token in a call the guard still refuses | "Q2 RULED (a) = the NEW shared rule": warnings, header, lines, blank, then that refusal unchanged, no second purge block; exit 8 | W3, W4, row `argv_ms1_with_refused_phrase` |
| Q3 manual words and `--help` | "Q3 RULED": `--help` unchanged; the 43-ms.md texts listed in section 6 | section 6 |
| the derivation "not taken mirrors the toolkit's verb-answers-it" | the architect's `<E>` rule: "Not handed over (an option's value, no verb, a clap error, a pre-read refusal)" and rows `argv_ms1_encode_not_taken` etc. kept as measured | W3 |

The `--in=<ms1>` / `--out=<ms1>` spelling (same behaviour as the space spelling today, measured on the base) takes the
same rule, with L = the whole token (the W4 definition of L). The guard's flag-shaped-value usage error (exit 64) with an
ms1 token in the same call takes the not-taken warning block first (W3 "pre-read refusal"; no row; derived, reviewers
check).

**Q4 RULED (a), with one change to the first draft's (a): a warned `--out` value is written `OUT`, not `FILE`** (architect
`architect-argv-c-1130.md` Q-ms4). Runnable commands that print an `--in` or `--out` value: for a warned value the
command writes the literal `FILE` (`--in`) or `OUT` (`--out`), the prose names it as W4 does, an ordinary path keeps its
quoted form. Rejected: (b) dropping the command (loses the only route the note exists to give), (c) printing the value
(echoes the share; measured on the base). Folded into W4 ("Inside a printed command"), section 3, section 4 (the six Q4
rows), section 7 and section 8.

FOLLOWUPS: none appended in the PR. Proposed lines are in the agent report.
