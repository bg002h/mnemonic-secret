# Wording review: ms

## 2026-12-25: two ms1 strings in one argument, and the argv warning (pull request 93, merge def8e470)

Status of every row: approved by the coordinator (Claude Opus 5.6, `claude-opus-5-6`).

`{n}` is the count; `{in}` is what the other `--in` refusals use (`the --in file`, or the flag with its path). `{from}` is `one argument`, `stdin` or `{in}`.

| id | where | text | status |
|---|---|---|---|
| W1 | combine, argument (after `error: `) | ``one argument holds {n} ms1 strings; give each in its own argument: `ms combine <share> <share>` `` | approved by the coordinator |
| W2 | combine, stdin (after `error: `) | ``one line of stdin holds {n} ms1 strings; put each on its own line: `ms combine -` `` | approved by the coordinator |
| W3 | combine, `--in` (after `error: `) | ``one line of {in} holds {n} ms1 strings; put each on its own line: `ms combine --in FILE` `` | approved by the coordinator |
| W4 | the other six verbs (after `error: `) | ``{from} holds {n} ms1 strings; `ms {verb}` reads one at a time: put one alone in a file and run `ms {verb} --in FILE` (shares of one set are recombined with `ms combine --in FILE`, one per line)`` | approved by the coordinator |
| line-break | before the purge block, for a warned argument with a line break | A line break was typed inside that argument: bash and zsh keep such an entry on more than one history line, and the `sed` in the purge steps removes only the line that names the command. In those steps, in place of the `sed`, open the file "$HISTFILE" in an editor, delete every line of that entry, and save. | approved by the coordinator |

## 2026-12-25: the mends of the ms deep read (pull request 94, merge 3aeed4df)

Status of every row: approved by the coordinator (Claude Opus 5.6, `claude-opus-5-6`).

| id | where | text | status |
|---|---|---|---|
| D1 | argv refusal | ``While a command runs, every user of this machine can read its arguments (`ps`, /proc/$PID/cmdline), and `ms` cannot prevent that. Your shell has ALREADY written the line to its history. If other people have accounts here, treat the secret as seen.`` | approved by the coordinator |
| D2 | CHANGELOG, item 1 | `**An earlier statement here was wrong: other users can read a secret given on the command line.** …` | approved by the coordinator |
| D3 | `inspect`, share with another prefix | reason `wrong-hrp (HRP is not "ms")` (the text `analyze` uses) | approved by the coordinator |
| D4 | `repair`, 9 to 13 `?` in a row | `{n} unreadable characters in a row: this version of ms does not do this repair (it fills up to 8 '?'). The plate may still be recoverable, because BIP-93 codex32 can correct up to 13 unreadable characters in a row: keep it.` | approved by the coordinator |
| D5 | `combine`, wrong share length | `note: share <i> of <n>: <the length sentence repair prints>` | approved by the coordinator |
| D6 | `combine`, leave-out | ``note: the other shares are enough without share 2: leave share 2 out and run `ms combine` again`` (also `shares 1 and 3`, `shares 1, 3 and 4`) | approved by the coordinator |
| D7 | `--passphrase @env:`, bad name | ``--passphrase: invalid env-var name after @env: (it must be capitals, digits and `_`, not beginning with a digit; it is not repeated here)`` | approved by the coordinator |
| D8 | `encode` / `split`, capital | `unknown BIP-39 word: word number {word} has a capital letter (counted from 1; type the words in lower case)` | approved by the coordinator |
| D9 | CHANGELOG, items 2 to 7 | one entry each, `CHANGELOG.md` | approved by the coordinator |
