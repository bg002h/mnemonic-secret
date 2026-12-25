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
