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

**Three questions are open (section 9).** Rows that depend on them are marked. The build waits for the answers.

## 1. Summary

Today the guard refuses (exit 8, nothing read) any argv token shaped like an ms1 string, whether it is a positional,
the value of `--ms1`, or anything else. Under `--allow-argv-secret` it admits the token silently. After the fix an
ms1-shaped token is accepted on every verb, with or without the override: it is handed to the verb's ms1 reader, the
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
- the token `--allow-argv-secret` itself;
- the value of `--in` / `--out`: **open, Q1** (today: refused, 8, without the override; a path under it, bh-ms-C1).

`--ms1 <v>` and `--ms1=<v>` whose value is ms1-shaped are ms1 tokens (the toolkit's "a table value holding one
(`--ms1 <ms1>` ...) is judged by item 4"). A `--ms1` value that is not ms1-shaped (for example `ms1qqqqqqqq`, fewer
than 48 characters) keeps today's flag-keyed verdict: refused, 8, without the override (control row C2). The guard
still honours no `--`: a token after `--` is judged (row `argv_ms1_after_dashdash_accepted_warned`).

**W2. Accepted, with or without the override.** Every ms1 token is replaced by `-` in the argv handed to clap (for
`--ms1=<v>`, the two tokens `--ms1` `-`, as `substitute` does today) and its exact bytes go into the admitted side
channel: a `--ms1` value under `--ms1`, everything else under `<positional>` in argv order. This is today's override
path (`substitute`, `argv_guard.rs:321`; read back by `parse.rs:69/78/99` and `combine.rs:107`), now taken for ms1
tokens without the override as well. `--allow-argv-secret` no longer changes anything for an ms1 token (toolkit item
6); it still governs every other kind. Exit 8 is never returned because of an ms1 token.

**W3. Taken or not taken.** A token is *taken* when clap parses the substituted argv without error and the value clap
binds to the verb's ms1 argument comes from that token: the positional `[MS1]` of `decode`, `inspect`, `verify`,
`derive`, `hashlock`, the positional `<SHARES>...` of `combine`, or `--ms1` of `repair` (the builder checks the
binding with `ArgMatches::indices_of` against the token's argv index). Every other ms1 token is *not taken*: a verb
with no ms1 reader (`encode`, `split`, `vectors`, `gui-schema`, `gen-man`, `help`, no verb at all), `repair` given a
positional, a second positional on a one-positional verb, a value of a non-secret flag (`derive --account <ms1>`), or
any call where clap returns an error (including `--help` and `--version`). In a call the guard still refuses for
another token: **open, Q2**.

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
    when the verb is not allowlisted: today's breadth paragraph from `refusal` (argv_guard.rs:624-631), verbatim

The channel lines are today's ms1 lines, per verb (measured in today's refusals):
- `decode`, `inspect`, `verify`, `derive`, `combine`, `hashlock`: `ms <verb> --in FILE      # read the ms1 from a
  file` and `ms <verb> -              # or pipe it on stdin`;
- `repair`: `ms repair --in FILE      # read the ms1 from a file` and `ms repair --ms1 -        # or pipe it on
  stdin`;
- every other verb: ``ms <verb> --help      # `ms <verb>` has no channel for an ms1 string``; with no allowlisted
  verb the verb word is `encode`, as `refusal` does today (`unwrap_or("encode")`, argv_guard.rs:609).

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
measured on `ms vectors -`). Every row also asserts that stderr and stdout do not contain the token's value (nor,
for a grouped token, any 5-character group of it after the HRP).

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
| argv_ms1_encode_not_taken | `encode S` | TODAY-8(2, encode), channel line ``ms encode --help      # `ms encode` has no channel for an ms1 string`` | rc 64; stdout empty; stderr Wn(2, 50), CH(encode), then `error: unexpected argument '-' found`, empty line, `Usage: ms encode [OPTIONS] <--phrase <PHRASE>\|--hex <HEX>\|--in <FILE>>`, empty line, `For more information, try '--help'.` (clap's text, measured today on `encode --allow-argv-secret S`) |
| argv_ms1_second_positional_not_taken | `decode S S` | TODAY-8(2, decode) | rc 64; stderr Wn(2, 50), Wn(3, 50), CH(decode), then `error: unexpected argument '-' found`, empty line, `Usage: ms decode [OPTIONS] [MS1]`, empty line, `For more information, try '--help'.` |
| argv_ms1_repair_positional_not_taken | `repair S` | TODAY-8(2, repair) | rc 64; stderr Wn(2, 50), CH(repair), then `error: unexpected argument '-' found`, empty line, `Usage: ms repair [OPTIONS] <--ms1 <MS1>\|--in <FILE>>`, empty line, `For more information, try '--help'.` |
| argv_ms1_vectors_not_taken | `vectors S` | TODAY-8(2, vectors), channel line ``ms vectors --help      # `ms vectors` has no channel for an ms1 string`` | rc 64; stderr Wn(2, 50), CH(vectors), then `error: unexpected argument '-' found`, empty line, `Usage: ms vectors [OPTIONS]`, empty line, `For more information, try '--help'.` |
| argv_ms1_flag_value_not_taken | `derive --account S` | TODAY-8(3, derive) | rc 64; stderr Wn(3, 50), CH(derive), then `error: invalid value '-' for '--account <ACCOUNT>': invalid digit found in string`, empty line, `For more information, try '--help'.` |
| argv_ms1_help_not_taken | `decode S --help` | TODAY-8(2, decode) | rc 0; stdout = the stdout of `ms decode --help`; stderr Wn(2, 50), CH(decode), nothing else |

Control rows (the same output before and after; they pin W1's exceptions and W5):

| row (test function) | command (after `ms`) | expected, both builds |
|---|---|---|
| argv_ms1_c1_phrase_flag_keeps_refusal | `encode --phrase S` | rc 8, stdout empty, stderr first line ``ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.``, no `warning: argument` line |
| argv_ms1_c2_short_ms1_flag_value_keeps_refusal | `repair --ms1 ms1qqqqqqqq` | rc 8, first line ``ms: argument 3 on ARGV (arguments count from 0, and 0 is `ms` itself) is an ms1 string.``, no `warning: argument` line |
| argv_ms1_c3_hrp_filename_not_warned | `decode ms1-2026-08-23-backup.txt` | rc 2, stderr exactly `error: string length 21 not in v0.1 set [50, 56, 62, 69, 75]` |
| argv_ms1_c4_stdin_line_not_warned | `decode -` with `S` and a newline on stdin | rc 0, the decode stdout; stderr only the `note:` and stdout-private lines |
| argv_ms1_c5_quoted_phrase_still_refused | `encode "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"` | rc 8, first line ``ms: argument 2 on ARGV (arguments count from 0, and 0 is `ms` itself) is a BIP-39 mnemonic.`` |

Rows pending an answer (not written until answered): `decode --in S` (Q1; today rc 8, TODAY-8(3, decode); under the
override today rc 32, `error: failed to read --in S: No such file or directory (os error 2)`, which echoes the
value) and `verify S --phrase "<12 words>"` (Q2; today TODAY-8(2, verify), the ms1 named first).

## 5. Tests that change

Measured with the prototype (the note above section 1): these ten fail and nothing else does. Each asserts today's exit 8 or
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

New: `crates/ms-cli/tests/ms_argv_accept_warn.rs`, one `#[test]` per row of section 4 (both tables), named exactly
as the row, built with `assert_cmd` as `allow_argv_secret.rs` is. The builder runs it on the base first and records
that exactly the 18 RED functions fail and the 5 control functions pass. Unit rows in `argv_guard.rs` `mod tests`
that assert on `refusal` for an ms1 stay valid only if they still call `refusal` directly; the prototype left all of
them passing.

## 6. Documents that change

In this repository (proposed texts; the CHANGELOG line is holder-visible and goes to review with this document):
- `CHANGELOG.md` `## ms-cli [Unreleased]`, new `### Changed` bullet: "**An ms1 string or share on the command line is
  accepted with a warning, no longer refused** (Brian, 2026-11-29). It is used as given, with the verb's normal output
  and exit code; stderr says which argument it was and how long, never its value, names the private channel and
  prints the history purge block. `--allow-argv-secret` is no longer needed for it. Phrases, hex, passphrases and
  hashlock phrases on the command line are still refused (8)."
- `CHANGELOG.md:36` (0.21.0 entry, `8` row) is history; unchanged.
- `design/SPEC_ms_cli_v0_1.md:457` (exit-code table, row 8): "a secret on argv" becomes "a secret on argv other than
  an ms1 string (an ms1 string is accepted with a warning)".
- `design/SPEC_ms_hashlock.md:331` ("the argv guard's own remedy for a refused plate string"): a plate string on argv
  is now accepted with a warning; the sentence names the warning's channel lines instead.
- `README.md`: no line states the ms1 refusal (grep `argv` in README.md: no hit); unchanged.
- `argv_guard.rs` module and item doc comments that say an ms1 is refused (L1-L52, L145-L156): builder updates.

In `mnemonic-toolkit` (lockstep PR, the manual mirrors `ms-cli`): `docs/manual/src/40-cli-reference/43-ms.md` at
`6295452d`: L16-L40 (section `#ms-argv-guard`, "Secret material never goes on argv"), and the table cells L134, L136,
L180, L188, L289, L291, L325, L327, L371, L373 (each says an ms1 on argv "is refused" or that `--allow-argv-secret`
"admit[s] the ms1 string"). Their new wording is **open, Q3**. Transcripts that need the new ms build are waived until
W4. mnemonic-gui: no change unless Q3 changes a `--help` line (the gui mirrors `ms gui-schema`).

## 7. Coverage map (rule -> rows)

| rule | rows |
|---|---|
| W1 | argv_ms1_repair_flag_equals_accepted_warned, argv_ms1_grouped_spelling_accepted_warned, argv_ms1_uppercase_spelling_accepted_warned, argv_ms1_after_dashdash_accepted_warned; controls c1, c2, c3 |
| W2 | every RED row (exit never 8, value never on stdout or stderr); argv_ms1_override_now_warned |
| W3 taken | argv_ms1_decode/inspect/verify/derive_accepted_warned, argv_ms1_hashlock_taken_verb_answers, argv_ms1_combine_one_warning_per_share, argv_ms1_repair_flag_space/equals_accepted_warned |
| W3 not taken | argv_ms1_encode_not_taken, argv_ms1_second_positional_not_taken, argv_ms1_repair_positional_not_taken, argv_ms1_vectors_not_taken, argv_ms1_flag_value_not_taken, argv_ms1_help_not_taken |
| W4 | every RED row (order, N, L, sentence variant, channel lines, purge block once); argv_ms1_combine_one_warning_per_share (one line per token, block once) |
| W5 | controls c1, c4, c5; the unchanged suite |

## 8. Gate

`coordinator/scripts/build-gate.sh <worktree> origin/master --rows 'binary(ms_argv_accept_warn)' --rows-expect 23
--no-mutation` on the exact head, once, output to a file, then grep it (exit 3 alone is a pass); its steps are the
`[mnemonic-secret]` section of `coordinator/scripts/build-gate.conf` (toolchain pin, fmt, clippy `-D warnings`,
nextest `--locked`, the conf extras). Expected: 905 base tests plus the 23 new rows, all passing. Not
covered: the macOS, musl, release, miri, FreeBSD and fuzz CI legs, and the toolkit manual transcripts (waived until
W4).

## 9. Questions for Brian (open; the build waits)

- **Q1. An ms1-shaped value of `--in` / `--out`** (`ms decode --in <ms1>`), before `--`. The toolkit judges every
  token including `--in` values, and names an unopenable dense path as "the `--in` value (argument N, L characters)
  could not be opened"; ms has no such text, and under the override today ms prints
  `error: failed to read --in <value>: No such file or directory (os error 2)` (exit 32), which echoes the share.
  (a) Recommended: unchanged. Without the override it stays refused (8, today's text, which names `--in FILE` and
  `-`); under the override it stays a path (bh-ms-C1). It is a file-name channel, not an ms1 reader, and a file named
  like a share is almost surely the share typed in the wrong place. (b) The W4 warning with "not taken", then used as
  a path, and ms's read error redacted for such a value (a new text to word).
- **Q2. An ms1 token in a call the guard still refuses for another token** (`ms verify <ms1> --phrase "<12
  words>"`, or a quoted phrase positional beside a share), without the override. Today the refusal names whichever
  comes first (here the ms1, argument 2). (a) Recommended: the W4 warning lines with "not taken", the header and the
  ms1 channel lines, an empty line, then today's refusal for the other token, unchanged (it carries the call's one
  purge block, so W4's purge block is not printed); exit 8. (b) Today's refusal only, now naming the other token, no
  ms1 warning. (c) The full W4 block, then the refusal without its own purge block (changes the refusal text).
- **Q3. The words for `--allow-argv-secret` and the ms1 rows in the manual and `--help`.** The ms1 positional's help
  (`ms1 string to decode. Use `-` or omit to read from stdin`) states no refusal and stays. `--allow-argv-secret`'s
  help (`Proceed even though secret material is on argv.`) stays true (it still admits phrases, hex, passphrases and
  hashlock phrases, and a short `--ms1` value). The manual cells listed in section 6 need new words, for example
  `[MS1]`: "the ms1 string; `-` or omitted reads it from stdin (on argv it is accepted with a warning — see above)" and
  `--allow-argv-secret`: "admit a phrase or hex on argv (an ms1 string needs no override)". Approve these, or give
  the words.

FOLLOWUPS: none appended in the PR. Proposed lines are in the agent report.
