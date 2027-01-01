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

## 2026-12-25: the ms batch (pull request 95, merge eeffb873)

Status of every row: approved by the coordinator (Claude Opus 5.6, `claude-opus-5-6`).

| id | where | text | status |
|---|---|---|---|
| B1 | card bits, stderr | `WARNING: the left-over bits at the end of this card are not 0. ms writes 0 there, so another program made this card, or a correction went wrong. Before you use it, compare the wallet (for a preimage, the digest) with a record you trust.` For shares also: shares of two sets were mixed and this secret belongs to neither. JSON `report.leftover_bits_zero` | approved by the coordinator |
| B2 | argv refusal | `These lines leave out options of your command. Give them again: ...`; the passphrase as `--passphrase @env:VAR`, `--template` as `--origin-path` | approved by the coordinator |
| B3 | stdout mode | as ruled; without `--out` the line ends `Take the rights away (chmod 600 FILE).` | approved by the coordinator |
| B4 | derive `--json` | `passphrase_used`: true when a passphrase that is not empty was used | approved by the coordinator |
| B5 | M1 | `WARNING: this phrase is shorter than 20 characters. Even a 20-character phrase falls in about 72 days on one GPU, and a shorter one far sooner; choose it from a generator.` | approved by the coordinator |
| B6 | M2 | `the hashlock phrase is one line, and N more line(s) came after it (not run and not used). Nothing was derived: run this again and give the phrase as one line.` (exit 2) | approved by the coordinator |
| B7 | M3 | `3 shares on stdout, one per line; any 2 of them recover the secret, fewer do not.` / `3 shares are in FILE, one per line; ...` | approved by the coordinator |
| B8 | M4 | `note: --account has no effect without --origin-path: only the master fingerprint is printed, and it is the same for every account and network.` | approved by the coordinator |
| B9 | M5 | `tip: a signet or regtest wallet uses testnet: its keys have the same form and paths` | approved by the coordinator |
| B10 | M6 | `this is a sound codex32 (BIP-93) string of N characters, but not an ms1 card: ms1 cards have other lengths. It may be a BIP-32 master seed, written by another wallet program: ms does not read those, so use that program.` | approved by the coordinator |
| B11 | M7 | `the shares are of two different sets (ids "x" and "y"): combine the shares of one set` | approved by the coordinator |
| B12 | M8 | `word number N is not in the french word list. This card names french, so --language does not change that; if the words are of another language, they are not this card's.` | approved by the coordinator |
| B13 | M9 | `warning: the passphrase on the command line is empty; proceeding with the EMPTY passphrase` | approved by the coordinator |
| B14 | M10 | the text report counts from 1, with `#   Position 1 is the first character after "ms1".`; `position` under `--json` stays from 0 and the help says so | approved by the coordinator |
| B15 | M13 | `--spend-path`, `needs md 0.23.0 or newer.`, and `` WARNING: `keyless` means that no signature is asked for: once that path is open, whoever sees the preimage can take the coins, and a spend shows it to everyone before it confirms. To ask for a key too, write <k>of<n>,KIND=... in place of keyless,KIND=... `` | approved by the coordinator |
| B16 | M14 | example `ms combine --in shares.txt --json \| jq -r .phrase` and a sentence on `"language_defaulted": true` | approved by the coordinator |
| B17 | M26 | `... A card has no b, i or o, and no 1 after "ms1". Look at the plate again: this is probably 8` (o: 0, i: l). The review counts `l` among the letters that never occur; it is in the alphabet | approved by the coordinator |
| B18 | N1 | `` note: share I of N is a single card, not a share: `ms decode` reads it `` | approved by the coordinator |
| B19 | N3, N4, N7 | `One preimage per policy. ...` without "phrase"; `(an ms1 card or share)`; an old `me` does not know the `KIND` records: update `me` and do not reshape the record | approved by the coordinator |
| B20 | newer plate | `note: this card may be sound and come from a newer version of ms: keep it.` A line of its own, before the error: the sentences `ms1 version N is not one this release reads` are shared by all formats (`testdata/version-rule.tsv`, "do not edit") | approved by the coordinator |
| B21 | unknown identifier | `unknown tag "next": this ms reads "entr" and "hash"`; codec: `...: this release reads "entr" and "hash"; a newer one may read it` and `tag "seed" is planned but not read by this release; a newer one may read it` | approved by the coordinator |
| B22 | BIP-93 shares | `these are sound codex32 (BIP-93) shares of N characters, but not of an ms1 set: ms1 shares have other lengths. They may be of a BIP-32 master seed, split by another wallet program: ms does not read those, so use that program.` | approved by the coordinator |
| B23 | bare phrase | `` a bare argument of `ms hashlock` is an ms1 card. If it is a hashlock phrase, your shell's history now holds it, and every user of this machine could read it while ms ran. If other people have accounts here, treat it as seen. A phrase goes on stdin, with --hashlock-phrase-stdin; a file goes after --in. `` | approved by the coordinator |
| B24 | no prefix | `wrong HRP: the string does not begin with "ms1"` | approved by the coordinator |
| B25 | Windows | help: `On Windows the file gets the rights of its folder instead.`; after the write: `note: on Windows, FILE has the rights of its folder, not owner-only ones: keep it in a folder that only you can open.` | approved by the coordinator |
| B26 | origin paths, help | `Taproot multisig in the form of BIP-48 (script_type 3'). BIP-48 does not register 3'; Coldcard and Liana use it too.`; `The own path of ms, mk and md for TAPROOT keys` (WSH alike) | approved by the coordinator |
| R1 | `@env:` on an option that reads no variable | ``error: --phrase reads no environment variable; only --passphrase does. Argument {n} on ARGV (arguments count from 0, and 0 is `ms` itself) begins with `@env:`, and it was not used. Nothing was read and nothing was written.`` (also `--hex`, `--ms1`, `--hashlock-phrase`) | approved by the coordinator |
| R2 | `repair`, `derive`, `hashlock`, left-over bits | the sentence of `decode`, unchanged | approved by the coordinator |
| R3 | `combine`, a single that is no ms1 card | `note: share {i} of {n} is a single string, not a share` | approved by the coordinator |
| R4 | CHANGELOG, ms-cli | the entry on `@env:VAR`, and in the entry on `ms hashlock`: `reads the rest of the paste, so that the shell does not run it. Empty lines after the phrase are no second line.` | approved by the coordinator |

## 2026-12-31: passphrase edge read (pull request 102, merge c169b513)

Status of every row: to review. Source: coordinator/agent-reports/finish-passphrase-group-1231.md, fold-passphrase-review-1231.md (Claude Sonnet 5.6 claude-sonnet-5-6).

| id | where | text | status |
|---|---|---|---|
| PE1231-MS1 | `ms derive`, refusal ending | `give --passphrase-exact, here and every time this passphrase is read.` | to review |
| PE1231-MS2 | CHANGELOG | `The refusal of a passphrase with a space at an end now says that --passphrase-exact is needed every time the passphrase is read: the programs that read it remove such a space without the flag.` | to review |
