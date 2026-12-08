# FIX-ms-hashlock-out-pins-1208: pin the `hashlock --out` value naming (secret row 497, test-only)

Model: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08. Author of this FIX document (not the coordinator).
Base: `origin/master` 90506db (ms-cli 0.24.0). Branch `fix/ms-hashlock-pins-1208`; worktree
`/scratch/cache/fix-ms-hashlock-pins-1208/wt` (handed on to the builder).
Binding source: coordinator `agent-reports/architect-secret-rest-1208.md` section "Q9" (the ruling is the fix). Row text:
coordinator `status/secret-criticals.md` row `rv-ms53-hashlock-out-echo-unpinned` (grade I).
Pattern: `design/FIX_ms_single_print.md`.

## 0. Ruling and scope

The row: under `hashlock --out <an ms1-shaped value>` the stderr card used to print the `--out` value (the path) on
two lines. ms#53 (f5ed4568) fixed the behaviour; no test pins it. Q9 rules four pin tests close the row. No production
code changes; no holder-visible text changes.

Cited lines, checked at 90506db:

- `crates/ms-cli/src/cmd/hashlock.rs:540@90506db`: `.map(|p| crate::argv_guard::bare_path("--out", p));` feeds `out`,
  the `{p}` of card line 1 (`hashlock.rs:541-560@90506db`, the four `THE PREIMAGE ...` / `THIS CARD CARRIES ...` arms).
- `crates/ms-cli/src/cmd/hashlock.rs:609@90506db`: `crate::argv_guard::bare_path("--out", p)` in the `(Some(p), true)`
  arm of `ms1_line` (`written to {} and in the JSON (preimage_ms1)`).
- `crates/ms-cli/src/cmd/hashlock.rs:611@90506db`: `(Some(p), false) => format!("written to {}", crate::argv_guard::bare_path("--out", p)),`.
- `crates/ms-cli/src/argv_guard.rs:746-748@90506db`: `bare_path` returns the warned name
  `the {flag} value (argument {n}, {len} characters)` (`argv_guard.rs:732-735@90506db`) when the value was warned,
  else `p.display()`.
- No test pins it: `grep -rn "hashlock_out_value\|argv_ms1_hashlock" crates/` at 90506db finds only
  `argv_ms1_hashlock_taken_verb_answers` (`crates/ms-cli/tests/ms_argv_accept_warn.rs:220@90506db`).
- The row's older citation `hashlock.rs:546-558,607-608@f4b93cf` moved to 540, 609, 611 at 90506db (the Q9 SECRET line
  already cites 90506db).

Status of the item: still open (test-only).

## 1. Spec delta

None. No spec sentence and no holder-visible text changes (refusal, warning, help, card, manual). The pinned texts are
the ones `hashlock.rs` prints at 90506db.

DECIDED marks: none needed (no new wording, no exit code, no order choice; the ruling fixes names, args and
expected lines).

Proposed `design/WORDING_REVIEW.md` rows: none (no new wording).

## 2. Manual lockstep

None: test-only, no flag or printed-text change. The toolkit manual chapter `43-ms.md` and mnemonic-gui's ms schema
mirror are untouched.

## 3. Production changes

None.

## 4. Tests that change (the RED rows)

One file: `crates/ms-cli/tests/ms_argv_accept_warn.rs`, appended after its last test (`ctl_plain_paths_keep_quoted_form`,
ending at line 733@90506db). It reuses the file's `S` (`:15`, a 50-character all-zero ms1 entr string), `run_in` (`:26`),
`wn` (`:64`) and `assert_no_value` (`:135`). No existing test changes.

Added: helper `hashlock_out_row(args, stdin, n, line1, ms1_line)` and constant `H32` (64 hex zeros and a newline). The
helper runs `ms` in a fresh tempdir and asserts: exit 0; stderr starts with `wn(n, 50)`; stderr contains
`line1` with `{P}` replaced by `the --out value (argument {n}, 50 characters)`, then a newline; stderr contains
`preimage (ms1):  ` + `ms1_line` (same replacement), then a newline; `assert_no_value(&r, &[S, &S[..10]]);` (also the 10-character prefix `ms10entrsq`; the preimage ms1 under --json starts `ms10hash`, so it cannot match).
the file named S exists in the tempdir.

| Row (test name) | argv after `ms` | stdin | n | line 1 (`{P}` = the named value) | ms1 line |
|---|---|---|---|---|---|
| `argv_ms1_hashlock_out_value_named_text` | `hashlock --hex - --kind sha256 --out S` | `H32` | 7 | `THE PREIMAGE -- the secret -- is in {P}, not on this card. stdout carries only the public digest.` | `written to {P}` |
| `argv_ms1_hashlock_out_value_named_json` | `hashlock --hex - --kind sha256 --out S --json` | `H32` | 7 | `THE PREIMAGE -- the secret -- is in {P} and in the JSON on stdout, not on this card.` | `written to {P} and in the JSON (preimage_ms1)` |
| `argv_ms1_hashlock_out_value_named_random` | `hashlock --random --kind sha256 --out S` | none | 6 | `THE PREIMAGE -- the secret -- is in {P}, not on this card. stdout carries only the public digest.` | `written to {P}` |
| `argv_ms1_hashlock_out_value_named_phrase_record` | `hashlock --hashlock-phrase-stdin --kind sha256 --emit-record --out S` | `orchid tunnel marble seven` + newline | 7 | `THE PREIMAGE -- the secret -- is in {P}. THIS CARD CARRIES THE PHRASE RECORD -- also secret. stdout carries only the public digest.` | `written to {P}` |

No `--allow-argv-secret` (`--out` is not a guarded flag). Test data: the all-zero public value and a test phrase; no
real secret.

Add two rows: `argv_ms1_hashlock_out_value_named_exists` (`hashlock --random --kind sha256 --out S` with S pre-created holding `old\n`; exit 8; stderr starts with `wn(6, 50)` and ends with `error: the --out value (argument 6, 50 characters) already exists; a --random preimage will not overwrite it (choose another file, or move the old one first)\n`; S absent on both streams; the file still holds `old\n`) and `argv_ms1_hashlock_out_value_named_stdout_alias` (same argv, stdout opened on the file S in the tempdir; exit 8; stderr starts with `wn(6, 50)` and contains `error: the --out value (argument 6, 50 characters) and standard output are the same file`; S absent; the file still empty).

Optional third row `argv_ms1_hashlock_out_value_named_write_failure` (read-only dir 0500, `--hex - --out S`, exit 32, stderr ends `ms: cannot write the output: the --out value (argument 7, 50 characters): Permission denied (os error 13). Nothing was written.\n`). r8_4 already pins out.rs:79 on `encode`, so this row only adds a hashlock-specific pin of the same line.

The exact test text is the architect's `/scratch/cache/arch-secrest/logs/ms-scratch.patch` (applies cleanly to
90506db) AFTER `cargo fmt --all`: the patch as written fails `cargo +1.95.0 fmt --all -- --check` (CI job `fmt`,
`.github/workflows/rust.yml:104@90506db`) on two `assert!` calls and the final `assert!` in the helper. The formatted
version (79 added lines) is saved at `design/FIX_ms_hashlock_out_pins.tests.patch` (it supersedes `tests-fmt.patch`); the builder
applies that one (or applies the architect's and runs `cargo fmt --all`; the result is identical).

## 5. RED and GREEN runs (test-only: two plants, then unmodified master)

The behaviour is already fixed, so RED is shown by planting the old echo back. Each plant, alone, makes all four pins
fail; unmodified master passes them. Environment for every run below: worktree above, `cargo 1.85.0 (d73d2caf9
2024-12-31)`, `PATH=$HOME/.cargo/bin:$PATH`, `CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only
CARGO_PROFILE_TEST_DEBUG=line-tables-only`, `TMPDIR=/scratch/cache/tmp/fix-ms-hashlock-pins-1208`, `. ~/bin/jobserver-env`,
`env -u DISPLAY -u WAYLAND_DISPLAY build-at-const-path`. Command (the same for all three runs):

    cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -p ms-cli --test ms_argv_accept_warn -E 'test(argv_ms1_hashlock_out_value_named)'

(The GREEN-on-master run omitted `--no-fail-fast`; it had nothing to fail.) Logs: `/scratch/cache/fix-ms-hashlock-pins-1208/logs/`.

Plant diffs: `/scratch/cache/fix-ms-hashlock-pins-1208/logs/plant1.diff`, `/scratch/cache/fix-ms-hashlock-pins-1208/logs/plant2.diff`, `/scratch/cache/rv-ms-hashlock-fixdoc/logs/plant3.diff` and `/scratch/cache/rv-ms-hashlock-fixdoc/logs/plant6.diff`. With the seven pins the GREEN line is `7 tests run: 7 passed, 35 skipped`.

### 5a. GREEN on unmodified master (tests added as a scratch change), `green-master.log`

    PASS [   0.005s] (1/4) ms-cli::ms_argv_accept_warn argv_ms1_hashlock_out_value_named_json
    PASS [   0.005s] (2/4) ms-cli::ms_argv_accept_warn argv_ms1_hashlock_out_value_named_text
    PASS [   0.006s] (3/4) ms-cli::ms_argv_accept_warn argv_ms1_hashlock_out_value_named_random
    PASS [   0.015s] (4/4) ms-cli::ms_argv_accept_warn argv_ms1_hashlock_out_value_named_phrase_record
    Summary [   0.015s] 4 tests run: 4 passed, 35 skipped

### 5b. Plant P1: `hashlock.rs:540`, `plant1.log` (exit 100)

    -            .map(|p| crate::argv_guard::bare_path("--out", p));
    +            .map(|p| p.display().to_string());

    FAIL (1/4) argv_ms1_hashlock_out_value_named_json  panicked at ms_argv_accept_warn.rs:745:5:
      THE PREIMAGE -- the secret -- is in ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f and in the JSON on stdout, not on this card.
    FAIL (2/4) argv_ms1_hashlock_out_value_named_random  panicked at ms_argv_accept_warn.rs:745:5:
      THE PREIMAGE -- the secret -- is in ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f, not on this card. stdout carries only the public digest.
    FAIL (3/4) argv_ms1_hashlock_out_value_named_text  panicked at ms_argv_accept_warn.rs:745:5:
      THE PREIMAGE -- the secret -- is in ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f, not on this card. stdout carries only the public digest.
    FAIL (4/4) argv_ms1_hashlock_out_value_named_phrase_record  panicked at ms_argv_accept_warn.rs:745:5:
      THE PREIMAGE -- the secret -- is in ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f. THIS CARD CARRIES THE PHRASE RECORD -- also secret. stdout carries only the public digest.
    Summary [   0.015s] 4 tests run: 0 passed, 4 failed, 35 skipped

Each fails on the line-1 assertion (line 745 of the unformatted patch) because the card prints the value itself.

### 5c. Plant P2: `hashlock.rs:609` and `:611`, `plant2.log` (exit 100)

    -                crate::argv_guard::bare_path("--out", p)
    +                p.display().to_string()
    ...
    -            (Some(p), false) => format!("written to {}", crate::argv_guard::bare_path("--out", p)),
    +            (Some(p), false) => format!("written to {}", p.display()),

    FAIL (1/4) argv_ms1_hashlock_out_value_named_json  panicked at ms_argv_accept_warn.rs:751:5:
      preimage (ms1):  written to ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f and in the JSON (preimage_ms1)
    FAIL (2/4) argv_ms1_hashlock_out_value_named_text  panicked at ms_argv_accept_warn.rs:751:5:
      preimage (ms1):  written to ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
    FAIL (3/4) argv_ms1_hashlock_out_value_named_random  panicked at ms_argv_accept_warn.rs:751:5:
      preimage (ms1):  written to ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
    FAIL (4/4) argv_ms1_hashlock_out_value_named_phrase_record  panicked at ms_argv_accept_warn.rs:751:5:
      preimage (ms1):  written to ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
    Summary [   0.015s] 4 tests run: 0 passed, 4 failed, 35 skipped

Each fails on the ms1-line assertion (line 751) because that line prints the value itself.

### 5d. Restored

After P2 the source was restored (`git checkout -- crates/ms-cli/src/cmd/hashlock.rs`); the whole
`ms_argv_accept_warn` binary then ran `39 tests run: 39 passed, 0 skipped` (`green-restored.log`). With the formatted
tests: `cargo +1.95.0 fmt --all -- --check` exit 0; `cargo clippy --locked -p ms-cli --all-targets -- -D warnings`
exit 0 (`clippy.log`). The scratch test was then removed; the worktree is at 90506db plus this document.

### 5e. Plant P3 (RED rows)

RED: plant P3 (out.rs:92 and :103 `flag_path("--out", path)` -> `format!("--out {}", path.display())`).

Expected: `7 tests run: 4 passed, 3 failed`.

### 5f. Plant P6 (I2): one line after hashlock.rs:615

`if let Some(p) = args.out.as_deref() { let s = p.display().to_string(); writeln!(stderr, "file:            {}...", &s[..s.len().min(20)]).ok(); }`

Expected: `7 tests run: 3 passed, 4 failed` (`stderr echoes ms10entrsq`).

## 6. Review class

`scripts/review-class.sh <worktree> origin/master` on a temporary commit of the test change (since reset):
`D tests/docs/evidence (1 files): crates/ms-cli/tests/ms_argv_accept_warn.rs` / `REVIEW: one scoped Sonnet review of the
diff (no production code changed).` Class D. No reason to override upward: the change asserts on holder-visible text but
changes none.

## 7. Gate (builder)

Full ms CI locally on the build head (`.github/workflows/rust.yml@90506db` jobs: `fmt`, `test-ms-codec`,
`clippy-ms-codec`, `test`, `test-nightly`, `test-release-mlock-einval`, `miri`, `clippy`, `history-purge`,
`g6-invariant`, `freebsd-compile-gate`, `musl-check`), or green CI on the head. The build PR touches no `.github/`.

## 8. Build order

One commit: append the four tests (section 4, formatted). No other unit depends on it.

## 9. Closing

After merge: the coordinator's row 497 closes `FIXED@<sha> (pins argv_ms1_hashlock_out_value_named_{text,json,random,phrase_record,exists,stdout_alias,write_failure})`
(Q9's closing text).

Proposed FOLLOWUPS lines: none. (The related open N item `ms-hashlock-out-dev-stdout-card-claim`,
`design/FOLLOWUPS.md:1406@90506db`, is a different case and stays as it is.)

## 10. Not covered, STOP

Nothing. No undecided point: Q9 fixes test names, argv, expected lines and the closing text.
