# Changelog

All notable changes to `ms-codec` and `ms-cli` are documented in this file. Each release entry is prefixed with the crate name (`## ms-codec [0.1.0]`, `## ms-cli [0.1.0]`).

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [SemVer](https://semver.org/spec/v2.0.0.html) with the pre-1.0 convention that the second component (`0.X`) is the breaking-change axis.

## [Unreleased]

## ms-cli [0.29.0] — UNRELEASED

- `ms` uses mnemonic-io-lib 0.2.0. On Windows a file write warns that the program cannot enforce owner-only permissions.
- Encode, split, repair and hashlock refuse --out naming the file read on stdin. Descriptor aliases (including /proc/thread-self/fd/N on Linux) name streams even for descriptors above 2 and need no --replace.

- The text engraving card confirms a successful encode to a new regular file. Stream, --replace, --no-engraving-card and JSON output keep their existing notices.

- Keep environment names out of passphrase messages and invalid characters out of Debug. Identify capital letters, omitted flags and misplaced seed input. Avoid suggesting an exhausted repair or moving a device.

- Use the repair explanation for one long gap in a share during combine.

- Warn when a hashlock phrase read in lowercase is a valid BIP-39 wallet mnemonic. Hash the original bytes as before.

- The K-of-N specification lists the wrong-prefix failure and exit 2 for a rejected inspected share.

- Output help explains private named FIFOs on Unix and the existing-file restriction for split.

- `ms derive` refusal instructions preserve hex input and avoid suggesting two passphrase channels together.

- `ms combine` advises keeping a share with one gap of 9 to 13 unreadable characters. It does not change which shares can be repaired.

- An ms1 string in the same argument as seed words no longer suppresses the ordinary phrase refusal. The explicit override still works.

- `ms hashlock` warns on stderr if the supplied phrase also passes the BIP-39 word and checksum checks. The hash input is unchanged.

- **An earlier statement here was wrong: other users can read a secret given on the command line.** The entry for ms-cli 0.4.1 says that another user can no longer harvest such a secret from `/proc/$PID/cmdline`, and the refusal (exit 8) said that `/proc/$PID/` is closed to other users. That is not so. While a command runs, every user of the machine can read its arguments (`ps`, `/proc/$PID/cmdline`), and `ms` cannot prevent it. What 0.4.1 added does close other files of `/proc/$PID/` (such as `environ` and `mem`) to other users and turns core dumps off on Linux. If you gave `ms` a secret on the command line of a machine where other people have accounts, treat it as seen. The refusal now says so.
- **`ms inspect` refuses a share with another prefix** (reason `wrong-hrp`, exit 2), as `combine`, `decode` and `repair` do. It said "OK: K-of-N share (would combine: needs 2 shares)", exit 0.
- **`ms repair` no longer calls 9 to 13 unreadable characters in a row "uncorrectable".** It says that this version does not do that repair (it fills up to 8 `?`), that the plate may still be recoverable, since the BIP-93 code corrects up to 13 in a row, and to keep it. Exit code and JSON kind are unchanged; no new repair is made.
- **`ms combine` names a wrong share length**, in the words `ms repair` prints. For a share with a character missing or extra it said the share had "more errors than `ms repair` can correct".
- **`ms combine` says which shares to leave out** when those it has no note on are enough without them: `note: the other shares are enough without share 2: leave share 2 out and run `ms combine` again`. It says nothing when it cannot tell that the others are of one set (K shares of two sets with one id can combine to a wrong secret). It never leaves a share out itself; the exit code is unchanged.
- **`--passphrase @env:…` no longer prints a rejected name back** (a passphrase typed there by mistake reached the terminal or a log). The refusal states the rule for a name instead: capitals, digits and `_`, not beginning with a digit. Exit 64, as before.
- **`ms encode` and `ms split` name a capital in a phrase word** (a phone keyboard adds one) instead of asking about `--language`: "word number 1 has a capital letter … type the words in lower case". The phrase is refused as before.
- **Two ms1 strings in one argument or one line are refused as that** (exit 2, as before). `ms combine` used to join them and say that a share held a character outside the codex32 alphabet, or had a bad length. It now says that one argument (or one line of stdin or of the `--in` file) holds more than one ms1 string, and how to give them. `decode`, `inspect`, `verify`, `derive`, `hashlock` and `repair`, which read one string and join its lines, say so too. Nothing is taken apart, and no part of a string is shown. A damaged string with a stray `ms1` in it keeps its old message: a second string is counted only when each is at least 48 characters. Under `--json` the error kind is `BadInput`.
- **An argument that holds ms1 strings is warned about.** Two strings in one argument (joined by a space, a comma, a line break, other text or nothing), or one string among other text, passed with no "secret on argv" warning and no word about the shell's history. They now get both, as a single string does, and `repair --ms1` takes such a value as it takes a single string instead of refusing it (exit 8). When the argument holds a line break, one line more says that bash and zsh keep the command on more than one line, and to delete every one of them.
- **`ms decode`, `ms inspect`, `ms verify`, `ms repair`, `ms derive`, `ms hashlock` and `ms combine` say when the left-over bits of a card are not 0** (see "The format" below), on stderr. The card is read as before, and stdout and the exit code are the same. `ms inspect --json` has a new field `report.leftover_bits_zero` for a card that would decode.
- **`ms inspect` and `ms combine` name the prefix of a card of another kind.** For an `md1` or `mk1` card they say `wrong HRP: got "md", expected "ms"`, as `ms repair` does. They said that its checksum was invalid and sent the holder to `ms repair`.
- **`ms hashlock` names a space nobody can see.** For a typed phrase with a space at an end, or two in a row, it prints a warning (under `--json --no-engraving-card` it is a second entry of `warnings`). Every byte of the phrase still counts, and the digest is the same as before.
- **`ms derive` says when a BIP-39 passphrase was used**, and to compare `master_fingerprint` with the recorded one, because a mistyped passphrase gives another valid wallet. `--json` has a new field `passphrase_used` (true or false; false for an empty one). No key changes.
- **The refusal of a secret on the command line names the options that its ways out leave out** (`--kind`, `--origin-path`, `--passphrase @env:VAR` and others), so that the line it prints, run with them, gives what was asked for.
- **For `--passphrase @env:VAR`, that refusal and `ms derive --help` say how to fill the variable**, so that the passphrase does not get into the shell's history: `IFS= read -rs VAR && export VAR` in bash and zsh, `read -s -x VAR` in fish, and on Windows a line for PowerShell (Git Bash can change a value that begins with `/`).
- **A secret written to a file that others have rights to is warned about.** When stdout is a regular file with any permission for group or others, every verb that prints a secret there says so with the mode it finds: `WARNING: stdout is a file of mode 0644 …`. The output is written and the exit code is the same; `ms` does not change the file's mode.
- **The same for the card of `ms hashlock`, which goes to stderr.** When stderr is a regular file with any permission for group or others and the card carries the secret, `ms` says so in that file: `WARNING: stderr is a file of mode 0644 …`. The exit code and stdout are the same.
- **JSON: every object has `schema_version`**, now also those of `ms hashlock` and of a decoded or recombined preimage.
- **`ms derive`** answers an unknown `--network` with the values it takes and the one that signet and regtest wallets use (`testnet`), and suggests no other network. It says when `--account` or `--network` has no effect because `--origin-path` is missing, and when a passphrase on the command line is empty.
- **`ms split`** says how many shares there are, where they are and how many recover the secret, in place of the labels `share 1 of 3:` after the shares.
- **`ms combine`** says so when shares are of two different sets, and sends a single card to `ms decode`. The JSON example in its help prints the phrase of an English seed too.
- **`ms repair`** counts the place of a corrected character from 1, the first one after `ms1`, and says so. `position` in `--json` still counts from 0; the help says that.
- **`ms hashlock`** refuses a phrase of more than one line at the prompt, as it does from a file, and reads the rest of the paste, so that the shell does not run it. Empty lines after the phrase are no second line. The card says what a `keyless` path means, and its `for md compose:` line uses `--spend-path` (md 0.23.0 or newer). The card of `--random` speaks of no phrase.
- **A sound BIP-93 seed card of another wallet program** is named as that; `ms` does not read it. It was called a wrong length, and `ms repair` said that a character was extra or missing.
- **A letter that no card has** (b, i, o, or 1 after `ms1`) is answered with the one that is probably meant.
- **`ms verify --phrase`** names the language that the card carries when a word is not in its list.
- Help texts and messages name no inner documents.
- **A card of a later version is to be kept.** When the checksum holds and `ms` does not know the version, kind, word list or identifier, it adds: `note: this card may be sound and come from a newer version of ms: keep it.`
- **A hashlock phrase as a bare argument** of `ms hashlock` is still refused, and `ms` now says that the shell history holds it and where a phrase goes.
- **A string without a `1` has no prefix**, so none is shown: `ms repair` printed the first four letters of a seed phrase. The line is `wrong HRP: the string does not begin with "ms1"`.
- **`--out` on Windows**: the help and a note after the write say that the file gets the rights of its folder.
- On macOS core dumps are off while `ms` runs, as on Linux and the BSDs.
- Before it ends, `ms` zeroes the stack its calls used, where copies of the entropy, a hashlock phrase or a preimage could stay.
- **`@env:VAR` on an option that reads no variable is refused as that** (exit 64, was 8): `--phrase`, `--hex`, `--ms1` and `--hashlock-phrase`. The refusal said that a secret stood on the command line. With `--allow-argv-secret`, `ms hashlock --hashlock-phrase @env:VAR` hashed the text `@env:VAR` itself and gave a record of that; a record made so has this text as its phrase. Only `--passphrase` reads a variable.
- **BIP-93 shares of a master seed** of another wallet program are named as that by `ms combine`; it spoke of "ms1 version 26". `ms inspect` names a BIP-93 seed card beside its report.
- The refusal of a passphrase with a space at an end now says that `--passphrase-exact` is needed every time the passphrase is read: the programs that read it remove such a space without the flag.
- **What `ms` prints about a secret typed on the command line**: how to take the command out of the shell's history by hand. The old steps left a copy behind on some systems, and the text no longer claims that the secret is gone. On macOS the new steps also reach the main history file and the copies that Terminal keeps for each window.

### The format

- [`design/SPEC_ms1_format.md`](design/SPEC_ms1_format.md) is the one text of the format, with a small reader and example plates. The older `design/SPEC_ms_*.md` files are history.
- **A writer must write 0 in the left-over bits**: the 1 to 4 bits after the last whole byte of the content, in a single and in the secret of a share set. `ms` has always written 0. A reader still reads every other value, and says so. For the secret of a set they also show most mixtures of two sets with one identifier.
- Both READMEs say that a program made for BIP-93 master seeds before August 2026 reads an ms1 plate as another wallet, without an error.

## ms-codec [0.12.2] — UNRELEASED

- New: `leftover_bits(&str)`, `InspectReport::leftover_bits` and `combine_shares_with_leftover_bits`. No card, share set or existing result changes.

## ms-codec [0.12.1] — 2026-12-24

Corpus `crates/ms-codec/tests/vectors/v0.1.json` is unchanged, SHA-256 `6348e00e800f605bb9739b17a27b112620b07abffe008616b0670fe48912d455`. No wire-format change.

- `correct_checksum` returns `Ok` only for a string of a card length (`decode::ALL_CARD_LENGTHS`); a valid codeword of another length is now `Err(Error::NoCardLength)`. `decode_with_correction` answers as before. `correct_codeword` is the same correction without the length rule.
- `decode::ALL_CARD_LENGTHS` is public. `UnexpectedStringLength` from `decode` carries it as `allowed`, and displays "outside allowed lengths" (was "outside v0.1 set").

## ms-codec [0.12.0] — 2026-12-23

### Changed (breaking, public API)

- **The first content byte is `version:5, kind:3`** (one version rule for the whole card family). Every `ms1` card and share set made by an earlier release is version 0: keep it. This release reads it as before, and writes cards byte for byte as before. A card with the id `entr` or `hash` whose version or kind this release does not read is refused by name by `decode`, at any codex32 length (48 to 93, or 125 to 127 characters): `ms1 version <N> is not one this release reads (it reads 0)`, `ms1 kind <K> is not one this release reads (it reads 0, 2, 3)`.
- `Error::ReservedPrefixViolation` is replaced by `Error::UnknownVersion { got }` (`got` is the version number) and `Error::UnknownKind { got }` (`got` is the kind number); neither carries the whole byte. A string of a card length with another id is refused for its id (`UnknownTag`, `ReservedTagNotEmittedInV01`) before its content is read.

## ms-cli [0.28.0] — 2026-12-24

### Changed

- **Every spelling of standard output given to `--out` is standard output** (`/dev/stdout`, `/dev/fd/1`, `/proc/self/fd/1` and links to them), whatever kind of file it is: the stdout advisory is printed, as for `--out -`, and no `replaced` line. `--out /dev/tty` now warns that the secret stays on the screen and in the scrollback.
- **`ms verify --in /dev/stdin --phrase -` is refused (exit 64)**, as `--in - --phrase -` is: both would read standard input. It was exit 2.
- **`ms inspect` does not print a payload this release does not read** (unknown tag or kind): it gives the length in bytes. In `--json` such an object has `payload_length` and no `payload_bytes_hex`.
- **`ms verify` of an entropy card with `--phrase` and `--language` other than english** says that only the entropy was compared, since the card records no language. The exit code is unchanged.
- A usage error on a numeric option no longer offers the `--flag=VALUE` tip; a leading-dash value that clap reports as missing now gets it; a lone `-` in the verb position gets no tip.
- The ms1 and hex reader names a second leading byte-order mark in a note (the phrase reader does not); `ms combine` says when a share holds a character outside the codex32 alphabet, and says nothing about the checksum of a share whose only fault is its length; the `hashlock --json` phrase-record notice names the JSON field.
- The `--replace` help says the old contents stay under any other name (hard link) the file has; the exit-status help lines name `--out` naming the `--in` file.

### Fixed

- The preimage written by `decode --out`, and the strings of `hashlock --json`, are wiped from memory after use.

### Also

- When `encode`, `repair` or `hashlock` replaces a regular file by renaming a temporary file over it, other hard links still refer to the old contents.
- A wrong-length error lists every card length, in the message ("not in allowed lengths [...]") and in the JSON `details.allowed`.
- On a terminal the stdout advisory now ends "(to save it instead, use --out with a new file name)"; `split` to stdout also warns not to mix shares from different runs.
- The stdin hint, the `--language` with `--hex` remedy, the `--emit-record` and `--method sha256` advice, the refusal of an existing stream and several help texts are reworded.

## ms-cli [0.27.0] — 2026-12-24

### Changed

- **`ms derive` refuses a passphrase that begins or ends with a space, a tab or a byte-order mark** (exit 8, the sentence `mnemonic convert` prints), on every way in. **Scripts:** if such characters are part of the passphrase, add `--passphrase-exact`; the keys are then as before.

### Fixed

- **`ms hashlock --out /dev/stdout` (or `/dev/stderr`, `/dev/fd/N`, a link to one) no longer says on its card that the preimage is somewhere else.** It says which stream received it, and no longer names a file to read it back from. What is written, and where, is unchanged.

### Added

- **`ms hashlock --random-phrase` generates a phrase**: 11 BIP-39 English words (121 bits) from the system's random source, shown once, on the card, which also says how to check a copy (the words have no checksum). Like `--random` it needs `--out FILE` for the preimage, in text mode too (exit 64 without it), and it never overwrites a file.
- **`ms hashlock` warns about a typed phrase**: a phrase people make up can be guessed by anyone who prepares for it (no salt goes into the derivation), and names the command that generates one, with your `--kind`. `--json` carries the same sentence in `warnings`. The derivation and every digest are as before.

## ms-cli [0.26.1] — 2026-12-24

### Fixed

- **An unknown BIP-39 word is now counted from 1.** The refusal named the first word "position 0", so a holder checked the word before the wrong one. It now reads `unknown BIP-39 word: word number <N> is not in the selected wordlist (counted from 1; did you pick the right --language?)`. The exit code stays 2, and the word itself is still not printed.

## ms-cli [0.26.0] — 2026-12-23

### Changed

- **Your `ms1` cards and shares stay good.** This release reads those made by earlier releases and writes single cards byte for byte as before. Do not discard or cut them again.
- **A card of an unread version or kind** (id `entr` or `hash`): `decode`, `verify`, `derive` and `hashlock` refuse it with the codec's sentence, exit 2; `inspect` gives the sentence as a reason, exit 2; `combine` refuses a share set that recovers such a secret with the same sentence. `repair` refuses an undamaged one the same way; for a damaged one it prints the report and the corrected string, then `repair: corrected, but <sentence>`, exit 22, and does not write `--out`. At a length `repair` does not accept (for instance 125 or 127 characters) it reports the length instead.
- **Scripts: the JSON error kind `ReservedPrefixViolation` is gone.** It is now `UnknownVersion` or `UnknownKind` (in the error object, where `details.got` is the version or kind number and no longer the whole byte, and in `repair --json`'s `not_a_card`), with the new message. For such a card `repair` prints the `corrected, but` line in place of the two lines `correction UNVERIFIED` and `the corrected string is NOT an ms1 card this version decodes`.
- **`--out /dev/null` is now written** (it was exit 32, "Operation not permitted"): ms-cli takes `mnemonic-io-lib` 0.1.7, which writes into a character device instead of changing its mode. The command then exits as it would after writing a file. `split` and `hashlock --random` still refuse it as an existing file (exit 8), except that `split` with stdout itself on `/dev/null` now writes and exits 0 (it was exit 32).
- **`--out` naming a FIFO with group or other mode bits is refused** (exit 32, `a FIFO other users could have opened (mode 644): use a new FIFO made with mkfifo -m 600`), by `mnemonic-io-lib` 0.1.7. 0.25.0 wrote into your own FIFO of any mode, and a plain `mkfifo` under umask 022 makes mode 644. The refusal appears once a reader has the FIFO open; with no reader, ms blocks in open first. `--out /dev/stdout` on such a FIFO is not refused.
- **`--out /dev/stdout`, or `/dev/fd/N` that is a dup of stdout, with stdout on a regular file now prints the secret-on-stdout advisory** (0.25.0 printed none), and so does `--out /dev/stdout` with stdout on `/dev/null` (it was exit 32): ms names stdout by its spelling, not by the path's stat. Only `encode` and `split` write into such a stdout; `decode`, `repair`, `combine` and `hashlock` still refuse a regular file there (exit 8). **`split` now writes the shares there and exits 0**; 0.25.0 refused it (exit 8). A standard stream closed at exec and named by `--out` exits 32.

## ms-codec [0.11.0] — 2026-12-14
- Added `NoCardLength` for unsupported card lengths. `TooManyErrors` now explains the separate limits for substitutions and known missing positions. Mixed-case strings are rejected before correction. `encode_shares` reports `RandomnessUnavailable` when the operating system cannot supply randomness.

Daybreak ms-1 (MS-04, MS-05, MS-12, MS-13, MS-16; `design/SPEC_daybreak_ms1.md`). MINOR for the pre-1.0 convention: the Rust API changes.

### Changed (breaking, public API)

- **`Payload` wipes on drop and redacts `Debug`** (MS-04, MS-05). `Payload` derives `ZeroizeOnDrop`; its `Debug` prints `Payload { kind: <Entr|Mnem|Preimage>, bytes: "[REDACTED]" }` and codex32 `Parts` prints its threshold and `data: "[REDACTED]"`. A by-value `match` that moves a field out of a `Payload` no longer compiles (E0509): match on `&payload`, or take ownership with the new `Payload::into_entropy(self) -> Option<(Zeroizing<Vec<u8>>, Option<u8>)>` (`Some((bytes, None))` for Entr, `Some((bytes, Some(language_byte)))` for Mnem, `None` for Preimage) or `Payload::into_preimage(self) -> Option<Zeroizing<[u8; 32]>>`.
- **`combine_shares` checks the HRP** (MS-12). A share set whose HRP is not `ms` fails with `WrongHrp` before interpolation; it used to be recovered.
- **No panic on a long HRP with a short data part** (MS-13). `Parts` parsing returns a typed `InvalidLength` error (it panicked, exit 101 in `ms inspect` and `ms combine`), and the share-index read returns its error instead of unwrapping.
- **`?` erasures** (MS-16, ms-cli `repair`): `correct_checksum` and `decode_with_correction` accept one to eight `?` markers after the separator, at the original length; a filled result is an unverified candidate.

## ms-cli [0.25.0] — 2026-12-14
- The JSON error kind `NoCardLength` distinguishes unsupported lengths from uncorrectable strings.

Daybreak ms-1 (MS-01..MS-18; `design/SPEC_daybreak_ms1.md`).

### Breaking changes for callers

- **`--out FILE --json` prints public fields only** (encode, split, repair, hashlock, and the new decode and combine `--out`): the secret goes to FILE and the JSON on stdout no longer carries it. `--also-print-secret` does not exist.
- **`repair --out FILE` text prints nothing on stdout**; stderr carries `repair: wrote the private file. Corrected symbols: <n>`.
- **An existing `--out FILE` is refused (exit 8) unless `--replace`** (encode, repair, non-random hashlock, decode, combine). `split` and `hashlock --random` keep refusing; `hashlock --random --replace` is a usage error (exit 64). A stream, a directory, a socket and a symlink loop behave as before.
- **New options:** `--replace` on encode, repair, hashlock, decode and combine; `--out` on decode and combine (the gui schema total goes from 70 to 77).
- **Printed texts changed:** the secret-on-stdout advisory, the exit-status strings, the repair UNVERIFIED lines, the passphrase note on split and combine, the derive hint, the uncorrectable text and the refusal texts.
- **`combine --json` phrase output carries `language_defaulted`** between `language` and `word_count`.
- **`verify` of a Mnem card prints `OK: valid mnem (<lang>) (...)`** instead of `OK: valid v0.1 entr (...)`.
- **`repair` of a string with `?` exits 20** (a candidate) instead of 2; **mixed case exits 2** instead of being corrected.
- **`combine` of a non-`ms` HRP set exits 2** (`wrong HRP`) instead of recovering.
- **Panics are errors:** `inspect` of a long HRP exits 2; an `ms split` RNG failure exits 32.
- **`hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --json --out FILE` exits 64** with the DP2 refusal; it used to put `phrase_record` in the stdout JSON.
- Requires ms-codec 0.11.0.

### Changed

- **A seed typed at a terminal is shown** (Brian 2026-12-09: a user must be able to see a seed they type). An ms1 string, phrase, hex string or shares read from stdin, an `--in` path that is a terminal (`/dev/tty`, `/dev/stdin`), and the hashlock phrase (`--hashlock-phrase-stdin`, `--hashlock-phrase -`) no longer turn the terminal's echo off. The stdin hint keeps its words and drops ` (typing is hidden)`; the echo-cannot-be-turned-off warning no longer precedes these reads. The passphrase prompt is unchanged: it still hides what is typed.
- **Usage and file errors no longer print argument text** (MSE-W1..W3). A usage error names the argument's position, not its text; a file error names the file by its flag. Exit codes are unchanged.

### Fixed

- **The stdio contract (§6j J3, J4, J6, J8, J10).** `--out -` writes to stdout (it used to create a file named `-`); with `--json` it is refused (exit 64), and `hashlock --random` refuses it. An `--out` that is the `--in` file is refused (exit 8). Replacing an existing `--out` file prints `ms: replaced <path>`. One leading UTF-8 BOM is ignored in an ms1, phrase, hex or share input; stdin that held several lines says they were joined. A stdin read at a terminal prints one line saying what it reads and how to end it. A value beginning with `-` after an option that takes a value gets the `--flag=VALUE` remedy (`or ./VALUE` where the value is a path).
- **`--in -` reads stdin** on every verb that takes `--in` (§6j J1). It used to open a file named `-` and exit 32. A file named `-` is `--in ./-`. `ms derive --in - --passphrase-stdin` and `ms verify --in - --phrase -` are refused as two readers on one stdin (exit 64), as the positional `-` already is.

## ms-codec [0.10.3] — 2026-12-07

### Security
- **`codex32::Error`'s `Debug` no longer prints the input string of `InvalidChecksum` or the strings of `MismatchedHrp`/`MismatchedId`** (each shows `[REDACTED; N chars]`); other variants unchanged (ms-codex32-error-debug-full-string).
- **`encode_shares` draws every character of a random defining share uniformly** (cc1205 ms#1; BIP-93 "Choose
  the next ceil(bitlength / 5) characters uniformly at random"). It drew random bytes and zero-padded the last
  character, so for every secret whose bit length is not a multiple of 5 a distributed share's last character
  carried information about the secret's last bits (measured: one interpolated share of a 2-of-3 split of 16
  bytes of entropy revealed the last entropy bit). Shares made before this release still combine.

## ms-cli [0.24.0] — 2026-12-07

### Changed
- **The discarded-input note shows none of the discarded text** (cc1205 ms#2; pp-s2-4, as in mnemonic-toolkit):
  one line, `note: discarded N line(s) typed after the passphrase (not run, not used; not shown)`. The F-687d
  masked preview is gone; `vectors/drain_preview.json` is byte-identical with the toolkit's again.

### Fixed
- **`ms hashlock --random --out FILE` and `ms split --out FILE` sync FILE and its directory before they report
  success** (cc1205 ms#3). The digest, the shares and the labels print only after both syncs; a failed sync
  removes FILE and exits 32 with `ms: cannot write the output: FILE: <error>. Nothing was written.`
- **`ms split` uses the fixed ms-codec `encode_shares`** (cc1205 ms#1; see ms-codec 0.10.3).

### Security
- **An unquoted BIP-39 phrase on argv (12 or more consecutive wordlist words) is refused (exit 8) by position range; under --allow-argv-secret it is one positional, as a quoted phrase is** (ms-unquoted-phrase-argv).
- **A flag-shaped `--passphrase` value is named by its position in the usage error, never shown** (ms-argv-flaglike-passphrase-echo).
- **A phrase- or hex-shaped `--in`/`--out` value under --allow-argv-secret is named `the --in value (argument N, L characters)` in read/write errors, not echoed** (fixdoc-bh-ms-argv-r8-echo). A phrase-shaped `--out` is still used as the file name (review-ms-argv-r1-out-material-name, accepted).
- **bip39 is built with its `zeroize` feature** (cc1205 ms low-5): a dropped `bip39::Mnemonic` scrubs its word
  indices.

## ms-cli [0.23.0] — 2026-12-02

### Changed
- **`ms hashlock --hashlock-phrase -` reads the phrase from stdin** (Brian 2026-12-01, ms-3), byte-identical to
  `--hashlock-phrase-stdin`, which stays. It was refused (exit 64). The argv guard now reads `--hashlock-phrase`
  exactly as it reads `--passphrase`. `--hashlock-phrase ' -'` (a `-` with a leading space) is a phrase on
  argv: refused without `--allow-argv-secret` (exit 8), admitted verbatim with it; it used to derive from the
  literal two bytes at exit 0 without the allow flag. `--hashlock-phrase '- '` and `--hashlock-phrase $'-\n'`
  are refused without the allow flag (exit 8) and, with it, are a flag and not a value (exit 64), as
  `--passphrase '- '` is.
- **A terminal that refuses echo-off now says so before the read** (Brian 2026-12-01, hashlock-echo-bool-ignored).
  At the three secret read sites (a stdin read, `--in FILE` including `/dev/stdin`, `ms hashlock --hashlock-phrase-stdin`),
  when the terminal's echo cannot be turned off, stderr gets one line before the read and the read goes on with
  echo on: `warning: the terminal's echo cannot be turned off here: what you type will be shown as it is typed`.
  Before, the read went on visible without a word. On a build without unix termios (the Windows binary) the line
  prints at every terminal read of the two stdin sites (a stdin read; `ms hashlock --hashlock-phrase-stdin` or
  `--hashlock-phrase -`); `--in FILE` there turns no echo off and prints no line.
- **`--in /dev/tty` (and `/dev/pts/N`) turns echo off** on that handle for the read, restored when the read
  ends. It echoed a typed secret before (`in-dev-tty-echoes`). A signal while echo is off restores the mode of
  that same handle.

### Security
- Every block ms-cli's Rust code frees is zeroed first (a `ZeroFree` global allocator), so freed copies of secrets
  (clap's argument strings, plain `String`s) no longer stay in freed memory.
- mlock pins are counted per page: a page stays locked until its last live pin drops, where the first drop used to
  unlock it under a pin still held (`ms-mlock-unpin-not-refcounted`).

## ms-codec [0.10.2] — 2026-11-30

### Added
- **`correct_checksum(s) -> Result<(String, Vec<CorrectionDetail>)>`** (bug hunt 2026-11-25 ms#1): the BCH
  correction step of `decode_with_correction` on its own, returning the corrected lowercase string without
  decoding a payload, so one share of a K-of-N set (which `decode` refuses by design) can be corrected.
  Additive; `decode_with_correction` now calls it and behaves exactly as before. No wire-format change.

### Fixed
- **`codex32::Codex32String::from_unchecksummed_string` returns a readable card.** It used to append the raw
  checksum residue instead of the checksum, always in lower case, so the string it returned was refused by
  `from_string` (bh-ms-I2). It now appends the checksum in the input's case, and refuses with
  `InvalidLength` a completed string of a length `from_string` would refuse. No ms-cli command used it.
- **`codex32::Codex32String::from_seed` is documented as an unchecked builder** (bh-ms-I3): it does not
  check the share index against a zero threshold, nor the finished length. Its behaviour is unchanged.
- **The README no longer promises `TooManyErrors` beyond t=4** (bh-ms-I8): a correction there can land on a
  different valid string, so every corrected result is an unverified candidate.
- **`Error::IsShareNotSingleString`'s `Display` for index `s`** says the string is the
  secret itself and that `ms combine` does not take it, instead of directing to `ms combine`. Text only; no API
  change (bh-ms-R11).

## ms-cli [0.22.0] — 2026-11-30

### Changed (breaking: exit codes)
- **`ms` exits with the constellation's codes** (`SPEC_constellation_exit_codes.md`, mnemonic-engrave, revision 5, all decisions as recommended). 1 to 63 are sums of 1 NO, 2 INVALID, 4 UNVERIFIED, 8 REFUSED, 16 REPAIRED, 32 IO; 64 is a bad command line, 101 an internal error. The root `--help` ends with the legend, and the JSON envelope's `exit_code` is the same bit sum. What moves:
  - **2** (was 1 or 3): a bad checksum or length, a bad BIP-39 phrase or hex, empty input, a reserved (future) tag, a Mnem card whose wordlist-language byte is not 0-9 (`FormatViolation`, kind `MnemUnknownLanguage`; it was 1, "unhandled ms_codec::Error variant"). `ms verify` on a future format no longer prints `OK: valid future format` beside a failing code; the error line names the tag on stderr.
  - **`ms inspect` of a string that would not decode, or a share that would not combine, prints its whole report and exits 2** (was 0).
  - **1** (was 4): `ms verify --phrase` mismatch.
  - **20** (was 4): `ms repair` applied a correction (16 corrected + 4 verify before use). **22**: a correction whose result is not a card ms decodes — printed with the warning, `--out` not written (was 2 with nothing printed); `repair --json` then adds `"not_a_card": {"kind", "message"}` after `verdict` (the field is absent at 0 and 20). A K-of-N share plate (threshold 2-9, index not `s`) is a valid string for `repair`: clean it is echoed at 0, corrected it is printed and filed at 20, a stderr line names it a share, and `--json` adds `"share": {"threshold", "index"}` (was 2 with nothing printed; 22 only in unreleased builds).
  - **8** (was 1 or 64): a secret on argv, `--out` that is stdout or that exists, a digest-shaped hashlock phrase.
  - **32** (was 1): a missing or unreadable `--in`, an unwritable `--out` or `gen-man --out`, an unset `@env:` variable, no OS randomness, and a stdout write error or closed stdout, which now ADDS 32 to the verb's code instead of replacing it (a lost repair report is 52).
  - **64** (was 1): two readers on one stdin, `--in` beside an argument, `split` K or N out of range, an invalid `@env:` name, `derive --phrase-stdin`, `derive --account` of 2147483648 or more (was 1, after the secret was read; clap now refuses it). Each is judged from the command line before any input is read or any refusal runs: an invalid `@env:` name no longer waits for the ms1 to decode, and `hashlock` counts its sources before checking `--out` against stdout.
  - **101** (was 1): an internal serializer or BIP-32 derivation failure. Every `ms_codec::Error` variant has its class; a test reads ms-codec's `Error` enum and fails on a variant without one, so the 101 fallback is for a variant added to a newer ms-codec than this build was tested with.
  - JSON `kind`: the new refusal, I/O and internal errors carry `Refused`, `Io` and `Internal`; an existing `--out` was `Usage`.
  - Each verb's `-h` and `--help` end with one `Exit status:` line naming the codes that verb returns.
  - Empty input (stdin, `--in`, or an empty argument) says `the input is empty (<where>)` instead of a length or HRP error; exit 2 as above.

### Changed
- **An ms1 string or share on the command line is accepted with a warning, no longer refused** (Brian, 2026-11-29). It is used as given, with the verb's normal output and exit code; stderr says which argument it was and how long, never its value, names the private channel and prints the history purge block. An ms1-shaped `--in` or `--out` value is used as the path, and ms names it by position and length in its messages instead of echoing it. `--allow-argv-secret` is no longer needed for it. Phrases, hex, passphrases and hashlock phrases on the command line are still refused (8).

### Fixed
- **A closed stdout (`ms vectors >&-`) no longer exits 0 with the output lost.** std's runtime silently reopens a closed fd 0, 1 or 2 on `/dev/null` before `main`, so a write to it "succeeded". `ms` now notes a closed fd 1 before that, plugs each closed standard fd itself (so a file `ms` opens later, such as an `--out` file, cannot become stdout), and a verb that writes to stdout (and `--help`/`--version`) prints `ms: cannot write the output: Bad file descriptor (os error 9)` and exits 1, as for a read-only stdout (32 since the exit-code change above). A verb whose output went to `--out` and that writes nothing to stdout is unaffected (exit-code survey 2026-11-26, Defect 1). The probe is built for Linux, Android, macOS, FreeBSD, NetBSD, OpenBSD and DragonFly (tested on Linux only); on Windows and any other Unix (illumos, Solaris, AIX, Haiku) a closed stdout still exits 0 with the output lost.
- **`ms repair` corrects a damaged K-of-N share** (bug hunt 2026-11-25 ms#1). It used to refuse any share
  (exit 2, "use `ms combine`"), while `ms combine` failed the whole set with a checksum error naming no share: a
  loop. A share with correctable errors is now printed corrected, exit 20 (16 repaired + 4 verify before use), `verdict: "candidate"`, with
  `repair: correction UNVERIFIED — a corrected K-of-N share cannot be self-verified; recombine it ... and confirm
  the recovered seed's address/xpub against a known-good copy before use`. A share that needs no correction is
  echoed unchanged, exit 0 (the exit-code spec's final review I-2 overrides the first refusal). `ms combine` adds one stderr note per share that fails its checksum
  (`note: share I of N does not pass its checksum; ms repair --in FILE ...`); its error and exit code are
  unchanged.
- **`ms derive` warns when the passphrase holds a line break or other control character** (bug hunt
  2026-11-25 ms#3). After the shared strip-one-trailing-newline rule, a passphrase file with an extra blank line
  (or two lines) derived from a passphrase containing `\n` at exit 0 with no word. It now prints one stderr line,
  `warning: --passphrase from <origin> contains a line break or other control character ...`, naming the channel
  and never the value. The passphrase VALUE is unchanged (it is the wallet); the shared vectors still hold.
- **`ms encode` / `ms split` refuse a non-English `--language` with `--hex`** (bug hunt 2026-11-25 ms#2). `--hex`
  mints a card that carries no wordlist language, so `--hex - --language japanese` used to exit 0 with the flag
  silently dropped, and the backup restored by default to the English wallet (a different seed; `ms derive`
  honours the same pair). The pair is now refused before anything is read (exit 64, `Usage`), naming the phrase
  channel (`ms encode --phrase - --language <lang>` or `--in FILE`) that keeps the language on the card.
  `--hex` alone and `--hex --language english` mint exactly the same card as before; no card changes. The
  `--language` help no longer says "Ignored under --hex".
- **`ms combine` marks an Entr share set's `english` as a default** (ms#2): text output prints
  `language: english (N words, default — verify against your records)` and a stderr note naming
  `--to ms1` then `ms decode --language <lang>`, as `ms decode` does for an Entr card. `--json` is unchanged.
- **`ms verify` no longer prints `OK:` for a card it cannot read.** A card with a reserved tag (`seed`, `xprv`, `prvk`: planned, not yet supported) printed `OK: valid future format (v0.2+, tag seed)` on stdout and exited 3. Like `decode`, `derive`, `hashlock` and `repair`, it now prints nothing on stdout and one line on stderr, `error: tag "seed" is planned but not yet supported by this ms; only its checksum was checked, not the secret it holds`; exit 2 under the exit-code change above (was 3). The same wording replaces "reserved-not-emitted in v0.1; deferred to v0.2+" in every verb's refusal and in `inspect`'s reason text. `--json` output is unchanged except for the message.
- **A failed `--out` write no longer destroys the existing file** (bh-ms-I13). `encode`, `repair` and `hashlock` write a temporary file beside FILE and rename it over FILE (mnemonic-io-lib 0.1.3), so a full disk or quota leaves the old file byte-identical; FILE's directory (its target's, for a symlink) must now be writable. `split` and `hashlock --random` remove the partial file they created, so a retry works. The error is now `ms: cannot write the output: <FILE>: <error>`, followed by `. <FILE> is unchanged.` or `. Nothing was written.` when that is so (was `error: failed to write --out <FILE>: <error>`; exit 1 as before).
- **`--out` and standard output can no longer be one file** (bh-ms-I1). `ms encode --json --out F > F`, `ms hashlock --out P > P` and `ms repair --out C > C` (or a link to the file) exited 0 with the report where the card was promised; they are now refused before anything is read (exit 64; 8 since the exit-code change above). `ms hashlock --random --json --out R >> R` and `ms split --json --out SH >> SH` no longer append an error object to the file they refused to overwrite.
- **`ms encode --out F 2> F` keeps the card in F.** The engraving card on stderr no longer overwrites it.
- **`ms inspect` no longer says a share of an impossible length would combine.** A share whose string length is not one an ms1 secret can have (50, 51, 56, 58, 62, 64, 69, 70, 75 or 77 characters) now prints `FAIL: would NOT combine` with reason `unexpected-string-length` (`--json`: `would_decode` and `would_combine` false), exit 0 as before; `ms combine` refuses such a set (bh-ms-I12).
- **`ms hashlock --emit-record --no-engraving-card` is refused in text mode** (exit 64, bh-ms-I4). It exited 0
  with the `phrase:` record on neither stream while the stderr notice said THIS RECORD CARRIES THE PHRASE. The
  refusal names `--json` (the record in `phrase_record`) and the card; nothing is read or written before it.
- **Printed docs that installed a stale `ms` or failed as printed** (bh-ms-I7, I8, I10, I11). The README
  install line now names the release tag (`cargo install --locked --git ... --tag ms-cli-v<ver> ms-cli`; the
  crates.io copy is 0.14.0). The `ms repair` README gives exit 4 (VERIFY-ME candidate; 20 since the exit-code change above), not 5, and its full
  stderr. `docs/verify-reproducibility.md` section 8 is now a runnable two-path recipe from the pinned toolkit
  workflow (CI runs it) and section 9.3 sets the epoch once and fails on any packaging error.
- **The `--in` hex note prints a command that runs.** On `ms split` it carries `-k`/`-n`; a given `--out`
  is carried; paths are single-quoted. `ms gen-man --help`'s user-manpath example falls back to
  `$HOME/.local/share` when `XDG_DATA_HOME` is unset or empty (bh-ms-I6, bh-ms-I9).
- **`ms decode` and `ms repair` no longer send an index-`s` string to `ms combine`.** A threshold 2-9
  string at share index `s` is the secret itself, which `ms combine` refuses; the error now says so. Other share
  indices keep the K-share advice; exit 2 unchanged (bh-ms-R11).

### Changed
- **`ms derive --template NAME` is now `ms derive --origin-path NAME`.** In the constellation "template"
  means a BIP 388 wallet descriptor template; what `derive` takes is a named derivation scheme that picks
  the account's key-origin path (`bip84` is `m/84'/coin'/account'`). Same values (`bip44`, `bip49`,
  `bip84`, `bip86`, `bip48-p2wsh`, `bip48-p2sh-p2wsh`, `bip48`, `bip48-p2tr`, `bg002h-tr`, `bg002h-wsh`),
  same output and exit codes; a literal `m/...` path is still not accepted. `--template` stays accepted as a
  hidden alias for several releases and gives byte-identical output, but `--help` no longer shows it. Text
  `ms` prints now names `--origin-path`: the `--help` lines for `derive`, `--origin-path` and `--account`,
  the `note: --origin-path bip48 named no script type ...` notice, and the `--phrase-stdin` refusal's
  recipe (`ms derive --in card.ms1 --origin-path <NAME>`). `ms gui-schema` lists `--origin-path` in place of
  `--template`. No JSON key changes.
- **ms-cli takes `mnemonic-io-lib` from crates.io** (was a git rev of mnemonic-engrave), so a rebuilder's `[source]` activation is the two-block form (`docs/verify-reproducibility.md`).

## ms-cli [0.21.0] — 2026-11-22

### Changed
- **`ms encode` prints the ms1 once.** The stderr `engraving card: <grouped ms1>` line is gone (Brian
  2026-11-22, reversing D4 of the constellation uniformity spec). `--group-size N` now groups stdout, on
  request; its default is `0`, so a plain `ms encode` prints on stdout exactly what it printed before.
  `--out FILE` receives the same bytes stdout would have carried. `--no-engraving-card` still suppresses the
  word count, language and passphrase lines. `--json` and `ms split` are unchanged.
- **`ms hashlock` prints the preimage once.** Under `--out FILE` or `--json` the stderr card prints no form of the preimage: the `preimage (ms1):` and `preimage (hex):` lines (and, under `--json`, `record (phrase):`) say where it is, and the card's first line says where the preimage is instead of "THIS CARD CARRIES THE PREIMAGE". The JSON object is unchanged. Text mode without `--out` is unchanged.

## ms-cli [0.20.6] — 2026-11-22

### Fixed
- **`--allow-argv-secret` no longer rewrites `--in` and `--out` file names.** A file name of 32 to 64 hex
  characters, or one shaped like an ms1 string, was taken for a secret on the command line and replaced by `-`:
  `--in` then read a file named `-` in the current directory (a backup of a different seed, or `OK` from
  `ms verify` for a file that does not exist), and `--out` wrote the card to `./-` instead of the named file,
  exit 0. `--in=FILE` and `--out=FILE` exited 64. The named file is now read or written; a missing one fails
  with `failed to read --in FILE` (exit 1). Without `--allow-argv-secret` such a name is still refused.
- **`--hashlock-phrase=TEXT` keeps leading and trailing spaces**, as `--hashlock-phrase TEXT` does
  (`SPEC_ms_hashlock.md` §4.3, "no trimming"). The `=` spelling used to drop trailing spaces, so the committed
  hash was for a different phrase than the one written down.

## ms-cli [0.20.5] — 2026-11-20

### Fixed
- **A secret read from stdin at a terminal is no longer echoed.** `ms hashlock
  --hashlock-phrase-stdin`, every `-` read of an ms1, hex or phrase (including
  `ms combine -`) and `--in /dev/stdin` now turn terminal echo off for the
  read, with the same guard the passphrase prompt uses; the terminal mode is
  restored on every exit path. They used to show the typed text on screen.
  Piped stdin is unchanged, and no flag or printed text changed.

## ms-cli [0.20.4] — 2026-11-13

### Changed
- **`ms split --out FILE` refuses an existing FILE** (exit 64, naming it), as
  `ms hashlock --random --out` does: each run draws a new share set, so a set
  it overwrote could not be re-made. It used to overwrite and exit 0. The
  check runs before the secret is read; a directory, a symlink (dangling or
  not) and `/dev/null` count as existing. `encode`, `repair` and the other
  `hashlock` sources still overwrite. `tests/split_out_refuses_existing.rs`.

### Fixed
- **Remedy lines that `ms` prints now run as printed.** The argv guard printed
  `ms encode -`, `ms split -` and `ms repair -` (exit 64: none of them takes a
  bare `-`), `split` lines without `-k` and `-n`, `ms verify --in FILE` and
  `ms verify -` for a typed phrase (both failed, and no working line was
  shown), and, for a verb with no channel for the material, a line that verb
  cannot parse (`ms verify --hex -`); `derive`'s `--hex` remedy led with the
  phrase route. The typed refusals for a preimage plate (`ms verify`/`ms
  derive`) and for a plate given as a hashlock phrase printed `ms hashlock
  <ms1>` (refused by the guard itself) or an "ms1 argument" channel; they now
  name `--in FILE` and `-`. The brainwallet warning's alternative is now
  `--random --out FILE` (bare `--random` exits 64). Where a verb has no
  channel for the material, the guard now prints `ms <verb> --help`. The
  README Quickstart is changed to forms the guard accepts. No flag, verb or
  exit code changes. `tests/argv_remedy_runs.rs`.
- **A stdout that cannot take the output no longer panics or reports success.**
  Most verbs wrote with `println!`, which panicked (exit 101, "failed printing
  to stdout") on a full disk or `> /dev/full`; `split`, `derive`, `hashlock`,
  `decode` of a hashlock preimage plate, `--help` and `--version` dropped the
  error and exited 0 with the output lost. Now any stdout write error other
  than a closed pipe prints `ms: cannot write the output: <error>` on stderr
  and exits 1, also when a verb's `--out FILE` was already written (the file
  stays); a verb that was already failing keeps its own code (`verify`'s 3 and
  4 included). `repair`'s 4 is a result, not a failure: a candidate that never
  reached stdout exits 1. A reader that closes the pipe early (`ms gui-schema |
  head -1`) only stops the output, and the exit code is the verb's own, where
  0.20.3 could panic with exit 101. Text on stderr (the engraving card, the
  advisories) is printed as before. `tests/output_errors.rs`.
- **A reserved-tag ms1 now says why it exits 3.** `decode`, `derive`,
  `hashlock` and `repair` exited 3 with nothing on stdout or stderr for an ms1
  whose tag is reserved for a later format (`seed`, for example). They now
  print `error: tag "seed" reserved-not-emitted in v0.1; deferred to v0.2+`
  on stderr; the exit code is still 3. `verify` is unchanged: it prints
  `OK: valid future format (v0.2+, tag seed)` on stdout and exits 3.
  `tests/future_format_names_the_problem.rs`.

## ms-cli [0.20.3] — 2026-11-04

No functional change since 0.20.2. Only documentation files changed (README,
`crates/ms-cli/README.md`, `AGENTS.md`, `CLAUDE.md`, `design/FOLLOWUPS.md`).

## ms-cli [0.20.2] — 2026-11-01

Fixes from the ms bug hunt (PR 15; `design/FIX_bughunt_ms.md`). No flag, API or
wire change: `--help` texts, exit codes and every other path are as in 0.20.1.
ms-cli now pins `ms-codec =0.10.1`, which carries the repair fix below.

### Fixed
- **`ms combine --to entropy` and `--to ms1` were ignored for a hashlock
  preimage share set** (bughunt ms #4). `combine` printed `ms decode`'s
  preimage record before it looked at `--to`, so `--to ms1` and `--to entropy`
  both exited 0 with the record. `--to entropy` now prints the 32-byte
  preimage as 64 lowercase hex characters, and `--to ms1` prints the 75-character
  `hash` single (`ms10hash…`), byte-identical to what `ms hashlock --out`
  writes for that preimage. Under `--json` both print `combine`'s object with
  `kind` `preimage` (`ms1` and `entropy_hex`, or `entropy_hex` alone). In text
  mode `--to entropy` also warns on stderr that the hex is a hashlock
  PREIMAGE, not seed entropy: bare hex drops the kind, and `ms encode --hex -`,
  `ms split --hex -` and `ms derive --hex -` would take it as a seed. The
  default `--to phrase` is unchanged and prints the record exactly as
  `ms decode` does. Entr and mnem share sets are unchanged.
- **`ms inspect` said "would combine" for the secret share at index `s`**
  (bughunt ms #5). A share-threshold string (threshold 2-9) at share index
  `s` is the secret itself, which `ms combine` refuses (exit 2), yet
  `inspect` printed `OK: K-of-N share (would combine: needs 2 shares)`. It now
  prints `FAIL: would NOT combine` with the reason `share-index-secret`;
  `--json` sets `would_decode` and `would_combine` to false and
  `failure_reasons` to `["share-index-secret"]`. Exit 0, as for every
  `inspect` verdict. Every other share, and every single, is unchanged.
- **`ms inspect` said "OK: would decode v0.2" for a mnem string whose language
  code `ms decode` refuses** (bughunt ms T2). A mnem single with a language code
  of 10 or more printed `language: unknown` under an OK verdict, while
  `ms decode` fails on it (exit 1). It now prints `FAIL: would NOT decode v0.1`
  with the reason `mnem-unknown-language` (`--json`: `would_decode` false).
  Exit 0. A mnem string with a known language code (0-9) is unchanged, and
  `ms decode`'s own error text for the unknown code is unchanged.
- **`ms repair` names a character outside the alphabet** (bughunt ms #7, closes
  #3): the fix is in ms-codec 0.10.1, below. `ms repair` now answers
  `error: invalid character 'b' (not in codex32 alphabet)`, exit 1 (the exit
  code is unchanged).

## ms-codec [0.10.1] — 2026-11-01

Fixes from the ms bug hunt (PR 15; `design/FIX_bughunt_ms.md`). No API or wire
change: the same functions, types and error variants.

### Fixed
- **`decode_with_correction` read some non-ASCII characters as codex32
  symbols, and named the wrong problem for a character outside the alphabet**
  (bughunt ms #7, closes #3). `parse_ms1_symbols` read the data part from a
  lowercased copy and cast each character to a byte. A letter outside the
  alphabet ended the parse as `UnexpectedStringLength` (a string-length
  complaint), and a non-ASCII character such as U+0133 was truncated to the
  byte `3` and accepted as that symbol, so a card holding a character `ms
  repair` should have refused was repaired. The first data-part
  character that is not in the alphabet now ends the parse with
  `Error::Codex32(InvalidChar(c))`, with `c` as the caller typed it (not
  lowercased); a non-ASCII character is never a member. `ms repair` prints it as
  `error: invalid character 'b' (not in codex32 alphabet)`, the words `ms decode`
  uses, exit 1. A `?` gets the same refusal: erasure decoding does not exist yet.
- **`encode_shares` with `Threshold::ZERO` skipped `encode()`'s tag checks**
  (bughunt ms #1). For `n == 1` it built the single directly, so a reserved tag
  (`seed`, `xprv`, `prvk`) or a tag that names another kind (`hash` with an
  entr or mnem payload, `entr` with a preimage) minted a string that `decode`
  refuses. It now returns `encode(tag, secret)`'s result, its refusal included
  (`ReservedTagNotEmittedInV01`, `TagKindMismatch`); a valid input is
  byte-identical to before, and `n != 1` still returns `InvalidShareCount`
  first. No caller in the constellation passes `Threshold::ZERO`, and
  `ms split -k 0` refuses before it gets there.

## ms-cli [0.20.1] — 2026-09-25

### Fixed
- **macOS: a file that IS stdin was not recognised as stdin** (F-687e). The
  one-stdin guard identified fd 0 by stat-ing `/dev/stdin`; on macOS that
  path resolves through the fdesc filesystem and does not report the dev/ino
  of the file fd 0 is open on. So `ms derive --in card.ms1 --passphrase -`
  with stdin redirected FROM `card.ms1` exited 0 and derived with the card's
  text as the passphrase (fingerprint `bf05dda1`), a wrong wallet, where
  Linux refuses it as two stdin readers. fd 0 is now identified by `fstat`
  on fd 0 itself. Found by the macos-latest CI job, red on master since
  ms-cli 0.20.0's F-687 merge (`d1ab447`).

## ms-cli [0.20.0] — 2026-09-25

### Changed
- **The discarded-input note shows a MASKED preview, not the text** (F-687d,
  operator ruling 2026-09-25: "Agree with masked echo as you suggested").
  Under the unchanged header, one line per discarded line, indented two
  spaces: up to 8 characters as is; longer, its first 8 characters, `…` and
  `(W word(s), N chars)` (characters, not bytes); whitespace-only
  `(blank)`. Control characters, escape sequences (CSI, OSC, `ESC x`) and
  invisible bidi/format marks in the preview become `?`, so a paste cannot
  drive the terminal. One formatter (`passphrase_input::drain_note`), pinned
  by `vectors/drain_preview.json` (15 cases, byte-identical with
  mnemonic-toolkit). F-687c printed the discarded text in full.
- **The `Enter passphrase:` prompt drains what was pasted or typed after
  the line, and shows it** (F-687c, operator ruling 2026-09-25: "Yes to the
  paste question but print what was dropped on stderr"). After the line is
  read, with echo still off and the signal handlers armed, any pending input
  is read (non-canonical, 0.1 s after input stops), printed on stderr as
  `note: discarded N line(s) typed after the passphrase (not run, not
  used):` followed by a masked preview of each line (F-687d), and the queue is flushed, so the shell never
  runs it. Nothing pending: no output. Pipes and files: unchanged. Same
  behaviour and text as mnemonic-toolkit.
- **An empty `--passphrase` from a private channel is announced** (F-687b,
  operator ruling 2026-09-25): when `-`, `--passphrase-stdin` or `@env:VAR`
  yields an empty passphrase, one stderr line — `warning: --passphrase from
  stdin is empty; proceeding with the EMPTY passphrase` (or `from environment
  variable VAR`) — and `ms derive` proceeds with the no-passphrase wallet.
  Never refused. Byte-identical to mnemonic-toolkit.
- **A terminal gets a prompt** (F-687b): when the passphrase is read from
  stdin and stdin is a terminal, `Enter passphrase: ` goes to stderr, echo is
  turned off (restored afterwards; if the terminal refuses, the prompt says
  `(input will be visible)`), and ONE line is read, so Enter finishes the
  input. Pipes and files: no prompt, unchanged bytes. While echo is off,
  SIGINT/SIGTERM/SIGHUP/SIGQUIT restore the terminal mode and then take their
  default action, so Ctrl-C at the prompt exits by the signal with echo back
  on. Ctrl-D at an empty prompt moves to a fresh line before the warning.
- The shared vectors (`vectors/passphrase_channels.json`) grow to 42 cases.

### Fixed
- **`ms derive --allow-argv-secret --passphrase "- "` is a usage error (exit
  64), as in mnemonic-toolkit** (F-691). The argv guard's flag-shape test
  trimmed the value, so `"- "` slipped past it and was admitted as the literal
  passphrase `"- "`, while the toolkit's parser refuses it. On `--passphrase`
  the test now reads the value exactly as the parser would; `--passphrase=- `
  remains the way to pass it literally. The refusal shows the value as typed.
- **`--separator` help no longer offers `hyphen` and `comma`** (F-683). §6c
  retired them from emission (they exit 64), but `ms encode`, `split` and
  `hashlock --help` still read `space|hyphen|comma (keyword) or the literal
  " "|-|,`. The offered values now come from one list, `format::SEPARATORS`,
  which `parse_separator` accepts and the new `SeparatorParser` advertises to
  clap, so `--help` shows `[possible values: space]` and cannot drift from
  what parses. Intake is unchanged: a hyphen- or comma-grouped card still
  decodes.

### Changed
- **BREAKING (behaviour): `ms derive --passphrase -` reads the passphrase from
  stdin, and `--passphrase @env:VAR` from the environment** (F-687, operator
  ruling 2026-09-25). Before, `-` was the literal one-character passphrase:
  with `TREZOR` piped on stdin, "abandon ×11 about" derived `66d564d1`, exit
  0, where `--passphrase-stdin` derives `b4e3f5ed`. `@env:VAR` was refused by
  the argv guard as material, or taken literally under `--allow-argv-secret`.
  A caller who meant the literal passphrase `-` (or one beginning `@env:`)
  must now pipe it on stdin. Nothing is refused for using either form.
  - The rule is shared with mnemonic-toolkit and pinned by
    `crates/ms-cli/vectors/passphrase_channels.json` (37 cases, a byte-identical
    copy of the toolkit's): `--passphrase -` = `--passphrase-stdin`, byte for
    byte (exactly one trailing `\n` / `\r\n` removed, every other byte
    kept); `@env:VAR` under the same one-newline rule, an unset or invalidly
    named `VAR` an error naming it, set-but-empty the empty passphrase; a
    literal verbatim.
  - A literal argv passphrase (`--allow-argv-secret --passphrase <p>`) derives
    as before and prints ONE stderr line, `warning: secret material on argv
    (--passphrase) — read it privately with --passphrase - or
    --passphrase-stdin (stdin), or --passphrase @env:VAR (environment
    variable)`, replacing the old `pipe via --passphrase-stdin …` line. No
    line for `-`, `@env:` or `--passphrase-stdin`; stdout is unchanged.
  - One stdin per invocation: `--passphrase -` beside an ms1/`--hex -`/
    `--phrase -` on stdin is refused like `--passphrase-stdin` is. The
    override's `-` placeholder is not counted as a stdin reader.
    `--in` naming stdin (`/dev/stdin`, `/dev/fd/0`, or any path that is the
    same file as fd 0) counts as a stdin reader too; before, `ms derive --in
    /dev/stdin --passphrase -` (or `--passphrase-stdin`) derived with the
    EMPTY passphrase at exit 0.
  - Only the EXACT value `-` is stdin. The argv guard used to trim, so
    `--passphrase " -"` slipped past it as the channel and then derived with
    the literal `" -"`; guard and resolver now share one predicate, so a
    padded dash is argv material (refused without `--allow-argv-secret`), as
    in mnemonic-toolkit.
  - A non-UTF-8 `@env:` value is reported as "set but not valid UTF-8" (was
    "not set"), and a non-UTF-8 argument is a usage error (exit 64, value not
    shown) instead of a panic (exit 101).
- **`ms gui-schema`: `--separator` on `encode`, `hashlock` and `split` is now
  `"kind": "dropdown", "choices": ["space"]`** (was `"kind": "text",
  "choices": null`), because clap now reports its possible values. No other
  schema field changes.

## ms-cli [0.19.1] — 2026-09-24

### Fixed
- **An `--allow-argv-secret`-admitted value is no longer mistaken for a stdin
  read** (F-679). The override rewrites each admitted value to `-` before
  parsing, and two "one stdin per invocation" guards tested for that literal
  `-`, so `ms verify --allow-argv-secret --phrase <p> <ms1>` exited 1 with
  `cannot read both ms1 and --phrase from stdin` while reading nothing from
  stdin. The same refusal hit `ms derive --allow-argv-secret <ms1>|--hex
  <h>|--phrase <p> --passphrase-stdin`. `ms combine` had the mirror image: the
  first `-` drained every admitted share, so an explicit `-` meant to read
  further shares from stdin was silently ignored (an under-threshold error, or
  fewer shares than supplied). Each guard now asks the channel's source, which
  consults the admitted side channel exactly as the reader does; two inputs
  that both genuinely come from stdin are still refused.
  `tests/f679_admitted_is_not_stdin.rs` covers argv+argv, argv+stdin, `--in`,
  and stdin+stdin for verify and derive (combine has no stdin+stdin case).
- **Help EXAMPLES no longer put the secret on argv** (F-677). `ms encode`,
  `decode`, `inspect`, `verify`, `repair`, `split` and `combine` each taught a
  one-liner that the argv guard has refused since 0.17.0. They now use `--in
  FILE` or `-` (stdin), and `tests/f677_help_matches_behaviour.rs` RUNS every
  EXAMPLES line of every verb against fixture files, so a taught line that the
  guard refuses, or that fails, turns the suite red.
- `ms encode --group-size` help described pre-§6a behaviour ("the emitted ms1
  string"). It now says what it does: it groups the stderr engraving card, and
  stdout, `--out` and `--json` always carry the unbroken ms1.
- `ms split --out FILE` no longer prints "stdout carries private key material"
  when stdout is empty. The `ms encode` F-589 condition applies: the advisory
  fires with no `--out`, or with `--json` (whose report carries every share).
- `ms hashlock`'s `for md compose:` fragment now reads `--wrapper wsh --path
  <your other paths> --path keyless,<kind>=<hex> --experimental --md-only`
  (F-670). md-cli 0.20.x admits a key-less path only under `wsh`, and only with
  both flags; the old fragment could not run. Verified against md 0.20.2 for
  all four kinds.

## ms-codec [0.10.0] — 2026-09-15

**SemVer-MINOR with a source break.** Two public items change signature or
name, and the corpus SHA moves; per `RELEASE_PROCESS.md` item 1 the pre-1.0
breaking-change axis requires `0.X+1.0`.

### What's new
- `HashKind` (`Sha256`, `Hash256`, `Ripemd160`, `Hash160`), `DigestBytes`, and
  one digest function per kind. `HashKind::digest` is the single named dispatch;
  callers do not write their own match. All four miniscript hash fragments take
  a 32-byte preimage — only the digest width differs (32 or 20), so the preimage
  side of a plate is unchanged for every kind.
- Corpus `tests/vectors/hashlock-v0.8.json`, SHA-256
  `0a911f78f3cdc867dcc44483b7f4c0c1ac87b6d9b30b79f52094e8979bc3d8ce` (was
  `4f1819cdd0862b101afd48d0478e8f0b218f933dd3da449915fa3c5eaaba21d4`): each
  `derivation` row gains `*_h_hash256`, `*_h_ripemd160` and `*_h_hash160`,
  computed in `python3 hashlib` OUTSIDE this crate — a row generated by the code
  it tests is not a KAT. The `qr_text` array gains a `kind` column and three
  per-kind rows (7 -> 10). **The fork's
  `hashlock/testdata/hashlock-v0.8.provenance.json` must re-pin to this hash**
  (phase 4).

### Breaking
- `qr_text` gains a `kind` parameter:
  `qr_text(hardened: bool, kind: HashKind, phrase: &str)`. The plate's QR text
  gains a `hash: <kind>` line between `method:` and `phrase:`, so a plate read
  years later names the hash it commits to rather than leaving it to the md1
  card the operator was told to store SEPARATELY (SPEC_hashlock_kinds §13.1).
  The worst case moves 194 -> **210 bytes** (hardened + `ripemd160`, the longest
  token) and stays at **53 QR modules** — the envelope already reserved, so no
  plate layout changes.
- `digest` is renamed `digest_sha256`. No deprecated alias: every internal call
  site would become a deprecation warning under `-D warnings`, a required CI
  context — measured at 14 in `ms-codec` and 4 in `ms-cli` with
  `--all-targets`.

### Migration notes
- See MIGRATION.md v0.9 → v0.10.

## ms-cli [0.19.0] — 2026-09-15

### What's new
- **`ms hashlock --kind <KIND>`** (`sha256`, `hash256`, `ripemd160`, `hash160`).
  Omitted, every kind's digest is listed on stderr and stdout keeps the bare
  sha256 record — §13.4 forbids assuming sha256 in silence, and that listing is
  printed whether or not `--no-engraving-card` suppresses the card. Case is
  rejected, never folded.
- The record follows §6's producer rule: **bare** `hash:<hex>` for sha256,
  `hash:<kind>:<hex>` otherwise. Every existing payload is byte-identical.
- The card's `for md compose:` line names the chosen kind's operand
  (`ripemd160=<hex>`) — the only line keeping the digest function and `md
  compose`'s option name in agreement.
- **`ms hashlock --emit-record`** prints the `phrase:` record that `me sysw pack
  --pack-preimage` admits, so a HASHLOCK PHRASE plate can be cut from a
  host-derived phrase without hand-encoding `<method>,<phrase>` as hex (F-495).
  It requires a phrase source — `--hex`, `--random` and an ms1 input have no
  phrase, and asking for a record there is a usage error rather than a silent
  omission. The record carries the phrase, so it goes on the stderr card beside
  the preimage and never on stdout, which still carries only the public digest;
  `--json` carries it too, in the object that already announces it holds the
  secret.

  The wire form belongs to `mnemonic-engrave`
  (`sysw::composer_records::phrase_record`), which is its only consumer, so
  `tests/hashlock_emit_record.rs` pins the emitted bytes against that repo's
  committed corpus rows rather than against this implementation.

- `--json` gains **`kind`** always, and — when `--kind` was omitted —
  **`kind_specified: false`** and **`digests_by_kind`** (all four digests).
  §13.4's notice cannot ride on stderr here, because `--json
  --no-engraving-card` pins stderr to exactly the PrivateKeyMaterial advisory
  (§4.4, §11); it changes channel rather than being dropped, so a consumer
  reading `hash_operand` alone cannot mistake the sha256 default for a stated
  choice.

### Breaking
- `--json`: the key `sha256_operand` becomes **`hash_operand`**, and its value
  names the chosen kind (`ripemd160=<hex>`). The old name is wrong for three of
  the four kinds. It is a machine-readable contract, though no code in this
  constellation reads either key today.

### Migration notes
- `ms-cli`'s `ms-codec` requirement moves from `=0.9.0` to `=0.10.0` in the same
  commit; the pin is exact, so the bump is not optional.
- See MIGRATION.md v0.9 → v0.10.

## ms-codec [0.9.0] — 2026-09-05

**SemVer-MINOR, and the corpus SHA is what forces it.** Per-release checklist
item 1: `tests/vectors/hashlock-v0.8.json` gains seven `qr_text` rows, so its
hash moves and the pre-1.0 breaking-change axis requires `0.X+1.0`.

### What's new
- The hashlock PHRASE RULE, moved in from `ms-cli`, where it was private to the
  binary: `validate_phrase`, `PhraseRefusal`, `looks_like_ms1` and
  `HASHLOCK_PHRASE_MAX_CHARS`. `me sysw pack`'s `phrase:` record
  (SPEC_hashlock_H6 §3.1) must apply the rule byte for byte and `me` depends on
  this crate, not on `ms-cli`; the alternative was a third copy of a predicate
  whose whole point is that no two readers of a phrase disagree about what one
  is. `ms-cli` delegates and keeps only its message rendering, so there is still
  exactly one implementation.
- `qr_text(hardened: bool, phrase: &str) -> Zeroizing<String>` — the text a
  hashlock PHRASE plate carries (SPEC_hashlock_H6 §8.6), byte for byte:
  `hashlock v1`, a `method:` line and a `phrase:` line, LF-separated, no trailing
  newline, the phrase LAST. The method line renders its parameters from
  `HASHLOCK_SALT`, `HASHLOCK_ITERATIONS` and `HASHLOCK_DKLEN` rather than from a
  literal, so a parameter change cannot leave an engraved plate lying about how
  to reproduce the derivation. **The return is `Zeroizing` because the phrase is
  in it**, and the buffer is `Zeroizing` from the first byte with its capacity
  reserved up front — not a finished `String` wrapped at the end, which would
  protect only the copy.
- Corpus `tests/vectors/hashlock-v0.8.json`, SHA-256
  `4f1819cdd0862b101afd48d0478e8f0b218f933dd3da449915fa3c5eaaba21d4` (was
  `a46c197a3640fe8af4ca4370b46a9637466649227163ce6761bb032354811d30`): a
  seven-row `qr_text` array and `format` at v0.9. The fork's
  `hashlock/testdata/hashlock-v0.8.provenance.json` re-pins to this hash.

### What didn't change
- **No behaviour change to any existing verb.** Every wire byte, every
  derivation, every `Payload`/`Tag`/`InspectKind` variant, and every refusal
  sentence an operator sees. The one edit inside the moved rule is a
  convergence, not a change: the 64-hex test is `b.is_ascii_hexdigit()` over the
  already-64-byte window instead of `hex::decode(s).is_ok()` — the same
  predicate over the same window, and it keeps the `hex` crate out of a codec
  that does not otherwise need it.

### Migration notes
- Purely additive to the public API (five items). No source-breaking change:
  nothing was removed, renamed or made non-exhaustive.
- `ms-cli`'s `ms-codec` requirement moves from `=0.8.0` to `=0.9.0` in the same
  commit; the pin is exact, so the bump is not optional.

## ms-cli [0.18.0] — 2026-09-05

### What's new
- `ms hashlock`: derive a 32-byte hashlock preimage from a phrase (hardened
  PBKDF2 by default, or `--method sha256`), take one with `--hex`, re-read one
  from a plate (`<ms1>`, `-`, `--in FILE`), or draw one with `--random`. Prints
  the `hash:` record on stdout (`… | me sysw pack`), the preimage plate string
  to `--out` (owner-only; never overwritten under `--random`), and a card on
  stderr whose first line says it carries the preimage. `--random` requires
  `--out FILE`.
- `decode`, `inspect`, `combine` read the new kind; `derive` and `verify`
  refuse it with `ms hashlock <ms1>` as the remedy; `repair` is unchanged.
- The argv guard learns `--hashlock-phrase`; the ms1-shape test now
  case-folds INSIDE the predicate, so an uppercase plate string is caught on
  every channel.

### What didn't change
- Every entr and mnem string, byte for byte. `ms encode --hex` still emits
  `entr`; `ms hashlock` is the only door that creates the kind.

### Migration notes
- See MIGRATION.md v0.7 → v0.8. `CliError::Usage` (exit 64) is new.

## ms-codec [0.8.0] — 2026-09-05

### What's new
- Kind `0x03`, id `hash`: `Payload::Preimage`, `Tag::HASH`, the accept set
  and the tag/kind consistency check on decode and encode;
  `ms_codec::hashlock` (both derivations, the random source, the digest).
- Corpus `tests/vectors/hashlock-v0.8.json`, SHA-256 `a46c197a3640fe8af4ca4370b46a9637466649227163ce6761bb032354811d30`.

### What didn't change
- v0.1/v0.2 wire bytes; the share axis.

### Migration notes
- Source-breaking for exhaustive matches on `InspectKind`; every catch-all
  over `Payload`/`PayloadKind` needs a `Preimage` arm (MIGRATION.md v0.8).

## ms-cli [0.17.1] — 2026-09-02

Release infrastructure only; no code change since 0.17.0. `ms-cli-v0.17.0`
was published without its musl binaries: the reproducible-build gate in
`man-release.yml` could not resolve the `mnemonic-io-lib` git source under
`--offline` (F-324, filed 2026-08-27, materialised at the 0.17.0 tag). The
toolkit's reusable workflow gained `git_source_url`/`git_source_rev` inputs
(mnemonic-toolkit d39d9626), this repo re-pinned and passes them (a069c77c,
the `pins` job derives the rev from `Cargo.lock`), and the gate executed green
by `workflow_dispatch` (run 33624724552) before this tag. 0.17.1 exists so the
binaries, PROVENANCE and SHA256SUMS ship.

## ms-cli [0.17.0] — 2026-09-02

- `ms derive --template bip48-p2tr` derives `m/48'/coin'/account'/3'`, the
  SeedHammer II composer's origin for seed-derived taproot multisig slots
  (Coldcard `bip48_3` / Liana `p2tr_deriv` convention; not a BIP-48
  registration). The negative test asserting refusal became a positive one
  pinned to a two-implementation oracle. The `derive.rs` doc comments that
  claimed "no wallet looks at 48'/…/3'" and "md requires depth 4" are
  corrected (follow-up `ms-derive-taproot-justifications-stale`, closed).

## ms-cli [0.16.0] — 2026-08-15

**SemVer-MINOR — reverses 0.15.0's refusal of a bare `--template bip48`. Purely additive: a new accepted value and a new `--json` field.**

0.15.0 made a bare `bip48` REFUSE, reasoning that BIP-48 registers two script types and choosing one silently could place a cosigner key at a path the operator did not pick. That was the wrong call, and this crate's own `--language` handling is the proof.

`--language` makes a **more** dangerous assumption — the wordlist changes both the master fingerprint and the xpub — and `ms` does not refuse it. It assumes english, annotates `(DEFAULT)` on stdout, emits a loud note on stderr, and exposes `language_defaulted` in `--json`. Refusing `bip48` broke an established house pattern, in the same file, for a smaller assumption.

The product rule is: **permissive on input, expressive on output, and say loudly when a common assumption had to be made.** An operator who knows they have a multisig should not be stopped for not knowing a level of a derivation path. BIP-48 itself names `2'` (p2wsh) the recommended default, so assuming it is not a guess — it is the BIP's own answer, announced.

### Added

- **`--template bip48`** — accepted, derives `script_type` `2'` (p2wsh), and announces it:
  - stdout gains `script_type:  2' p2wsh (native segwit) (DEFAULT)`;
  - stderr carries a note naming the assumption, the other registered choice (`bip48-p2sh-p2wsh`), and why it matters (a cosigner key at the wrong script type will not match the wallet);
  - `--json` gains **`script_type_defaulted`**, mirroring `language_defaulted`, so a caller can see the assumption without scraping stderr.
- An **explicitly** chosen script type announces nothing. A tool that cries "DEFAULT" when the operator chose is a tool whose warnings get ignored.

### Where permissiveness still stops

There is still no `bip48-p2tr`. BIP-48 registers no Taproot script type, so inventing one would derive to a path no other wallet looks at. **Assuming a documented default is service; inventing an unregistered path is data loss.** That is the boundary.

## ms-cli [0.15.0] — 2026-08-14

**SemVer-MINOR — new `--template` values for multisig. Purely additive: no wire, codec, or existing-flag behaviour change; `bip44`/`bip49`/`bip84`/`bip86` are untouched.**

`ms derive --template` offered only single-sig templates and accepted no literal path, so there was **no way to get a multisig account xpub out of `ms` at all**. The one tool in the constellation that turns a seed into an account xpub could not serve the format the constellation exists to back up — an operator building a multisig backup had to know that native segwit multisig lives at `m/48'/0'/0'/2'` and derive it elsewhere.

An operator knows their wallet's **script type**, not its derivation path. They should say the former and get the latter.

### Added

- **`--template bip48-p2wsh`** — BIP-48 native segwit multisig, `script_type` `2'` (the BIP's recommended default).
- **`--template bip48-p2sh-p2wsh`** — BIP-48 nested segwit multisig, `script_type` `1'`.

  BIP-48's path is `m / purpose' / coin_type' / account' / script_type' / change / address_index`, and it registers exactly those two script types. `--account` continues to move the `account'` level; `--network testnet` continues to select `coin_type` `1'`.

  **Named by script type rather than offering a bare `bip48`**, which is refused: BIP-48 registers two script types and silently choosing one would put a multisig cosigner key at a path the operator did not pick. The refusal lists both, so it teaches the choice. **No `bip48-p2tr`** — BIP-48 registers no Taproot script type, and inventing one would derive to a path no other wallet looks at.

### Changed

- The account path is now built **once** (`Template::account_path`) and both derived from and printed from that one string. It was previously `format!`-ed twice, which is a standing invitation for the printed path to stop describing the key beside it.

### Verification

Pins are derived through the SeedHammer II fork's **independent Go implementation**, which shares no code with this crate. The methodology is self-checked: the same run reproduced `m/48'/0'/0'/2'` byte-for-byte against a value **engraved on steel** in that fork's committed gate record and independently decoded by `mk decode`. Tests additionally pin that the two script types do not collapse onto one path, that `--account` moves the account level and not `script_type`, and that the four single-sig template names did not get renamed as collateral damage. 384 tests pass.

## ms-cli [0.14.1] — 2026-07-09

**SemVer-PATCH — mlock Miri-test robustness (cross-repo g6 lockstep with `mnemonic-toolkit`). Test-only: no `ms` binary / `ms-codec` / API / `--json` / CLI-flag / subcommand change. NOT published to crates.io (test-only PATCH; the tag ships the binary, matching the `[0.13.2]` precedent).**

The `g4_a_pin_and_zeroize_compose_without_panic` unit test in `crates/ms-cli/src/mlock.rs` hardcoded `assert_eq!(pin.page_count, 1, "64-byte buf pins exactly one page")` — a fragile allocator-placement assumption. `pin_pages_for` correctly pins *every* page a buffer touches, so a 64-byte buffer that straddles a page boundary pins 2 pages (correct, fail-safe). Under a real-OS allocator the 64-byte `Vec` is page-internal (1 page); under Miri's deterministic allocator it can straddle, so the assertion flips to a hard failure on any lib-layout change. It surfaced in `mnemonic-toolkit` (whose `mlock.rs` is byte-synced with this one via the g6 invariant) when v0.82.0's unrelated `SecretString` field-layout change shifted the allocation. Miri found **no undefined behavior** — the two unsafe blocks pass; only the over-strict test assertion tripped.

### Changed

- **`g4_a` asserts the actual contract, not an allocator accident** (`crates/ms-cli/src/mlock.rs`). Replaces the hardcoded `== 1` with `expected = round_to_pages(v.as_ptr() as usize, v.len(), page_size()).1` compute-equality (pin covers exactly the pages the buffer touches) plus a `(1..=2).contains(&pin.page_count)` range bound (a sub-page buffer touches 1 or 2 pages). Layout-independent, so it is green under any allocator. **Byte-synced identically into `mnemonic-toolkit/src/mlock.rs` per the g6 invariant** (both edits are g6 normalized-byte-equal). Fable architect ruling (verdict B) + scoped Fable R0.

## ms-cli [0.14.0] — 2026-07-09

**SemVer-MINOR — CRITICAL funds-safety fix: an `ms1` seed-card BCH repair is now a VERIFY-ME candidate, never a silent "recovered" (constellation-eval F4, ms1 leg). Backfilled changelog entry (the release shipped 2026-07-09 in lockstep with `mnemonic-toolkit` v0.81.0; the CHANGELOG entry was omitted at ship time). `ms-codec` NO-BUMP.**

An `ms1` card is a single-string BIP-39-entropy bearer secret with no cross-chunk hash and no internal redundancy, so a >4-error codex32 BCH substitution "correction" can alias onto a DIFFERENT valid seed with zero downstream signal that it is wrong. Previously `ms repair` returned exit 5 (REPAIR_APPLIED) on any successful substitution-correction — presenting a possibly-wrong seed as recovered.

### Changed

- **`ms repair` demotes every ms1 substitution-correction to an exit-4 VERIFY-ME candidate** (`crates/ms-cli/src/cmd/repair.rs`). Any correction where `repairs` is non-empty now returns exit 4 (was exit 5) with an "UNVERIFIED — confirm independently before use; BIP-93 recommends confirming a corrected codex32 string" advisory, never a silent exit-5 "recovered". The `--json` repair envelope gains a `verdict` field (`"blessed"`/`"candidate"`, inserted after `kind`). A unique full-checksum-revalidated recovery still blesses. Shipped in lockstep with `mnemonic-toolkit` v0.81.0 (`mnemonic repair --ms1` + `verify-bundle` ground-truth compare). Full R0 pipeline GREEN (Fable spec ×3, plan ×3, per-phase P0/P1/P2, whole-diff).

## ms-cli [0.13.2] — 2026-06-23

**SemVer-PATCH — musl static-binary release asset + musl build/test CI leg. Ships the first fully-static, dependency-free `ms` Linux binaries (`x86_64-unknown-linux-musl` + `aarch64-unknown-linux-musl`) as GitHub-release tarballs on the `ms-cli-v*` tag, each with a per-arch `SHA256SUMS.<arch>` for offline / air-gapped verification. Also adds a musl compile/test CI leg to `rust.yml` (a separate `musl-check` job). `ms-codec` UNTOUCHED. No crate source / API / `--json` / CLI-flag / subcommand change. NOT published to crates.io (binary-asset-only PATCH; the tag ships the binary). The shipped guarantee is *static + checksummed*, not bit-for-bit reproducible.**

### Added

- **musl static-binary release-asset job** (`.github/workflows/man-release.yml`, new `musl-binaries` job). On each `ms-cli-v*` tag it builds `ms` for `x86_64-unknown-linux-musl` (natively with `musl-tools` + `CC_x86_64_unknown_linux_musl=musl-gcc`) and `aarch64-unknown-linux-musl` (via `cross`), tarballs each as `ms-<version>-<arch>-linux-musl.tar.gz`, emits a per-arch `SHA256SUMS.<arch>`, and attaches them to the same release via `gh release upload --clobber` (alongside `ms-man.tar.gz`). Scoped `-p ms-cli --bin ms`. `crt-static` left at its musl default (ON); `-Ctarget-feature=-crt-static` never set (per `rust#135244`). Toolchain pinned `@1.85.0`. The only C dep is the vendored libsecp256k1 in `secp256k1-sys`.
- **musl compile/test CI leg** (`.github/workflows/rust.yml`, new `musl-check` job). `cargo test -p ms-cli --target x86_64-unknown-linux-musl` (native, `musl-tools` + `CC_*=musl-gcc`, with the `ulimit -l 65536` mlock-test dance) + `cross build` for aarch64-musl (build-only). Pinned `@1.85.0`.

## ms-cli [0.13.1] — 2026-06-23

**SemVer-PATCH — BSD secret-hygiene parity + FreeBSD compile-gate. `set_non_dumpable()` (in `crates/ms-cli/src/process_hardening.rs`) was fenced `#[cfg(target_os = "linux")]` and a silent no-op on the BSDs, so an `ms` process on FreeBSD/OpenBSD/NetBSD could be ptrace/ktrace-introspected and could drop a core file the BIP-39 entropy / mnemonic spills into. A second cfg arm restores parity. No new CLI flag / subcommand / output-shape. Linux behavior unchanged (the new arm is cfg-gated off everywhere but the BSDs). `ms-codec` UNTOUCHED. Shipped in lockstep with `mnemonic-toolkit` 0.73.1 / `md-cli` 0.11.1 / `mk-cli` 0.11.1 (byte-identical executable arm in all four CLI crates).**

### Changed

- **`set_non_dumpable()` gains a BSD parity arm** (`crates/ms-cli/src/process_hardening.rs`). Keeps the Linux `prctl(PR_SET_DUMPABLE, 0)` arm; adds a `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` arm that does (i) on FreeBSD only, `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` (disables ptrace/ktrace introspection AND core dumping) and (ii) on all three BSDs, `setrlimit(RLIMIT_CORE, {0, 0})` (hard-zeros the core-dump size). Best-effort (return values ignored). macOS/Windows remain a documented no-op. No `libc` version bump. Compile-gated BSD unit tests added (compile-checked but never executed by the chosen CI).
- **FreeBSD compile-gate added to CI** (`.github/workflows/rust.yml`, new `freebsd-compile-gate` job). Runs a WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p ms-cli` (NOT `--lib` — ms-cli is bin-only [`[[bin]] name = "ms"`] and its `process_hardening` lives in the bin target; a `--lib` check would be silent false-green). Compile-covers the BSD hardening arm.

## ms-cli [0.13.0] — 2026-06-23

**SemVer-MINOR — `ms gen-man`: self-emit roff man pages from the compiled clap command tree.**

### Added

- **New `ms gen-man --out <DIR>` subcommand.** Writes one roff man page per (sub)command into `<DIR>` (`ms.1` plus `ms-<sub>.1` for each subcommand), via `clap_mangen::generate_to(Cli::command(), &dir)` — clap-generated, hence **binary-faithful by construction** (no hand-authored content, no content-fidelity gate). The directory is created if absent. Part of the constellation-wide man-page rollout (`mnemonic`/`md`/`ms`/`mk` all gain `gen-man`); `scripts/install.sh` drops the pages into the user manpath post-`cargo install`, and the man set ships as the `ms-man.tar.gz` release asset on each `ms-cli-v*` tag.
- New `clap_mangen = "0.3"` dependency (needs clap `^4.0`; ms-cli is on clap 4.6.1 — no clap bump).

### Notes

- The generator uses the **naive** `generate_to` call with **no pre-`.build()`**: a pre-build would materialize clap's `help` pseudo-subcommand shadow tree into spurious `*-help*.1` pages. A negative-canary test asserts zero `*-help*.1` pages are emitted.
- `--no-auto-repair`-style global flags do not apply here (ms has no `global=true` flag); clap_mangen 0.3 renders global args in zero pages regardless.
- **No `ms-codec` change** (man generation is a CLI-only concern) — codec is NOT bumped.

## ms-cli [0.11.0] — 2026-06-22

**SemVer-MINOR — secret-memory-hygiene: `ms derive` best-effort byte-scrubs the derived master/account `Xpriv` (Wave-2 ms lane).**

### Changed

- **`ms derive` now confines the two derived `Xpriv` values (root + account private keys) in a binary-private, move-only `ScrubbedXpriv` newtype** that BEST-EFFORT byte-scrubs on drop: `SecretKey::non_secure_erase()` over the spending key + a `write_volatile` zero-write over the 32 `chain_code` bytes. Mirrors the R0-blessed `ScrubbedXpriv` shipped in the toolkit (v0.70.0). `master_fingerprint` and `account_xpub` are materialized before either wrapper drops, so `ms derive` stdout and `--json` output are **byte-identical** before/after. The introduction of a named secret-confinement type makes this MINOR (consistent with the constellation's secret-type-migration precedent), even though the observable output is unchanged.
- The newtype derives no `Debug` and keeps the inner `Xpriv` private, removing the latent `{:?}` Debug-leak surface a bare `Xpriv` carries under bitcoin's `std` feature (RULE Z-DEBUG).

### Notes

- This closes the **in-repo leg** of `ms-cli-derive-xpriv-master-not-zeroized`. The scrub is **best-effort**: `bitcoin::bip32::Xpriv` (and its `SecretKey`) are upstream `#[derive(Copy)]`, so the compiler may have spilled transient bit-copies the scrub cannot reach — which is why secp256k1 names its erase `non_secure_erase`. The CLEAN fix (a `Zeroize`/non-`Copy` `Xpriv`) is upstream-blocked and stays tracked as `rust-bitcoin-xpriv-zeroize-upstream`. The source seed remains `Zeroizing<[u8; 64]>` + mlock-pinned.
- **No public API / CLI flag / output-shape change.** `ms-codec` is **not** bumped (the change is entirely in `crates/ms-cli`).

## ms-codec [0.6.0] — 2026-06-21

**SemVer-MINOR — secret-memory-hygiene: `InspectReport` redacts + scrubs the entropy; `decode()` theater-clone removed (cycle-15 Lane M).**

### Changed (breaking, public API)

- **`InspectReport.payload_bytes` is now `Zeroizing<Vec<u8>>`** (was bare `Vec<u8>`) — scrub-on-drop. Read-only consumers (`.len()`, `hex::encode(&field)`) are unaffected (`Deref<Target=Vec<u8>>`); code that bound the field by value or relied on the derived `Debug` is a breaking change ⇒ MINOR.
- **`InspectReport`'s `Debug` is hand-rolled (no longer derived)** to redact `payload_bytes` as `[REDACTED; N bytes]` (RULE Z-DEBUG: `Zeroizing`'s own derived `Debug` is non-redacting). All structural fields stay visible.

### Fixed

- **`decode()` no longer allocates an extra un-scrubbed entropy copy.** The old `Zeroizing::new(data)` + deref-clone into `Payload` only scrubbed the moved-from buffer while the live `Payload` got a fresh bare copy — net theater. The bytes now move straight into `Payload` (strictly fewer copies).

### Notes

- **Wire format UNCHANGED.** `ms1` encode/decode bytes + the `Payload` / `decode()` `(Tag, Payload)` shape are byte-identical (guarded by a new wire-invariant test) — downstream `mnemonic-toolkit` is a recompile-only pin bump.
- The codex32 share-string leg (`Codex32String` / `String`-backed, dormant upstream, no `Drop`) is **enumerated and deferred** (FOLLOWUP `ms-codec-share-strings-not-zeroized-encode-and-combine` stays `open`, bound to the codex32 vendor/fork decision). The reachable `Vec<u8>` share buffers stay `Zeroizing`.

## ms-cli [0.10.0] — 2026-06-21

**SemVer-MINOR — secret-memory-hygiene: intake/report/output zeroize + `RepairDetail` Debug-drop; re-pins `ms-codec =0.6.0` (cycle-15 Lane M).**

### Fixed

- **`ms inspect` / `ms repair` wrap their ms1 intake in `Zeroizing<String>`** (inspect was the lone unwrapped intake command).
- **`RepairDetail`'s chunk fields are `Zeroizing<String>`, and its `#[derive(Debug)]` is DROPPED** (no `{:?}` consumer; a derived `Debug` over the wrapped secret chunks would leak — RULE Z-DEBUG). `Clone` kept.
- **`ms verify`'s `emit_round_trip_ok` counts words off a `Zeroizing<String>` temp** instead of a bare `_mnemonic.to_string()`.
- **`--json` emit buffers carrying secret material (entropy hex / phrase / shares / ms1) are scrubbed on drop** (encode / decode / combine / split / inspect / repair) — defense-in-depth.

### Notes

- **`--help` / clap surface UNCHANGED** (zeroize is user-invisible) — no manual / GUI schema-mirror update.
- **`--json` wire shapes UNCHANGED** (the `Zeroizing` wraps are in-memory only).
- **`ms derive`'s `Xpriv` master/account remain bare** — `bitcoin::bip32::Xpriv` has no `Zeroize` (rust-bitcoin upstream); PARTIAL: lifetime-min + comment, tracked by the new `rust-bitcoin-xpriv-zeroize-upstream` FOLLOWUP. The source seed is already `Zeroizing` + mlock-pinned.

## ms-cli [0.9.0] — 2026-06-21

**SemVer-MINOR — non-English BIP-39 wordlist correctness + advisory/hygiene (constellation bug-hunt cycle-8).**

### Fixed

- **`ms derive` / `ms verify` no longer PANIC (`unreachable!`) on a valid non-English (mnem) ms1** (H4/H5). Both commands previously rebuilt the BIP-39 mnemonic from the `--language` flag (English by default), so a non-English seed either panicked or produced a WRONG fingerprint. They now decode using the **wire wordlist-language byte** carried by the ms1 payload (shared `payload_entropy_and_language` helper), so the derived master fingerprint / xpub matches the seed's actual language.
- **`CliError`'s `Debug` is hand-rolled** so a secret ms1 can no longer ride out via the inner `codex32::Error` `{:?}` rendering (L5). Mirrors the ms-codec [0.4.4] secret-withholding discipline at the CLI error-envelope layer.

### Changed

- **`--language` is now advisory for a mnem ms1.** When the flag disagrees with the wire wordlist-language byte, the commands emit a `note:` (stderr) and proceed with the **wire** language rather than honoring the flag. `verify --language` is `Option`-ized so the default no longer fabricates a spurious disagreement `note:`.
- **`ms combine --to entropy` emits a non-English-wordlist advisory** (stderr) — the recovered entropy is correct; the language byte is re-encode metadata, so the advisory flags that a downstream re-encode must restore the language (L26).

### Notes

`ms-codec` is **UNCHANGED**; the `ms-codec` exact pin stays `=0.5.0`. The wire-language fixes are ms-cli-local (decode-and-derive routing + error `Debug`). Part of the constellation bug-hunt program; companions tracked per-finding (H4/H5/L5/L26).

## ms-cli [0.8.1] — 2026-06-21

**SemVer-PATCH — dependency bump to `ms-codec =0.5.0`; inherits the cross-share polynomial-consistency check in `combine_shares`. Constellation bug-hunt cycle-4 (M6), ms-cli leg.**

### Fixed

- An inconsistent (same-id, mixed-polynomial) share set now surfaces an explicit `InconsistentShareSet` → **exit-2 `FormatViolation`** arm with an accurate message, rather than falling through the `other =>` wildcard to `BadInput` / exit 1. Inherits the actual reject from `ms-codec [0.5.0]` via the exact-pin bump. Companion: `ms-codec [0.5.0]`.

## ms-codec [0.5.0] — 2026-06-21

**SemVer-MINOR — FUNDS-SAFETY: `combine_shares` rejects a same-id mixed-polynomial share set that previously returned a SILENT WRONG secret. Beyond-BIP-93 defense-in-depth. Constellation bug-hunt cycle-4 (M6).**

### Added

- New `Error::InconsistentShareSet` (additive → MINOR).

### Fixed

- codex32 K-of-N Shamir recovery carries no digest share, and `combine_shares` previously interpolated the secret over ALL supplied shares with no truncate-to-`k` and no cross-share consistency check — so a same-id (same hrp / id / threshold / length) but DIFFERENT-polynomial share set combined to a SILENT WRONG secret with no error. `combine_shares` now recovers the secret from EXACTLY the first `k` shares (which define the polynomial), then verifies every EXTRA supplied share lies on that same polynomial (re-derived `interpolate_at(k_set, idx)` must equal the supplied share) → `Error::InconsistentShareSet` on any mismatch.

### Notes

A valid exactly-`k` combine is **bit-identical** to the prior all-shares interpolation (`k == n` → empty membership loop), and a valid `n > k` all-consistent combine recovers the same secret (every extra lies on the curve). The irreducible limit — an exactly-`k` mixed pair is undetectable, since any `k` points define a polynomial — is noted in-test. Companion: `ms-cli [0.8.1]` (inherits via the exact-pin bump).

## ms-cli [0.8.0] — 2026-06-15

**SemVer-MINOR — standardized mstring display-grouping on `ms encode` + `ms split`; default text output is now space/5 print-once (was print-twice + wrap@10). Part of the cross-constellation `display-grouping-render-strip-v1` cycle (P2).**

### Added

- **`ms encode --group-size <u16>`** (default `5`, `0` = unbroken) + **`--separator <space|hyphen|comma>`** (keyword or literal `" "|-|,`, default `space`) — insert a separator every N characters in the emitted ms1 text. SPEC §3/§5. Same two flags on **`ms split`** (applied to each share). The default `ms encode` text output is now **single line, space/5, print-once** (previously `<ms1>\n\n<chunked-form>` with a wrap@10 second block) — a default-output change, hence MINOR. `--json` ALWAYS carries the canonical **unbroken** string.
- **`ms split` print-once:** stdout carries the N share strings one per line in the flag-controlled grouped form (pipe-friendly into `ms combine -`); the human labels ("share i of n") move to **stderr**.
- **`ms combine -`→stdin:** `ms combine` gains multiline share intake from stdin (one share per line; parallel to `mk`'s `read_mk1_strings`), so `ms split | ms combine -` round-trips.
- **Separator-stripping intake everywhere:** `ms decode`/`inspect`/`repair`/`encode --hex` (via `read_input`) and `ms combine` (positional + stdin) now strip ALL whitespace + `-` + `,` (SPEC §3.2) so a grouped or unbroken card both re-ingest. (ms-codec's decode does not tolerate separators; the legacy `strip_whitespace` handled whitespace only — the net-new coverage is `-`/`,`.)
- Conformance vectors `design/display-grouping-vectors.tsv` (byte-identical copy of the toolkit canonical) + `.sha256`, CI-pinned (`sha256sum -c` in the clippy job) + a bin-crate driver test over every row.

### Removed / Changed

- **The doubling-dedup heuristic in `parse.rs::strip_whitespace` is decommissioned** — it existed to absorb the print-twice `<ms1>\n\n<chunked>` stdout piped into a decoder; print-once everywhere makes the doubling unreachable. `strip_whitespace` now plain-strips display separators (no dedup).
- `format.rs::chunked` (5/space/wrap@10) is deleted; replaced by `render_grouped` (single line, configurable separator).

### Notes

stdout text was never a declared-stable interface and `--json` is unaffected. **`ms-codec` is UNCHANGED** (the pure fns are ms-cli-local — ms-cli is bin-only; conformance test is a bin-crate `#[cfg(test)]`). The `ms-codec` exact pin stays `=0.4.4`. Cross-repo lockstep (toolkit collapse + manuals; `mnemonic-gui` schema-mirror flags + separator dropdown) lands in later phases; FOLLOWUP `display-grouping-render-strip-v1`.

## ms-codec [0.4.4] — 2026-06-12

**SemVer-PATCH (SECURITY) — `ms_codec::Error` no longer echoes secret input in `Display` or `Debug`.**

### Fixed

- ms1 strings are SECRET-BEARING (BIP-39 entropy / BIP-32 seed / xpriv). Three error-rendering paths previously embedded the raw input, leaking secret material into any log / panic / `{:?}`:
  - `Error::Codex32(_)` rendered `{:?}` of the inner `codex32::Error`, whose `InvalidChecksum { string }` carries the FULL input and `MismatchedHrp(..)` / `MismatchedId(..)` carry the share strings. A single bit-flip of a valid ms1 share → `InvalidChecksum` → the whole secret rode in the message. The `Display`/`Debug` Codex32 arm is now a manual variant match: the three input-bearing variants are intercepted explicitly and rendered structurally only (`"invalid {short|long} checksum (input withheld)"`, `"mismatched HRP across shares"`, `"mismatched ID across shares"`); the other 13 codex32 variants carry only `&'static str` / `usize` / `char` / `Case` / `Fe` / `field::Error` (≤1 echoed char) and are rendered with their safe fields.
  - `Error::WrongHrp { got }` echoed the observed HRP; a data-char→`'1'` mutation could stretch that "HRP" into a long secret prefix. `got` is now CAPPED to the first 4 chars AT CONSTRUCTION (char-counted, multibyte-safe), at all three build sites (`decode.rs`, `envelope.rs` ×2). 4 < the 8-char leak window and still carries the "you typed mk1/lnbc not ms1" diagnostic. **JSON-consumer note:** because the cap is on the stored field, the ms-cli error-envelope `details.got` value now shows at most 4 chars (it previously echoed the full observed HRP); any downstream that pinned the full `got` should expect the shortened value.
  - `#[derive(Debug)]` on `Error` (which would dump every field, including the leaky ones) is replaced by a hand-rolled `Debug` that delegates to the sanitized `Display`. This is load-bearing for downstream `#[derive(Debug)]` wrappers (toolkit `ToolkitError` / `CliError`) whose `{:?}` transitively renders this type. Not a SemVer break — the `Debug` impl is preserved; its exact output is not contractual.
- The stress-Cycle-C `ms1_no_secret_leak` fuzz oracle previously EXCLUDED `Codex32(_)` and `WrongHrp{..}` because they leaked; the exclusion is now DELETED and the oracle scans every variant — it is the permanent regression gate for this fix (90s bring-up run clean).
- **ms-cli note:** `friendly_codex32` keeps the HRP / ID strings of `MismatchedHrp` / `MismatchedId` by design — those are provenance-bounded (HRP = `"ms"`, id = 4 chars, drawn from `interpolate_at` on already-valid `Codex32String`, never the data-part), out of this cycle's `ms_codec::Error` scope.

5 red-first leak cells in `ms-codec/src/error.rs` (each asserts neither `Display` nor `Debug` carries an 8-char window of the secret); the leak-enshrining test in `decode.rs` is updated to assert the 4-char cap. No API / wire / signature change. ms-cli exact pin → `=0.4.4` (ms-cli version unchanged). Resolves `ms-codec-error-display-echoes-input` (+ its toolkit companion). Brainstorm + 2 R0 rounds: `design/BRAINSTORM_error_display_no_echo.md`, `design/agent-reports/error-no-echo-r0-round{1,2}-review.md`. **crates.io publish + toolkit pin bump pending user authorization.**

## ms-codec [0.4.3] — 2026-06-12

**SemVer-PATCH — `decode_with_correction` no longer panics on a non-`ms1` input with no `'1'` separator (char-boundary fix).**

### Fixed

- `parse_ms1_symbols` reported the observed HRP for a non-`ms1` string by slicing `lower[..len-1]`. With no `'1'` separator, `len-1` can land inside a multi-byte char → panic ("byte index N is not a char boundary"). Minimized reproducer: a single `0xaa` byte (→ U+FFFD via `String::from_utf8_lossy`). Now slices at `rfind('1')` (`'1'` is ASCII, so always a char boundary; no Unicode char's UTF-8 bytes contain `0x31`), and uses the whole string as the observed HRP when there is no separator. Only `decode_with_correction` reached the raw slice — `decode`/`inspect` were length-gated / codex32-validated first — so `ms repair` and the indel oracle inherited the panic.
- Leak-neutral: the `WrongHrp.got` echo vector is the byte-identical WITH-`'1'` path; bounding that echo is the separate `ms-codec-error-display-echoes-input` FOLLOWUP.

Found by stress-Cycle-C fuzzing (`fuzz/fuzz_targets/ms1_decode.rs`), now the regression gate (re-enabled in the `fuzz-smoke.yml` smoke matrix). 2 regression cells in `decode.rs`. No API/wire change. ms-cli exact pin → `=0.4.3` (ms-cli version unchanged). Resolves `decode-with-correction-panics-on-non-char-boundary-hrp-slice`. Plan + mini-R0: `design/PLAN_decode_with_correction_char_boundary_fix.md`, `design/agent-reports/decode-char-boundary-fix-mini-r0-round1-review.md`. **crates.io publish + toolkit pin bump pending user authorization.**

## ms-codec [0.4.2] — 2026-06-10

**SemVer-PATCH — accept all-uppercase ms1 per BIP-173 (the QR alphanumeric form); fixes a combine-side secret-leak guard bypass.**

### Fixed

- The wire layer (envelope discrimination, inspect, combine grouping) read RAW string bytes past codex32's case-folded checksum validation, so a valid all-uppercase MS1 card failed `WrongHrp { got: "MS" }`. Wire extraction now canonicalizes the owned copy (lowercase) — codex32 has already enforced consistent case + a valid checksum upstream, so this is canonical-form normalization, not case-laundering (mixed-case still dies as `InvalidCase` before any of this). Pristine uppercase cards now decode, inspect, repair (`decode_with_correction`'s clean-codeword pass-through), and combine.
- **SECURITY (combine guard restored):** an all-uppercase secret-at-`S` card bypassed the `SecretShareSuppliedToCombine` guard (raw `b's'` compare missed `b'S'`) and — in a uniform-uppercase same-id set — codex32's index-match short-circuit RETURNED THE SECRET PAYLOAD from `combine_shares`. The canonicalized fields restore the guard; pinned by a red-first test that demonstrated the leak.
- Mixed-case SETS now combine (one consistently-uppercase share among lowercase): `combine_shares` re-canonicalizes each share after its first parse and hands the canonical vector to interpolation (codex32's cross-share hrp/id compares are raw); recovered output is lowercase.
- A true wrong-HRP error now reports the canonicalized form (`got: "xs"` for `XS1…`).

10 new cells (ms-codec `uppercase_envelope.rs` ×9 + an ms-cli CI-visible decode cell — CI runs only `-p ms-cli`). Wire emission unchanged (lowercase). ms-cli exact pin → `=0.4.2` (ms-cli version unchanged). Resolves `ms1-envelope-uppercase-bip173` (companion of toolkit v0.53.3 / audit M11). Plan + 3 R0 rounds + impl review: `design/PLAN_ms1_envelope_uppercase.md`, `design/agent-reports/ms1-uppercase-*.md`.

## ms-codec [0.4.1] — 2026-06-10

**SemVer-PATCH — `combine_shares` rejects (no longer aborts on) a non-standard-length Entr share set.**

### Fixed

- `dispatch_payload`'s `Entr` (`0x00`) arm now calls `validate()`. A **valid-checksum but non-standard-length** Entr share set (entropy length ∉ {16,20,24,28,32}) recovered via `combine_shares` previously returned an *unvalidated* payload, and `ms combine --to phrase` / `ms decode` then **panicked** inside `bip39::from_entropy_in(...).expect(...)` (exit 101). The Entr arm now returns `Error::PayloadLengthMismatch`, so the CLI surfaces a clean error instead of aborting. Encode path unaffected (validates up front); no new error variant, no API/wire change. `ms-cli` is unchanged (inherits the fix via the `ms-codec` bump). Resolves audit-2026-06-10 finding `combine-no-length-validation-panic` (I9). See `crates/ms-codec/CHANGELOG.md`.

## ms-cli [0.7.0] — 2026-06-03

**SemVer-MINOR — `ms split` / `ms combine` (K-of-N codex32 shares).**

### Added

- **`ms split [--phrase|--hex] -k <K> -n <N> [--language] [--json]`** — split a secret into N codex32 shares (any K recombine); a non-English `--phrase` produces `mnem` shares so the wordlist language survives the split. Output is private-key-material (the share *set* is secret-equivalent).
- **`ms combine <share>... [--to phrase|entropy|ms1] [--json]`** — recombine ≥K shares into the recovered secret (phrase in the on-wire language for mnem). Surfaces the codex32/share error taxonomy (below-threshold, mismatched id/threshold/length, repeated index, secret-share-supplied).
- **`ms inspect` of a lone share** is now first-class (reports `kind: share` + threshold/id/index, exit 0) rather than a decode failure.

### Changed

- `ms decode` of a threshold∈2..9 string now exits 2 `IsShareNotSingleString` (directing to `ms combine`), replacing the v0.1 `ThresholdNotZero`. Re-pins `ms-codec` to `=0.4.0`.

## ms-codec [0.4.0] — 2026-06-03

See `crates/ms-codec/CHANGELOG.md` [0.4.0]: `Threshold` + `encode_shares`/`combine_shares` (K-of-N for entr AND mnem), threshold-field share dispatch, `0x01` unallocated, byte-identical v0.1/mnem single-strings.

## ms-cli [0.6.0] — 2026-06-01

**SemVer-MINOR — `ms` records the BIP-39 wordlist language on the wire for
non-English seeds.** Fixes the long-standing §6.3 non-English-seed footgun: a
non-English mnemonic backed up as `ms1` previously lost which wordlist
regenerates it (entropy alone is language-agnostic; the seed is PBKDF2 over the
language-specific string).

### Added

- **`ms encode` auto-routes a non-English `--phrase` to the new `mnem` payload**
  (records `--language` on the wire). English phrases and `--hex` input stay
  byte-identical `entr` — no wire change for the existing common case.
- **`ms decode` of a `mnem` string emits the phrase in the on-wire language.**
  The wire language is authoritative: if `--language` is supplied and disagrees,
  the wire wins and a stderr `note:` reports the override (exit 0). `entr` decode
  is unchanged (English default + the existing DEFAULT annotation).
- **`ms inspect` reports `kind: mnem` + `language: <name>`** (text and `--json`)
  and recognizes the `0x02` prefix + `mnem` lengths as valid.

Re-pins `ms-codec` to `=0.3.0` (the `mnem` payload kind).

## ms-codec [0.3.0] — 2026-06-01

See `crates/ms-codec/CHANGELOG.md` [0.3.0]: new `Payload::Mnem` (`0x02` prefix,
byte-aligned `[0x02][language][entropy]`), `package`/`discriminate` carry the
typed `Payload`, length-gate bound to kind, `InspectReport.kind`/`language`. The
v0.1 `entr` path is byte-identical.

## ms-cli [0.5.1] — 2026-05-31

### Added
- **Output-type stderr advisory (constellation cycle B, Phase 1).** `ms encode`/`ms decode` (BIP-39 entropy = private key material) and `ms repair` now emit `warning: stdout carries private key material (can spend) …`; `ms derive` (public derivation) emits `note: stdout is watch-only …`. Byte-identical wording to `mnemonic`'s advisory (cross-repo parity test). Replaces the prior `ms repair` "secret material on stdout" line. stderr-only.

## ms-cli [0.5.0] — 2026-05-31

**SemVer-MINOR — new `ms derive` subcommand: read-only public derivation (master fingerprint + account xpub).** Theme B piece #3 of the m-format constellation (after `mk derive`/`mk address` and `mnemonic addresses`). `ms` could recover the BIP-39 entropy (`ms decode`) but not produce the **master fingerprint** — the cheapest "did I recover the RIGHT seed?" verification oracle. `ms derive` fills that.

- **`ms derive [<ms1>] [--hex|--phrase] [--template] [--account] [--network] [--passphrase|--passphrase-stdin] [--language] [--json]`** — always emits the master fingerprint; with `--template` (bip44/49/84/86) also an account xpub at `m/<purpose>'/<coin>'/<account>'`. **PUBLIC outputs ONLY** — no master seed, root xprv, or private keys on stdout, no signing (a user wanting the xprv uses the toolkit's `mnemonic convert`).
- **The wordlist language is load-bearing here:** the BIP-39 seed = PBKDF2 over the language-specific mnemonic string, so the master fingerprint/xpub depend on `--language` — `ms derive` carries `ms decode`'s "DEFAULT" annotation (stdout + stderr) when `--language` is omitted.
- Adds `bitcoin = "0.32"` to ms-cli (the derivation spine: seed → master xpriv → fingerprint / account xpub). `--passphrase`/`--passphrase-stdin` is ms-cli's first passphrase channel (single-stdin guard); inline secrets get a new argv-leak advisory. ms-codec unchanged at 0.2.1.
- Lockstep: manual `43-ms.md` + GUI `mnemonic-gui/src/schema/ms.rs` (+ backfilled the never-mirrored `repair`) + toolkit ms-cli pin.

## ms-cli [0.4.1] — 2026-05-23

**SemVer-PATCH — process argv-hardening (`PR_SET_DUMPABLE`).** `ms` now calls `prctl(PR_SET_DUMPABLE, 0)` at the top of `main()` (Linux; no-op elsewhere), making `/proc/$PID/` unreadable to OTHER non-root UIDs and disabling core dumps — so a secret passed inline on argv can no longer be harvested by another user via `/proc/$PID/cmdline` or a core file. Residual same-UID window documented + accepted. New `process_hardening` module (`libc` already a dep). Part of the m-format constellation argv-hardening rollout (mnemonic-toolkit v0.34.7 + md-cli v0.6.1 + mk-cli v0.4.2). Tracked via the toolkit's `argv-overwrite-after-parse` FOLLOWUP closure.

## ms-cli [0.3.0] — 2026-05-13

v0.9.0 cross-repo Cycle B (`mlock(2)` page-pinning infrastructure), Phase
3b + Phase E rollup for ms-cli. Companion to `mnemonic-toolkit-v0.10.0`.
Cycle SPEC at `mnemonic-toolkit/design/SPEC_secret_memory_hygiene_v0_9_B.md`;
cross-repo audit matrix at
`mnemonic-toolkit/design/agent-reports/v0_9_B-secret-memory-hygiene-matrix.md`.

No user-facing CLI surface change: no flag additions or removals; exit
codes unchanged; JSON schemas unchanged. mlock soft-failures (if any)
emit a 2-line stderr summary at end-of-process per Cycle B SPEC §6 G2.5.

### Added (Phase 3b — mlock inline-copy + Site 5 + main wire)

- New `src/mlock.rs` (538 LOC): inline copy of toolkit's `mlock` module
  surface per SPEC §5 + §6 G6 ("fork-and-document-pattern over
  shared-crate-extraction"; constellation stays at 4 crates). Surface:
  `pin_pages_for(buf: &[u8]) -> PinnedPageRange` slice-fn primitive
  (Fix-B-only; no wrapper type), `PinnedPageRange { start, page_count }`
  + munlock-on-Drop, `MlockState` process-static singleton with
  `failure_count` + `total_bytes_unlocked` + `first_errno` aggregation,
  `report_at_exit()` end-of-process 2-line stderr emitter, `#[cfg(test)]`
  `FailMode` injection harness (`MNEMONIC_TEST_MLOCK_FAIL_MODE` env var
  with `eperm` / `enomem` / `einval` / `off` modes).
- Site 5 pin: `parse::read_stdin()` adds
  `let _entropy_pin = crate::mlock::pin_pages_for(buf.as_bytes());`
  immediately after the read returns (`parse.rs:65`); pin scope-bound to
  the buffer's lifetime.
- `main.rs`: `mlock::report_at_exit()` call before exit (mirrors
  toolkit's main-wire).
- New `libc = "0.2"` dep.

### Added (PE — release rollup)

- `.github/workflows/rust.yml` (NEW): first Rust CI workflow for ms-cli
  (ms-codec has its own separate workflow). Jobs: `test` (Ubuntu + macOS
  matrix with `ulimit -l 65536` on Linux; cargo test + 3 fault-injection
  steps for G2.1 eperm + G2.3-debug einval + G2.4 off control),
  `test-release-mlock-einval` (Linux release build; SPEC §6 G2.3 release
  branch), `miri` (Ubuntu nightly; SPEC §6 G4.b),
  `clippy --all-targets -- -D warnings`, `g6-invariant` (SPEC §6 G6
  cross-repo inline-copy invariant; checks out toolkit at master and
  asserts normalized `mlock.rs` byte-equal).
- `tests/mlock_g6_invariant.rs` (NEW): SPEC §6 G6 enforcement. Reads
  ms-cli's `mlock.rs` and toolkit's `mlock.rs`, normalizes both
  (strip `//`, `///`, `//!` comment lines at start-of-trimmed-line;
  preserve `use` statements + `#[cfg]` attributes), and asserts
  byte-equal + name-export parity against a static MANIFEST (14
  top-level items). Sibling-repo path discovery via `SIBLING_REPO_PATH`
  env var with adjacent-dir relative fallback for local-dev.

### Cycle review history (ms-cli participation)

- Phase 3b: R1 Opus 0C/0I cross-repo CLEAR
  (`mnemonic-toolkit/design/agent-reports/v0_9_B-phase-3b-r1.md`).

### Tests

- 2 new G6 invariant tests in `tests/mlock_g6_invariant.rs`.
- mlock module's `g2_*` `#[ignore]`-gated subprocess tests reachable via
  `--include-ignored` per workflow steps.
- All pre-existing ms-cli tests green.

### What didn't change

- ms1 wire format unchanged (Cycle B is functionally transparent —
  SPEC §6 G7).
- ms-codec dep exact-pin: `=0.1.3` (no Cycle B work in ms-codec).
- v0.2.x → v0.3.x bump tracks the cycle-major axis (per Cycle B SPEC
  §4 PE), not a breaking change in the SemVer sense — there is no
  public-API surface in a binary-only crate.

## ms-cli [0.2.2] — 2026-05-13

v0.9.0 cross-repo Cycle A (OWNED-buffer secret-memory hygiene), Phase E
patch bump for ms-cli. No user-facing API change (no flag additions /
removals; exit codes unchanged; JSON schemas unchanged).

### Added (zeroize discipline; internal-only)

- New `zeroize = "1.8"` dep.
- `EncodeArgs::phrase`, `EncodeArgs::hex`, `VerifyArgs::phrase` clap-field
  rows now consume + immediately wrap: `Zeroizing::new(std::mem::take(...))`
  at `run()` entry, so the clap-resident `String` buffer is scrubbed on
  drop.
- `parse::read_phrase_input` returns `Result<Zeroizing<String>>`;
  `parse::read_stdin` uses `Zeroizing<String>` for its raw read buffer.
- `cmd/encode::run`, `cmd/decode::run`, `cmd/verify::run` use
  `Zeroizing<Vec<u8>>` / `Zeroizing<String>` typed locals for entropy
  and phrase transits. `Payload::Entr` consumer side wraps per the
  ms-codec caller-wrap contract.
- New lint `tests/lint_zeroize_discipline.rs` enumerates 10 ms-cli
  OWNED-buffer rows + per-row evidence anchors.

### Internal (workspace-internal dep bump)

- `ms-codec` exact-pin: `=0.1.2` → `=0.1.3` (companion lockstep release).

### Known third-party residue

- `bip39::Mnemonic` interior buffer is not zeroize-aware
  (FOLLOWUP `rust-bip39-mnemonic-zeroize-upstream`, tier `external`).
  SAFETY-anchor doc-comments at every Mnemonic call site in
  `cmd/encode.rs`, `cmd/decode.rs`, `cmd/verify.rs`.

### Tests

- 10 ms-cli OWNED-buffer rows enumerated in `lint_zeroize_discipline.rs`.
- All pre-existing ms-cli tests green on the rebased Phase 2 work.

## ms-codec [0.1.3] — 2026-05-13

v0.9.0 cross-repo Cycle A (OWNED-buffer secret-memory hygiene), Phase E
patch bump for ms-codec. Cycle SPEC at
`mnemonic-toolkit/design/SPEC_secret_memory_hygiene_v0_9_0.md`; cross-repo
audit matrix at `design/agent-reports/v0_9_0-secret-memory-hygiene-matrix.md`
(sibling) and the toolkit canonical matrix.

### Added (zeroize discipline; no library API change)

- New `zeroize = "1.8"` dev-equivalent dep (in workspace toolchain via
  `ms-cli`).
- Internal `Zeroizing<Vec<u8>>` local-wrap discipline in `envelope::package`,
  `envelope::discriminate`, and `decode::decode`. Drop-time scrub on
  every intermediate `Vec<u8>` that carries `Payload::Entr` bytes.
- `payload.rs` doc-comment block locks the public-API caller-wrap
  contract: callers of `decode()` MUST wrap the returned
  `Payload::Entr(Vec<u8>)` in `Zeroizing::new(...)` to inherit
  drop-time scrub.
- New lint `tests/lint_zeroize_discipline.rs` enumerates 4 ms-codec
  OWNED-buffer rows + their per-row evidence anchors.

### What didn't change

- ms1 wire format unchanged.
- Public API surface unchanged (`Payload::Entr(Vec<u8>)` shape preserved;
  widening to `Zeroizing<Vec<u8>>` is a breaking change deferred per
  SPEC §3 OOS-public-payload — FOLLOWUP `ms-codec-payload-zeroize-public-api`).
- v0.1 → v0.2 migration contract unchanged.

### Known third-party residue

- `codex32::Codex32String` internal buffer is not zeroize-aware
  (FOLLOWUP `rust-codex32-zeroize-upstream`, tier `external`).

### Tests

- 4 OWNED-buffer rows + parametric evidence cells in
  `lint_zeroize_discipline.rs`.
- Existing 59 cells (52 pre-Cycle-A + 7 from v0.8.0 cycle) all green
  on the rebased Phase 2 work.

## ms-cli [0.2.1] — 2026-05-12

### Fixed

- `ms --version` and `ms --help` now exit `0` instead of `64`. The
  v0.2.0 `fn main()` mapped every `Cli::try_parse()` `Err` to
  `ExitCode::from(64)`, but clap returns `Err` for two non-error
  terminations as well — `ErrorKind::DisplayVersion` (`--version`)
  and `ErrorKind::DisplayHelp` (`--help`). The output already
  prints to stdout in those cases; the canonical Unix convention
  is exit 0. The fix branches on `e.kind()` and returns
  `ExitCode::SUCCESS` for the two display variants, preserving the
  SPEC §6 carve-out (exit 64 instead of clap's default 2, so 2
  stays reserved for ms1 format violations) for real parse errors.
  Discovered during `bg002h/mnemonic-gui` v0.2.0 release prep
  (companion: `bg002h/mnemonic-gui`).
- Two new regression cells in `tests/exit_codes_table.rs`:
  `version_flag_exits_zero_and_prints_version` and
  `help_flag_exits_zero_and_prints_help`.
- `cargo fmt` applied to `src/main.rs` — the rustfmt-preferred
  shape for the new `match e.kind()` arm uses a block body when
  the `|` pattern needs to wrap.

## ms-cli [0.2.0] — 2026-05-12

### What's new

- New `ms gui-schema` subcommand emits SPEC §7 JSON describing the CLI's flag surface (subcommand list, flag names, `required`, `kind`, dropdown `choices`, positionals). Consumed by the [`bg002h/mnemonic-gui`](https://github.com/bg002h/mnemonic-gui) schema-mirror CI gate (v0.2 Phase C). Companion: `bg002h/mnemonic-gui` `FOLLOWUPS.md` entry `mnemonic-gui-schema-mirror`.
- Implementation walks `clap::CommandFactory::command()` reflection — JSON stays in lockstep with `Cli` automatically; the GUI's mirror gate catches drift.
- Intentionally lossy: complex GUI `FlagKind` variants map to `"text"` upstream and are hand-overridden in the GUI schema file after JSON-bootstrap import. `"boolean"` is produced for `SetTrue` / `SetFalse` / `Count` actions; `"dropdown"` is produced when `Arg::get_possible_values()` is non-empty.

### What didn't change

- All 5 v0.1 subcommands (`encode`, `decode`, `inspect`, `verify`, `vectors`) keep their flag surface, exit codes (0/1/2/3/4/64), and `--json` schemas verbatim.
- Wire format (ms1) is unchanged — `ms-codec` is unaffected at `=0.1.1`.

### Tests

11 new integration tests in `tests/gui_schema_emits_spec_v7_json.rs` covering: exit-0, JSON-parseable, `version == 1`, `cli == "ms"`, `encode`/`decode`/`verify` subcommands present, `encode --phrase` / `--hex` flags, `--language` dropdown with hyphenated `chinese-simplified` / `chinese-traditional` (not `simplifiedchinese`), `--json` boolean kind across subcommands, `vectors --pretty` boolean, `inspect` surface. The v0.1 test surface (77 tests) is preserved.

## ms-cli [0.1.0] — 2026-05-04

### What's new

- Initial release. Companion CLI to ms-codec v0.1.0.
- 5 subcommands: encode, decode, inspect, verify, vectors.
- Phrase-first encode (`--phrase` headline; `--hex` escape hatch); structured `--json` output mode across all commands.
- Strip-whitespace stdin uniform across commands — handles pipe round-trip, engraver-typed-back chunked form, and copy-paste artifacts with one mechanism.
- BIP-39 wordlist enforcement: 10 wordlists supported via `--language` (default `english` with non-suppressible stderr warning surfacing the SPEC §6.3 hazard).
- Exit codes per SPEC §6: 0/1/2/3/4 (verify round-trip mismatch is its own exit code) plus 64 for clap usage errors (overrides clap's default 2 to keep ms1 format violations distinct).
- Engraving-friendly stdout: encode emits `<ms1>\n\n<chunked-form>` (5-char groups, 10/line max, never mid-chunk).
- `verify --phrase` round-trip check: useful for engraver-typed-back proofreading. Phrases never echoed to output (secrets discipline).

### Tests

77 tests across the surface: 29 unit (Phase 1 modules) + 48 integration (`assert_cmd`). cargo build / clippy --all-targets -D warnings / fmt --check all clean.

## ms-codec [0.1.2] — 2026-05-13

v0.8.0 cross-repo BIP-vector adoption cycle, Phase 2. Cycle SPEC at
`mnemonic-toolkit/design/SPEC_test_vector_audit_v0_8_0.md`; per-phase
review at `design/agent-reports/v0_8_0-phase-2-bip93-corpus-r1.md`.

### Added (tests-only; no library API change)

- `tests/bip93_inline_vectors.rs` — full BIP-93 §Test Vectors inline
  corpus pin. 5 valid cells (§93.1–.5: 16-byte / 16-byte / 16-byte /
  32-byte / 64-byte master seeds across k=0 / k=2 / k=3 + long-codex32
  shapes); 1 parametric cell asserting all 64 BIP-93 §Invalid entries
  are rejected by `rust-codex32 =0.1.0`; 1 invariant cell guarding the
  invalid-corpus count.
- `design/agent-reports/v0_8_0-bip-test-vector-audit-matrix.md` — v0.8.0
  successor to the v0.7.1 matrix. Cross-cites the toolkit hub matrix +
  sibling-repo matrices.
- `design/FOLLOWUPS.md` — `bip-vector-adoption-v0_8` (cycle companion)
  and `bip93-invalid-corpus-granular-error-pin` (deferred future
  tightening).

### Corrected

- v0.7.1 audit matrix footnote claimed BIP-93 §Invalid has "42
  strings"; live count via `gh api repos/bitcoin/bips/contents/bip-0093.mediawiki`
  is 64. Source-of-truth corrected at v0.8.0; v0.7.1 matrix carries a
  SUPERSEDED header with forward-pointer.

### What didn't change

- ms1 wire format unchanged.
- Public API surface unchanged.
- v0.1 → v0.2 migration contract unchanged.
- All pre-existing ms-codec tests still pass; +7 cells from this
  cycle → 59 ms-codec total at v0.1.2.

## ms-codec [0.1.0] — 2026-05-03

### What's new

- Initial release. Reference implementation of the **ms1** backup format (HRP `ms`) for BIP-39 entropy.
- Wire format: BIP-93 codex32 used directly via Andrew Poelstra's `rust-codex32 = "=0.1.0"` (CC0). No fork.
- v0.1 payload kind: `entr` (BIP-39 entropy, 16/20/24/28/32 B = BIP-39 word counts {12, 15, 18, 21, 24}).
- v0.1 emitted strings: 50/56/62/69/75 chars (short codex32 checksum only).
- Public API: `encode(Tag, &Payload) -> Result<String>`, `decode(&str) -> Result<(Tag, Payload)>`, `inspect(&str) -> Result<InspectReport>`.
- `Tag::ENTR` const; `Payload::Entr(Vec<u8>)`; `InspectReport` for debugging.
- Decoder applies the full SPEC §4 validity rule set (10 rules); encoder mirrors the reserved-not-emitted-tag rejection (SPEC §3.5.1).
- v0.2 K-of-N share-encoding migration designed up-front via the `0x00` reserved-prefix byte; v0.1 strings remain forward-readable by v0.2 decoders. See [`MIGRATION.md`](MIGRATION.md).
- `Payload`, `PayloadKind`, `Error`, `InspectReport` are `#[non_exhaustive]` from day 1 to allow semver-minor variant additions.
- `Tag` field is private; construction via `try_new` (alphabet-validated) or `from_raw_bytes` (tooling-only).

### What didn't change

(N/A — initial release.)

### Migration notes

(N/A — initial release. See [`MIGRATION.md`](MIGRATION.md) for the planned v0.1 → v0.2 contract.)

### Tests

- 50 tests across all targets: 28 unit + 1 doc-test (Quickstart) + 10 negative + 5 round-trip proptests + 2 forward-compat + 3 BIP-39 integration + 1 vector-corpus replay.
- `cargo build`, `cargo clippy --all-targets -D warnings`, `cargo fmt --check` all clean.

### Wire-format SHA pin

The canonical test vectors at `crates/ms-codec/tests/vectors/v0.1.json` are SHA-256-pinned at this release. Subsequent corpus changes that alter the SHA require a SemVer minor bump per the pre-1.0 breaking-change-axis convention.

```text
sha256(crates/ms-codec/tests/vectors/v0.1.json) = f8d671f543101a4b90fd028126aef66958ff4050e38a32baa48ff298cdf2901a
```

## Unreleased

(none)
