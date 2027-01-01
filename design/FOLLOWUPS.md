# Follow-up tracker

Single source of truth for items that surfaced during a review or implementation pass but were not fixed in the same commit. Mirrors the conventions of the sibling `descriptor-mnemonic` and `mnemonic-key` repos.

## How to use this file

**Format for each entry:**

```markdown
### `audit-2026-06-10-backlog` — verified findings from the first independent Fable constellation audit

- **Surfaced:** 2026-06-10, the 23-agent read-only architecture audit (find → adversarial-verify → synthesize). 48 verified findings constellation-wide (0 critical); this repo's share below. **Full report + per-finding detail (claim/evidence/fix/disposition):** `../../mnemonic-toolkit/design/agent-reports/constellation-architecture-audit-2026-06-10.md` (committed in the toolkit repo). Promote any line to its own `### <id>` entry when worked; resolve here as fixed.
- **This repo's verified findings (3):**
  - **[IMPORTANT] ✓ RESOLVED (ms-codec v0.4.1, 2026-06-10)** `combine-no-length-validation-panic` — promoted to its own entry below; the Entr arm of `dispatch_payload` now `validate()`s (parity with the Mnem arm).
  - **[obs]** `pr2-exposure-claim-verified-sound` — PR#2's padding bug requires reconstructing a share via Codex32String::from_seed from decomposed data+metadata. combine_shares never does this — it parses shares via from_string (shares.rs:184), recove (`crates/ms-codec/src/shares.rs:180-243; crates/ms-codec/tests/codex32_upstream_recovery_regression.rs; crates/ms-codec/tests/spike_kofn.rs:187; crates/ms-codec/src/shares.rs:418`)
  - **[obs] ✓ RESOLVED (Cycle-B, ms-codec 0.7.0, 2026-06-23)** `recovered-secret-string-not-zeroized` — closed by the codex32 vendor/fork; `Codex32String` now `ZeroizeOnDrop`-scrubs the recovered `secret` (and the whole share spine) on drop. See `ms-codec-share-strings-not-zeroized-encode-and-combine`. — combine_shares binds `let secret = Codex32String::interpolate_at(...)` (shares.rs:236); Codex32String is a newtype over String (codex32-0.1.0 lib.rs:102 `pub struct Codex32String(String)`) with no Dro (`crates/ms-codec/src/shares.rs:236-242; codex32-0.1.0 lib.rs:102; crates/ms-codec/tests/lint_zeroize_discipline.rs:62-69`). **BROADENED (2026-06-21 keymat sweep):** the recovered `secret` is only ONE of ~7 secret-equivalent bare `Codex32String`/`Vec<Codex32String>`/`Vec<String>` bindings across the share spine (encode + combine); the full per-binding surface — incl. the `secret_s` full-secret-at-S in `encode_shares` and the input-share `parsed` vectors in `combine_shares` — is now enumerated in its own first-class entry `ms-codec-share-strings-not-zeroized-encode-and-combine` (below).
- **Status:** open (backlog index; individual items dispositioned in the report). 2 of 3 resolved (`combine-no-length-validation-panic`, ms-codec v0.4.1; `recovered-secret-string-not-zeroized`, Cycle-B ms-codec 0.7.0); the `pr2-exposure-claim-verified-sound` `[obs]` remains (verified-sound, upstream-tracking).
- **Tier:** audit-backlog.

### `ms1-envelope-uppercase-bip173` — envelope layer rejects valid all-uppercase ms1 (case-sensitive HRP/share-index compare past codex32)

- **Surfaced:** 2026-06-10, toolkit v0.53.3 HRP-case cycle recon (audit M11). **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md::hrp-classifier-rejects-valid-uppercase-cards` (resolved there; the toolkit's probes are now case-insensitive and pass the ORIGINAL string through — this entry is the remaining leg).
- **Where:** `crates/ms-codec/src/envelope.rs:100` (`fields.hrp != HRP` — raw compare) and `:112` (`share_index_byte != SHARE_INDEX_V01` — raw `b's'` compare), at ms-codec 0.4.0/0.4.1.
- **What:** codex32 itself accepts consistent-uppercase strings (BIP-173/93: uppercase is the QR alphanumeric-mode form, so engraved/QR'd cards legitimately come back uppercase; the checksum engine case-folds and `set_check_case` rejects only MIXED) — but ms-codec's envelope discrimination then compares the raw HRP/share-index case-sensitively, so a valid all-uppercase MS1 card fails `WrongHrp { got: "MS" }`. Fix: case-normalize the envelope comparisons (lowercase `fields.hrp` and the share-index byte before comparing), keeping mixed-case rejection where codex32 already enforces it. After shipping, the toolkit pin bump cycle must INVERT the staged toolkit characterization cells (they currently pin the WrongHrp/repair-marker ERRORS — a bare pin bump turns them RED, nothing flips green automatically; staged v0.53.3: inspect/repair/silent-payment uppercase-ms1 cells in cli_hrp_case_insensitive.rs).
- **Status:** **resolved** `ms-codec-v0.4.2` (2026-06-10) — wire extraction canonicalizes the owned copy (envelope `wire_string` + inspect + combine's C1(a) canonical vector for codex32's raw cross-share compares). BONUS SECURITY FIX found by the R0 loop: a uniform-uppercase same-id secret-at-`S` set BYPASSED the `SecretShareSuppliedToCombine` guard and `combine_shares` returned the secret payload (raw `b's'` compare missed `b'S'` + interpolation's index-match short-circuit) — guard restored, red-first pinned. 10 new cells. The toolkit pin bump (blocked on crates.io publish of 0.4.1+0.4.2) must INVERT its staged characterization cells (cli_hrp_case_insensitive.rs). Plan + 3 R0 rounds: `design/PLAN_ms1_envelope_uppercase.md`, `design/agent-reports/ms1-uppercase-*.md`.
- **Consumed (2026-06-10):** toolkit **v0.53.5** bumped its ms-codec pin 0.4.0 → 0.4.2 (both now on crates.io) — uppercase ms1 decodes end-to-end there, and `mnemonic ms-shares combine` inherits this entry's combine secret-guard fix (red-first toolkit cell pins the refusal). The staged v0.53.3 characterization cells were inverted.
- **Tier:** `bip173-conformance`

### `combine-no-length-validation-panic` — `ms combine` aborted on a non-standard-length Entr share set (RESOLVED ms-codec v0.4.1)

- **Surfaced:** 2026-06-10 audit (above). **Resolved:** 2026-06-10, ms-codec v0.4.1 (PATCH). Plan + reviews: `design/PLAN_combine_entr_length_validation.md`, `design/agent-reports/combine-entr-length-plan-r0-round{1,2}-review.md`.
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md::toolkit-ms-codec-pin-bump-0-4-1-combine-fix` — the toolkit's `mnemonic ms-shares combine` inherits this fix once its `ms-codec` pin bumps 0.4.0 → 0.4.1 (pending crates.io publish).
- **What:** `dispatch_payload` (`crates/ms-codec/src/envelope.rs`) validated only its `Mnem` arm; the `Entr` (`0x00`) arm returned `Payload::Entr(data[1..].to_vec())` unvalidated. A **valid-checksum but non-standard-length** Entr share set (entropy ∉ {16,20,24,28,32}; constructible directly via codex32 since `encode_shares`/`encode` validate up front) recovered through `combine_shares` then reached `bip39::Mnemonic::from_entropy_in(...).expect(...)` in `ms-cli combine.rs:97` (and the twin in `decode.rs:93`) and **panicked** (abort, exit 101) instead of returning a clean error.
- **Fix:** add `p.validate()?` to the `Entr` arm — parity with the `Mnem` arm AND the function's own doc contract (envelope.rs:155-166 already claimed "then `validate()`"). Closes the gap for ALL `dispatch_payload` callers (single-string `discriminate` + `combine_shares`); both `.expect` invariants become true. Returns the pre-existing `Error::PayloadLengthMismatch` — **no new error variant, no API/wire/flag change.** **Severity:** panic-not-corruption (no funds/wrong-card/secret-leak — the secret never renders). **SemVer PATCH** (ms-codec only; ms-cli binary unchanged, inherits via the bump). Tests: end-to-end `combine_shares` rejection (fixture mirrors `encode_shares`' codex32 construction sans the validate guard) + unit `dispatch_payload` reject/positive-control (TDD: both red pre-fix — `combine_shares` returned `Ok(Entr([..17 bytes]))`). Toolkit `mnemonic ms-shares combine` delegates to the same `combine_shares` → inherits the fix (note filed).
- **Tier:** resolved.

### `<short-id>` — <one-line title>

- **Surfaced:** Phase X.Y review of commit <SHA>, or "inline TODO at <file>:<line>"
- **Where:** `<file>:<line>` or "design — Cargo.toml `[patch]` block"
- **What:** 1–3 sentences describing the gap or improvement opportunity
- **Why deferred:** the reason it didn't ship in the original commit
- **Status:** `open` | `resolved <COMMIT>` | `wont-fix — <one-line reason>`
- **Tier:** `v0.1-blocker` | `v0.1-nice-to-have` | `v0.2` | `cross-repo` | `v1+` | `external`
```

## Tiers (definitions)

- **`v0.1-blocker`**: must fix before tagging `ms-codec-v0.1.0`. Failing to fix = ship blocked.
- **`v0.1-nice-to-have`**: should fix before v0.1 if time permits, but won't block release.
- **`v0.2`**: explicitly deferred to v0.2 (e.g., K-of-N share encoding work).
- **`cross-repo`**: depends on coordination with sibling repos (`descriptor-mnemonic`, `mnemonic-key`, future `mnemonic-toolkit`). Mirrored by a companion entry in the affected sibling's tracker.
- **`v1+`**: deferred indefinitely.
- **`external`**: depends on work outside this repo (e.g., upstream `rust-codex32` PR merging).

---

## Open items

### `ms-seed-xprv-payload-framing-plan` — plan the seed (64-byte BIP-32 master seed) and xprv payloads (kept, not retired)

- **Surfaced:** 2026-11-28 incomplete-CLI survey (`/mnt/project-files/incomplete-cli-2026-11-28/md-mk-ms.md` finding 8). The `seed` and `xprv` tags have been reserved-not-emitted since v0.1 because their payloads overflowed BIP-93's length brackets with the prefix byte (`ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility`). The README promises them, but no open item planned the framing, and the original blocker may no longer hold now that codex32 is vendored and forked in `crates/ms-codec/src/codex32/`.
- **What:** design the framing (long-code bracket or a non-BIP-93 layout), then encode/decode/verify/inspect/repair for both kinds; the toolkit's `@N.xprv` slot (refused today) depends on it.
- **Ruling:** Brian, 2026-11-28: "I don't want to retire either. If they don't work right, warn and don't exit 0." First step taken the same day: `ms verify` on a reserved-tag card no longer prints `OK: valid future format` on stdout; like every other verb it prints only the refusal on stderr and exits 3.
- **Status:** OPEN (planning; no design yet).
- **Tier:** `feature`.

### `ms-codec-0-9-0-phrase-rule-two-consumers` — cross-repo: `ms-codec` 0.9.0's phrase rule / `qr_text` has two waiting consumers

- **Surfaced:** 2026-09-05/06, H6 Task 1 (this repo's release step). `ms-codec` 0.9.0 moves the hashlock PHRASE admission rule (`validate_phrase`, `PhraseRefusal`, `looks_like_ms1`, `HASHLOCK_PHRASE_MAX_CHARS`) in from `ms-cli` and adds `qr_text` (see `MIGRATION.md` "v0.8 → v0.9"); this repo's release is Task 1 of `mnemonic-engrave/design/IMPLEMENTATION_PLAN_hashlock_H6_preimage_plates.md`.
- **Where:** `crates/ms-codec/src/hashlock.rs` (the five new public items); consumers named below are in sibling repos.
- **What:** two siblings depend on this release before their own H6 tasks can proceed: `mnemonic-engrave`'s `me-cli` bumps its exact `ms-codec` pin `=0.8.0` → `=0.9.0` and wires `phrase:` record support (Task 2, `crates/me-cli/Cargo.toml:53` + `sysw/composer_records.rs`); the SeedHammer fork re-vendors and re-pins its `hashlock/testdata/hashlock-v0.8.provenance.json` to the new corpus SHA `4f1819cdd0862b101afd48d0478e8f0b218f933dd3da449915fa3c5eaaba21d4` (Task 5b).
- **Why deferred:** both consumer tasks are blocked on this crate being resolvable — `me` and the fork both build `--offline --locked` against a committed `vendor/`, so the crates.io publish (this repo's release step) has to land first.
- **Status:** open — closes when both companion entries below report their task done.
- **Companion:** `mnemonic-engrave/design/FOLLOWUPS.md` (Task 2's bump entry) and the SeedHammer fork's tracker (Task 5b's re-vendor + provenance-pin entry).
- **Tier:** `cross-repo`.

### `qr-text-no-realloc-property-unguarded` — `qr_text`'s no-reallocation property ships with no regression test

- **Surfaced:** 2026-09-06, the H6 Task 1 pre-publish review (`mnemonic-engrave/design/agent-reports/hashlock-H6-A-pre-publish-review.md`, finding N-3).
- **Where:** `crates/ms-codec/src/hashlock.rs::qr_text` (the `Zeroizing<String>` buffer, reserved at exact capacity before any `push_str`); the gap is in `crates/ms-codec/tests/hashlock_qr_text.rs::the_worst_case_is_194_bytes`.
- **What:** `qr_text`'s doc comment and the pre-publish review both assert that the buffer is sized so no `push_str` can reallocate and abandon an unwiped copy of a phrase prefix — measured true today (`capacity() == len()` on all 9 shapes tried) — but nothing that ships checks it. Shortening the `with_capacity` arithmetic by `phrase.len()` reproduces the exact defect (capacity 188 != len 122, reallocated) and the shipped test suite does not notice, because the rendered text is byte-identical either way. A later edit to the method line or the labels that forgets the capacity arithmetic would reintroduce the leak silently and green.
- **Fix (if pursued):** a four-line `assert_eq!(got.capacity(), got.len())` in `the_worst_case_is_194_bytes`.
- **Why deferred:** this is a secret-handling property (an unwiped intermediate copy of a phrase prefix on reallocation), which per the operator ruling of 2026-08-27 is never Critical and never Important — logged for future optimization, not fixed as part of the release it was found on.
- **Status:** open.
- **Tier:** `v1+`.

### `parity-smoke-toolkit-version-drift` — `parity_smoke_ms_against_toolkit_v0_22_1` has been RED against the installed toolkit

- **Surfaced 2026-08-15**, and it is **pre-existing**: it fails at `bf77f89`, i.e. before the BIP-48 template work. Not caused by that cycle; found by it.
- **What happens:** the test shells out to the installed `mnemonic` toolkit and asserts `toolkit_out.status.success() || code == Some(5)` (`crates/ms-codec/tests/parity_smoke.rs:102`). The installed toolkit is **0.97.0** and exits **4** — the documented VERIFY-ME-candidate code — where the test allows only 0 or 5. The test's own name pins **v0.22.1**, so this is version drift between a test's expectation and whatever toolkit happens to be on PATH.
- **Why it went unnoticed:** it is the LAST target `cargo test` runs, and a summary that counts `test result:` lines can trivially mis-sum a `FAILED.` line to zero. It was reported as "384 passed, 0 failed" twice on 2026-08-14 before being caught. **A red suite is a blocking finding, so two commits landed on a red tree.**
- **Fix (pick one):** (a) accept exit 4 as a success shape if VERIFY-ME is a legitimate outcome for the corrupted vector it feeds — most likely correct, since a corrected seed card genuinely cannot be self-verified; (b) pin the toolkit version the test requires and SKIP when the installed one differs, so environmental drift stops presenting as a code defect; (c) feed a vector whose repair is verifiable. **(b) plus (a) is the honest pair** — a cross-binary parity test that silently depends on whatever is on PATH is not reproducible.
- **✅ RED FIXED 2026-08-15; the guard is now DORMANT, which is the residual item.** The repair was not the tempting one. Loosening the exit-code assertion to accept 4 would have made the comparison green — and it would have been comparing **ms-codec against itself**: `mnemonic-toolkit` depends on `ms-codec = "0.7"` and its repair path calls `ms_codec::decode_with_correction` (`mnemonic-toolkit/src/repair.rs:8`). This test's own header always said a post-B.7 parity check is "tautological (same code, twice)" and that a version mismatch must SKIP; the code contradicted its header and only logged. The header was right. The version gate now exists (`PARITY_TOOLKIT_VERSION`), and it skips with a message saying the guard is **DORMANT, not passing** — so a green suite cannot be misread as "parity verified". `cargo test` exit code is now 0; 409 passed, 0 failed.
- **Residual:** the BCH port has no live independent cross-check any more, because the only other implementation became this one. That is a real coverage loss and no test can paper over it. **Options:** (a) accept it — the port has its own vectors, adversarial and property tests; (b) pin a v0.22.1 toolkit binary as a build artifact so the guard can actually run; (c) cross-check against a third-party codex32 implementation instead, which is the only option that restores genuine independence.
- **2026-08-19 — the file was measured to assert NOTHING, and half of that is now fixed.** The constellation journey recon flagged this as one of four skip-passes-instead-of-fails instances; reproducing it showed something the entry above did not record: the version gate returns **before** the test's step 1, which asserts that **ms-codec itself** corrects a corrupted ms1 and reports exactly one correction. That assertion never needed the toolkit, so real codec coverage was hostage to a binary that will never be present, and the whole file printed `ok` having executed no assertion at all. Demonstrated rather than argued: with `decode_with_correction` mutated to report **no** corrections, and again to report the **wrong position**, `parity_smoke_ms_against_toolkit_v0_22_1` **passed both times**. The toolkit-independent half now runs unconditionally and is widened from one corruption to a battery of six positions/masks, each asserting the reported position, `was`, `now`, and that applying the correction **reconstructs the original codeword** — which the gated version could only check by shelling out to the toolkit. A companion test pins that a clean string reports no correction, so a decoder that always "corrected" something cannot satisfy the battery. All three mutations above are now caught.
- **The residual is UNCHANGED and is still (a)/(b)/(c) above:** there is still no independent implementation to cross-check the BCH port against, and nothing here creates one. The cross-validation is left dormant rather than deleted or forced green.
- **Status:** OPEN (residual only; the red is gone). **Tier:** `test-infra`.


### `sibling-gui-schema-v5-default-value-emission` — `ms gui-schema` emits version-1 JSON (no `default_value`), so mnemonic-gui cannot two-side its `ms` defaults drift gate (companion)

- **Surfaced:** 2026-07-11, mnemonic-gui FOLLOWUP-burndown batch (S2 / constellation-eval #6 extension). mnemonic-gui's `tests/schema_mirror_defaults_drift.rs` gates the toolkit (`mnemonic`, whose `gui-schema` is version 5 — per-flag `default_value` populated) two-sidedly (`default_value` + `choices`), but `ms gui-schema` is still **version 1**: it OMITS the `default_value` key on every flag (R0-verified live at pinned `ms-cli-v0.13.0` — 0 flags carry it). The GUI batch could therefore only extend the gate to `ms` **CHOICES-only** (8 `ms` dropdown flags) plus a SELF-ARMING one-sided guard ("IF the JSON ever carries a non-null `default_value` it must equal the hand mirror"), vacuously green until `ms` emits v5. A true two-sided `ms` defaults gate (catching a silent mirror omission the way `mnemonic`'s does) is infeasible until then.
- **Fix (if pursued):** bump `ms-cli`'s `gui-schema` emitter to v5 parity with the toolkit (populate each flag's `default_value` from its clap-derive default — e.g. `ms encode --language`'s `[default: english]`), release, then mnemonic-gui bumps its `pinned-upstream.toml` `ms` pin + re-points the S2 one-sided guard to a full two-sided gate. Needs an `ms-cli` release + a GUI pin bump — a future cross-repo cycle. The one `ms` mirror-default that would populate: `ms encode --language`.
- **Status:** OPEN. **Tier:** `cross-repo` (producer side: `ms gui-schema` emitter; consumer side: mnemonic-gui re-points the gate once the pin bumps). **Companion:** `mnemonic-gui/FOLLOWUPS.md` (primary) + `descriptor-mnemonic` + `mnemonic-key` `design/FOLLOWUPS.md` `sibling-gui-schema-v5-default-value-emission`.

### `bsd-process-hardening-parity-procctl-rlimit-core` — `ms`'s `set_non_dumpable()` was a silent no-op on the BSDs (companion)

- **Surfaced:** 2026-06-23, the constellation-wide musl/BSD secret-hygiene recon (toolkit `design/SPEC_bsd_hygiene_and_freebsd_gate.md`, Cycle A). `ms`'s `set_non_dumpable()` in `crates/ms-cli/src/process_hardening.rs` was fenced `#[cfg(target_os = "linux")]` and a silent no-op on FreeBSD/OpenBSD/NetBSD — the anti-core-dump + anti-ptrace-introspection protection did not run, so an `ms` process on a BSD could be ptrace/ktrace-introspected and could drop a core file the BIP-39 entropy / mnemonic spills into.
- **Status:** ✓ **RESOLVED (`ms-cli` 0.13.1, 2026-06-23).** Added a BYTE-IDENTICAL (across all four CLI crates) BSD cfg arm: `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` doing (i) FreeBSD-only `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` and (ii) all-three-BSD `setrlimit(RLIMIT_CORE, {0, 0})`. Best-effort. macOS/Windows remain a documented no-op. No `libc` bump. `ms-codec` NO-BUMP. No CLI flag / subcommand / output-shape change. Linux behavior unchanged.
- **Tier:** `cross-repo`. **Companion:** `mnemonic-toolkit` (primary spec author) + `descriptor-mnemonic` + `mnemonic-key` `design/FOLLOWUPS.md` `bsd-process-hardening-parity-procctl-rlimit-core`.

### `freebsd-compile-gate-ci` — no CI leg compile-checked `ms`'s FreeBSD build / BSD hardening arm (companion)

- **Surfaced:** 2026-06-23, the BSD recon (Cycle C). Nothing in `ms`'s CI caught a Linux-only syscall/cfg/crate breaking the `cargo install`-on-FreeBSD path or the new BSD hardening arm.
- **Status:** ✓ **RESOLVED (NO-BUMP CI infra, 2026-06-23).** Added a `freebsd-compile-gate` job to `.github/workflows/rust.yml` running WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p ms-cli` (NEVER `--lib` — `ms-cli` is bin-only [`[[bin]] name = "ms"`, no `src/lib.rs`]; `process_hardening` lives in the bin target, so `--lib` would be silent false-green). `x86_64-unknown-freebsd` is Tier 2 with Host Tools; bare `rustup target add` validated locally (the cross-rs fallback was not needed).
- **Tier:** `cross-repo` / `infra`. **Companion:** `mnemonic-toolkit` (toolkit-primary, `--lib`-correct) + `descriptor-mnemonic` + `mnemonic-key` `design/FOLLOWUPS.md` `freebsd-compile-gate-ci`.

### `ms-cli-ungated-mod-mlock-windows-asymmetry` — `ms-cli` declares `mod mlock;` UNGATED vs the toolkit's `#[cfg(unix)]` gate (note-only; Windows-only-relevant)

- **Surfaced:** 2026-06-23, the BSD recon (toolkit `design/SPEC_bsd_hygiene_and_freebsd_gate.md`, Non-Goal #6). `crates/ms-cli/src/main.rs:21` declares `mod mlock;` UNGATED, whereas the toolkit gates its `mlock` mount with `#[cfg(unix)]`. `mlock.rs` uses POSIX `libc::mlock` / `libc::sysconf` / `_SC_PAGESIZE`, none of which exist on Windows — so an ungated mount would fail to compile a Windows `ms` build.
- **Status:** `open` — **NOTE-ONLY, deliberately NOT fixed.** Windows-only-relevant: both musl and all three BSDs are unix, so the asymmetry never bites the BSD/musl work; `ms-cli` ships/CIs no Windows target, so it is latent, not live. Filed per the recon's explicit "file, do not fix" disposition. Pick up if/when a Windows `ms` build is added (mirror the toolkit's `#[cfg(unix)] mod mlock;` gate, keeping g6 byte-equality in mind — the gate attribute would need matching treatment in both repos).
- **Tier:** `infra` / `next-cycle`. **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md` `ms-cli-ungated-mod-mlock-windows-asymmetry` (the cross-cite from the spec author).

### `display-grouping-render-strip-v1` — ✓ RESOLVED (full cycle shipped; reconciled 2026-06-22) — standardized mstring display-grouping (`ms` CLI flags + intake strip; companion)

- **Surfaced:** 2026-06-15, the cross-constellation **mstring display-grouping** cycle (P2 = mnemonic-secret). User-requested standardization of `ms1`/`mk1`/`md1` display output across all four CLIs (`mnemonic`/`md`/`ms`/`mk`).
- **Where:** `crates/ms-cli/src/format.rs` (`render_grouped`, `strip_display_separators`, `is_display_separator`, `parse_separator` — kept LOCAL to ms-cli, bin-only; `chunked` deleted); `cmd/encode.rs` + `cmd/split.rs` (`--group-size`/`--separator`); `cmd/combine.rs` (`-`→stdin `read_shares`); `parse.rs::strip_whitespace` (now strips `-`/`,` too; doubling-dedup heuristic removed); canonical vectors `design/display-grouping-vectors.tsv` (+ `.sha256`, CI-pinned in the clippy job).
- **What (SHIPPED this cycle, ms-cli 0.8.0):** `ms encode` + `ms split` gain `--group-size <u16>` (default 5, `0`=unbroken) + `--separator <space|hyphen|comma>` (default space); text output is now **space/5 print-once** (the old `<ms1>\n\n<chunked>` print-twice + wrap@10 are gone). `ms split` emits shares one-per-line on stdout with labels→stderr. `--json` stays UNBROKEN. Every ms1-intake surface (decode/inspect/repair/encode-`--hex` via `read_input`; `ms combine` positional + `-`→stdin) strips display separators (whitespace + `-` + `,`). The doubling-dedup heuristic is decommissioned (emit is print-once). **ms-codec UNCHANGED** (fns are ms-cli-local). Drift control = copy-with-checksum conformance vectors (canonical TSV authored in the toolkit; byte-identical copy + `.sha256` here; CI `sha256sum -c` + a bin-crate driver test).
- **Note:** ms-codec's decode does NOT tolerate display separators (no md-style "D11"); the legacy `strip_whitespace` handled whitespace only → the net-new strip coverage is `-`/`,` + the structural uniformity.
- **Why deferred / residual:** P4 (toolkit) pin-bumps + collapses `format.rs` + regenerates goldens + updates both manuals; P5 (`mnemonic-gui`) `schema_mirror` flags + separator keyword dropdown. The canonical-vector checksum is a lagging drift gate; the leading control is the paired-PR discipline.
- **Status:** ✓ RESOLVED (reconciled 2026-06-22) — full cross-repo cycle shipped: P2 ms-cli 0.8.0 (this repo), P1 md-cli 0.7.0, P3 mk-cli 0.9.0, P4 toolkit v0.56.0, P5 mnemonic-gui v0.41.0. Verified at reconcile: `ms encode`/`ms split --group-size/--separator` live; vectors + `.sha256` present. Canonical record: `../../mnemonic-toolkit/design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`).
- **Tier:** `cross-repo`.
- **Companion:** mnemonic-toolkit `design/SPEC_mstring_display_grouping.md` (canonical spec) + `design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`, filed in P4) + descriptor-mnemonic `design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`, P1).

### `ms-codec-no-ci-workflow` — add CI (test + clippy + fmt) for both crates + a one-time fmt normalization

- **Surfaced:** 2026-06-01, ms `mnem` v0.2 cycle (Phase 0 spike + every phase gate).
- **Where:** `.github/workflows/` — two workflows now (`rust.yml` + `fuzz-smoke.yml`). `rust.yml` was scoped to `crates/ms-cli/**` with **no `fmt` step**, and `ms-codec` had **no CI at all**.
- **What:** (a) Add a workflow that runs `cargo test --no-fail-fast`, `cargo clippy --all-targets -- -D warnings`, and `cargo +stable fmt --check --all` across **both** crates on push/PR. The `mnem` cycle's only gate was local verification because of this gap. (b) Before the `fmt --check` step can pass, the repo needs a one-time repo-wide normalization: `cargo +stable fmt --all` currently rewrites ~16 pre-existing files (across `ms-codec` and `ms-cli`, drift accumulated from the prior advisory cycle). Land that as a standalone `chore(fmt)` commit FIRST — do **not** bundle it into a feature cycle (the `mnem` cycle deliberately wrote fmt-clean-by-hand and skipped the fmt gate to avoid pulling that churn in).
- **Why deferred:** out of scope for the `mnem` feature; the local gate (full suite + clippy at every phase) was sufficient for this cycle. CI hardening is its own small cycle.
- **Status:** ✓ RESOLVED (CI added + fmt-normalized; NO-BUMP; `5ba05c6` chore-fmt + this CI commit) — Wave-3 lane W3-7 per `design/SPEC_wave3_ms_codec_ci.md` (R0 GREEN 0C/0I). Resolution:
  - (a) **chore(fmt)** normalized **43 non-mlock files** (ms-codec 8 src + 7 tests; ms-cli 10 src + 18 tests) via `cargo +1.95.0 fmt --all` + `git checkout -- crates/ms-cli/src/mlock.rs` (mlock.rs kept g6-synced/unformatted). Landed standalone FIRST.
  - (b) **ci** extended `.github/workflows/rust.yml` with three NEW jobs: `fmt` (pinned 1.95.0, mlock.rs carve-out — `grep -v '/mlock\.rs$'` over `Diff in` headers, copied verbatim from the toolkit's gate), `test-ms-codec` (`cargo test -p ms-codec`), `clippy-ms-codec` (`cargo clippy -p ms-codec --all-targets -- -D warnings`). The `--all` fmt job covers ms-cli with the SAME carve-out (no separate ms-cli fmt step needed). Path filter widened to `crates/ms-codec/**` on both push + pull_request so the new ms-codec jobs actually fire.
  - (c) ms-codec's 19 test binaries now run in CI for the FIRST time.
  - (d) The `~16 files` estimate above was stale — the actual 1.95.0/rustfmt-1.9.0-stable scope is **43 non-mlock files**, matching the toolkit's Wave-1 `toolkit-rustfmt-1-95-0-rebaseline-divergence` chore (this lane is its sibling).
  - NO-BUMP (ms-codec 0.6.0 + ms-cli 0.11.0; pure whitespace + CI, no public API/CLI/wire change). `mlock-rs-fmt-exempt` / `mlock-g4-a-page-count-assert-flake` remain deferred to the next ms-cli g6-pin tag (mlock.rs intentionally NOT reformatted here).
- **Tier:** `v0.1-nice-to-have`

### `ms-codec-decode-with-correction-public-api` — promote `decode_with_correction` for downstream BCH consumers

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 cycle (BCH error-correction launch).
- **Where:** `crates/ms-codec/src/decode.rs` (new public surface).
- **What:** Add `pub fn decode_with_correction(s: &str) -> Result<(Tag, Payload, Vec<RepairDetail>)>` that internally runs BCH correction within t=4 capacity before the existing decode pipeline. Lets toolkit `repair.rs` consume the sibling-codec native API instead of replicating BCH primitives (codex32-vs-mk-codec polymod-frame translation currently lives in toolkit per the empirical `MS_NUMS_TARGET = 0x962958058f2c192a` derivation).
- **Why deferred:** toolkit v0.22.0 shipped its own primitive consuming mk-codec's promoted BCH internals; adopting a native ms-codec API is a v0.23+ cleanup.
- **Status:** `resolved f3fa531` — v0.22.x follow-ups cycle Phase B.3+B.4: new `bch` module (vendored from md-codec's structure parameterized on `MS_REGULAR_CONST = 0x962958058f2c192a`, byte-exact with toolkit's vendored constant) landed at `676097d` (B.3); new `bch_decode` module (~280 LOC BM+Chien port) + `decode_with_correction(s: &str) -> Result<(Tag, Payload, Vec<CorrectionDetail>), Error>` per Q1 lock + new `Error::TooManyErrors { bound: 8 }` variant + 9 unit cells landed at `f3fa531` (B.4). ms-codec v0.2.0. Toolkit-side consumer migration tracked at `toolkit-repair-consume-native-codec-api`.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `ms-codec-decode-with-correction-public-api`

### `ms-cli-repair-flag` — `ms repair` subcommand mirroring toolkit's `mnemonic repair`

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 brainstorm.
- **Where:** `crates/ms-cli/src/cmd/` (NEW subcommand).
- **What:** Add `ms repair <ms1>` for ms1 BCH error-correction (up to 4 substitutions per chunk). Mirrors the toolkit's `mnemonic repair --ms1` subcommand at the per-codec CLI level. Blocked on `ms-codec-decode-with-correction-public-api` (or could vendor toolkit's per-HRP correction primitive).
- **Status:** `resolved 18f558a` — v0.22.x follow-ups cycle Phase B.5: new `ms-cli/src/cmd/repair.rs` with `--ms1 <MS1>` required option (single-chunk per codex32 spec) + `--json` flag + exit-code parity (`0` already valid / `5` REPAIR_APPLIED / `2` unrepairable) + cross-CLI `RepairJson` schema parity (D27) + D9 secret-on-stdout advisory preserved. Wraps `ms_codec::decode_with_correction` (B.4). D25 handler-signature unification cascade (all 5 pre-existing handlers refactored to `Result<u8>` with `Ok(0)` terminators; runtime no-op). 5 integration cells. ms-cli v0.4.0.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `ms-cli-repair-flag`

### `toolkit-repair-consume-native-codec-api` — toolkit-side consumer of native ms-codec correction API

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 R1.
- **Where:** cross-repo coordination point; informational mirror in this sibling so the dependency is visible from both sides.
- **What:** Once `ms-codec-decode-with-correction-public-api` lands, toolkit `repair.rs` will switch its ms1 path from the empirical mk-codec-frame primitive call to the native ms-codec API (cleaner layering; one BCH implementation per codec).
- **Status:** `resolved b8ca6df` — v0.22.x follow-ups cycle Phase B.7: toolkit `repair.rs` deleted `MS_NUMS_TARGET` vendored constant + `(Self::Ms1, BchCode::Regular)` arm in `target_residue()`; new `repair_via_ms_codec` private helper delegates to `ms_codec::decode_with_correction` (B.4) with `ms_codec::Error` → `RepairError` translation per plan §2.B.4 D29 table; new `RepairError::PostCorrectionDecodeFailed { chunk_index: Option<usize>, detail: String }` catch-all variant absorbs orphan §4-rule decoder errors. mk1 branch unchanged (mk-codec primitives still consumed natively). mnemonic-toolkit v0.23.0.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `toolkit-repair-consume-native-codec-api`

### `md-codec-decode-with-correction-supports-non-chunked-md1` — sibling-codec consistency mirror

- **Surfaced:** 2026-05-17, v0.22.x follow-ups cycle Phase B.8 (filed after B.6+B.7 surfaced the gap). Informational mirror in mnemonic-secret to keep sibling-codec consumers (and any future ms-codec API extension that takes a similar shape) aware of the cross-codec asymmetry.
- **Where:** Cross-repo coordination point; primary lives at `descriptor-mnemonic/design/FOLLOWUPS.md` `md-codec-decode-with-correction-supports-non-chunked-md1`. ms-codec's `decode_with_correction` is single-chunk by codex32-spec design (HRP `ms` is always single-string `BCH(93,80,8)`), so the constraint asymmetry is structural — md1 is the only HRP family where chunked vs non-chunked is a wire-format distinction.
- **What:** Tracking entry only — when md-codec's `decode_with_correction` gains non-chunked-form coverage, document the cross-codec parity (or explicit non-parity) here so consumers of the ms-codec wrapper understand the structural difference. No ms-codec API change required.
- **Why deferred:** ms-codec scope is unaffected; tracked for cross-codec API surface consistency only.
- **Status:** `resolved` (verified shipped 2026-11-28 incomplete-CLI survey: the primary is RESOLVED in md-codec-v0.35.0, descriptor-mnemonic `design/FOLLOWUPS.md:313`).
- **Tier:** `cross-repo`
- **Companion:** `bg002h/descriptor-mnemonic` `design/FOLLOWUPS.md` `md-codec-decode-with-correction-supports-non-chunked-md1` (primary).

### `secret-memory-hygiene-v0_9-cycle-a` — cross-repo cycle: OWNED-buffer secret-memory hygiene v0.9.0 Cycle A

- **Surfaced:** 2026-05-13. Cycle SPEC at `mnemonic-toolkit/design/SPEC_secret_memory_hygiene_v0_9_0.md`. Plan at `/home/bcg/.claude/plans/v0_9_0-secret-memory-hygiene.md`. Survey precursor at `mnemonic-toolkit/design/agent-reports/v0_9_0-secret-memory-survey.md`. R1+R2+R3+R4+R5 architect-review disposition at `mnemonic-toolkit/design/agent-reports/v0_9_0-phase-0-spec-plan-r1.md` (5 rounds: Sonnet/Sonnet/Opus/Opus/Sonnet, cleared CLEAR 0C/0I after R3 SPLIT-CYCLE pushback + user decisions).
- **Where:** mnemonic-secret Phase 2 = zeroize discipline in ms-codec + ms-cli. ms-codec scope (4 production OWNED rows): `crates/ms-codec/src/{payload,decode,envelope}.rs` — internal Zeroizing wraps in encode/decode helpers; public `Payload::Entr(Vec<u8>)` shape unchanged (SPEC §3 OOS-public-payload). ms-cli scope (10 OWNED rows incl. 3 clap-field rows): `crates/ms-cli/src/{parse,cmd/encode,cmd/decode,cmd/verify}.rs` + `EncodeArgs.phrase` / `EncodeArgs.hex` / `VerifyArgs.phrase` clap-derived fields via `Zeroizing::new(std::mem::take(...))` pattern. Phase 3 = hygiene matrix file at `design/agent-reports/v0_9_0-secret-memory-hygiene-matrix.md`.
- **What:** This repo's contribution to the v0.9.0 cross-repo OWNED-buffer hygiene cycle. ms-cli has NO Phase 1 argv work (survey §5 marks all 5 ms-cli flag-rows YES — already have stdin route). Closes when the cycle's hygiene-matrix doc lands in this repo (Phase 3) and the patch tags are cut at Phase E (`ms-codec-v0.1.3` + `ms-cli-v0.1.X+1`).
- **Status:** `resolved ab8c73f` — `ms-cli-v0.2.2` tag pushed 2026-05-13 (sibling release commit `b1694e2` for `ms-codec-v0.1.3`). Companion `mnemonic-toolkit-v0.9.2` tag at `9035656` (bg002h/mnemonic-toolkit). All 6 SPEC §6 gates satisfied; cycle B (mlock, toolkit-only) deferred.
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` — same `secret-memory-hygiene-v0_9-cycle-a` short-id (primary entry). md / mk repos do NOT receive a companion entry this cycle (xpub-only material).

### `secret-memory-hygiene-cycle-b` — cross-repo cycle: mlock infrastructure (Cycle B continuation)

- **Surfaced:** 2026-05-13. Cycle SPEC at `mnemonic-toolkit/design/SPEC_secret_memory_hygiene_v0_9_B.md`. Reviewer-loop CLEAR 0C/0I across R1+R2 (`mnemonic-toolkit/design/agent-reports/v0_9_B-phase-0-spec-r1.md` + `...-r2.md`). Companion FOLLOWUP `cycle-b-pre-spec-questions` in `mnemonic-toolkit/design/FOLLOWUPS.md` captures the 4 pre-SPEC questions + 5 brainstorming-session questions resolved at SPEC drafting.
- **Where:** mnemonic-secret Phase 3b at `87965b6` (~40 LOC). New module `crates/ms-cli/src/mlock.rs` carrying an inline copy of the slice fn `pin_pages_for(&[u8]) -> PinnedPageRange` + `PinnedPageRange + Drop` + `MlockState` (process-local) + `report_at_exit()`. Apply-site: `crates/ms-cli/src/parse.rs:65` — `pin_pages_for(s.as_bytes())` after `read_stdin()` returns its `String` (site #5 per Cycle B SPEC §2 row 5; post Cycle A `Zeroizing<String>` shift). `MlockedZeroizing<T>` wrapper was retired in Phase 2 R0 (Fix B); slice-fn primitive is the only API surface. PE.T2 adds the first ms-cli Rust CI workflow at `6a1dad6`; PE.T3 adds the SPEC §6 G6 invariant test mirror at `tests/mlock_g6_invariant.rs`.
- **What:** Cycle B continues v0.9.0 Cycle A's secret-memory hygiene work. Cycle A added Zeroizing-on-Drop discipline to OWNED secret buffers; Cycle B layers `mlock(2)` page-pinning on top (POSIX-only — Linux + macOS; Windows VirtualLock deferred per SPEC §3 `OOS-windows-virtuallock`). Cycle B is cross-repo: toolkit handles sites 1-4 (clap args + ResolvedSlot.entropy + DerivedAccount.entropy + bip85 [u8;64] heap-promoted in Phase 1), ms-cli handles site #5. Inline-copy invariant (Cycle B SPEC §6 G6) is CI-enforced by `tests/mlock_g6_invariant.rs` in both repos — normalized source byte-equality + 14-item MANIFEST name-export parity.
- **Why deferred from Cycle A:** R3 SPLIT-CYCLE finding from Cycle A Phase 0 — combining mlock with Zeroizing would have doubled Cycle A's review surface; splitting keeps each cycle's blast radius reviewable.
- **Status:** `resolved 2e7c275` — `ms-cli-v0.3.0` tag pushed 2026-05-13. Companion lockstep tag: `mnemonic-toolkit-v0.10.0` (mnemonic-toolkit `9f63e8e`). All 7 SPEC §6 gates satisfied (G1 functional / G2 soft-fail / G3 platform / G4.a Cycle A Drop preserved + G4.b Miri / G5 lockstep tags / G6 inline-copy invariant test / G7 wire-format unchanged). Cycle-close artifacts: cross-repo audit matrix at `mnemonic-toolkit/design/agent-reports/v0_9_B-secret-memory-hygiene-matrix.md`; PE R0 report at `mnemonic-toolkit/design/agent-reports/v0_9_B-PE-r0.md`.
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` — same `secret-memory-hygiene-cycle-b` short-id (primary tracker entry). md / mk repos do NOT receive a companion entry this cycle (xpub-only material per Cycle A `OOS-md-mk` class).

### `mlock-g4-a-page-count-assert-flake` — `g4_a_pin_and_zeroize_compose_without_panic` over-asserts `page_count == 1` on a non-page-aligned 64-byte Vec (byte-shared via g6)

- **Surfaced:** 2026-06-17, observed flaking during the toolkit's D1-B (actions-major) master CI re-run. The test does `let mut v: Vec<u8> = vec![0xAAu8; 64];` then `assert_eq!(pin.page_count, 1, "64-byte buf pins exactly one page")` — the plain (non-page-aligned) 64-byte `Vec` can straddle a page boundary under the parallel runner → `page_count == 2` → rare failure. **Production is correct** (pinning 2 pages is fine; `round_to_pages` in `mlock.rs` is right); only the test's `== 1` assertion is over-strict and incidental to the test's actual purpose (pin + `zeroize()` + drop compose *without panic*).
- **Where:** `crates/ms-cli/src/mlock.rs:429-434` (assert at `:434`) — byte-identical to the toolkit's `crates/mnemonic-toolkit/src/mlock.rs:424-433` (synced via the SPEC §6 G6 invariant). `mlock.rs` is the same git blob across `ms-cli-v0.7.0`/`v0.8.0`/master, so there is zero file-drift between those refs.
- **What (the minimal fix, when it IS done):** **delete the single `assert_eq!(pin.page_count, 1, …)` line** in BOTH repos identically (−1 synced line). Coverage is not lost: the toolkit's resolved `mlock-g1-1-test-page-alignment-luck` (page-aligned `alloc_zeroed`, in the unsynced `tests/mlock_unit.rs`) already pins the deterministic `page_count == 1` contract; g4_a's unique value is the zeroize-compose, preserved by the deletion. NOT relax-to-`1..=2` (trivially-true low-value assertion) and NOT page-align-the-buffer (largest synced delta, duplicates g1_1).
- **Why deferred (architect consult, opus, 2026-06-17 — VERDICT: leave tracked):** g4_a lives INSIDE the synced `mlock.rs`, which the g6 invariant byte-compares against the FROZEN pinned tag (`ms-cli-v0.7.0`, from the toolkit's `scripts/install.sh`). Any non-comment byte change forces editing both repos + **publishing a new public ms-cli tag** (v0.7.0 is immutable) + re-pinning the toolkit — an outward-facing, irreversible action that moves a deliberately-frozen anchor, disproportionate to a rare cosmetic flake. A standalone v0.7.1 backport would also NOT discharge the toolkit's `mlock-rs-fmt-exempt` (it wouldn't be 1.95.0-formatted) — worst of both worlds.
- **Trigger to fix:** fold the one-line deletion into both repos the **next time the ms-cli g6 pin is bumped for an independent reason** (ideally the 1.95.0-formatted tag that also discharges `mlock-rs-fmt-exempt`), so marginal cost is ~zero. Until then leave it tracked; the rare flake costs only an occasional CI re-run.
- **Status:** ✓ **RESOLVED — shipped-but-unflipped, confirmed 2026-08-03 by the maturity-program reconcile.** The hardcoded `assert_eq!(pin.page_count, 1, …)` is GONE from `crates/ms-cli/src/mlock.rs` and from the byte-synced toolkit copy. It was replaced by the correct contract — `let expected = round_to_pages(v.as_ptr() as usize, v.len(), page_size()).1;` then `assert_eq!(pin.page_count, expected, …)` plus `assert!((1..=2).contains(&pin.page_count), …)` — whose in-file comment cites this FOLLOWUP by name ("g4a FOLLOWUP"). That is the recorded fix intent (assert the real contract, not a hardcoded 1), and it is stronger than the filed minimal fix (delete the line), since it pins the round_to_pages relationship rather than dropping the assertion. Verified present in BOTH repos, so the g6 byte-sync invariant is intact and NO ms-cli tag is required. Status flipped late — the deliverable shipped without the same-commit flip this registry's discipline calls for.
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md::mlock-g4-a-page-count-assert-flake` (primary, with the full g6/cost analysis + architect verdict).

### `ms-codec-payload-zeroize-public-api` — widen `Payload::Entr(Vec<u8>)` to `Payload::Entr(Zeroizing<Vec<u8>>)` (breaking)

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-public-payload` class.
- **Where:** `crates/ms-codec/src/payload.rs:16-30` — `pub enum Payload { Entr(Vec<u8>), ... }`. The public-API shape is `Vec<u8>`; Cycle A added a caller-wrap-contract doc-comment but did not change the type.
- **What:** Wrapping the public variant in `Zeroizing<Vec<u8>>` (or adding `impl Drop for Payload` to scrub on drop) would give scrub-on-drop semantics to the public-API surface but is a breaking change for external library consumers. Adding `impl Drop` blocks move-out destructuring patterns (`let Payload::Entr(v) = payload` move) per Rust E0509. Cycle A keeps `Payload::Entr(Vec<u8>)` shape AND no Drop impl on Payload; internal callers in `ms-codec` are tightened to use Zeroizing *behind* the public surface (encode/decode helpers' intermediate buffers); the public variant continues to be caller-managed (callers responsible for Zeroizing-wrapping the returned Vec).
- **Why deferred:** Breaking change for external library consumers. A future cycle can decide to break the API for a hardened `Payload`.
- **Status:** `open`
- **Tier:** `v1+`

### `ms-codec-doc-example-zeroize-consistency` — apply Zeroizing in `ms-codec` `lib.rs` doc-example for pattern consistency

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-7` class (Phase 0 R1 I-1 fold).
- **Where:** `crates/ms-codec/src/lib.rs:18-19,29-30` — the public doc-test example carrying a literal entropy value.
- **What:** The doc-test example uses a synthetic vector chosen for documentation, not real secret material. Wrapping it in Zeroizing would add visual noise to the public API's documentation example without any security benefit (the literal is plaintext in the source anyway). Optional future cycle could apply Zeroizing for pattern-consistency reasons.
- **Why deferred:** No security benefit; consistency-only. Doc-tests are not production secret material.
- **Status:** `open`
- **Tier:** `v1+`

### `ms-cli-decode-emit-zeroize-intermediate` — Zeroize the `emit_json`/`emit_text` intermediate String in ms-cli decode

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-decode-stdout` class (Phase 0 R1 C-2 fold — OWNED-row counting).
- **Where:** `crates/ms-cli/src/cmd/decode.rs:67-94` — the `emit_json` / `emit_text` paths.
- **What:** These paths are primarily STDOUT-LEAK: the values go to stdout by design (that is the command's purpose). Wrapping the intermediate `String` before flush is theoretically possible but adds machinery for zero practical benefit — the entropy and phrase land on stdout one syscall later. Optional future cycle could apply Zeroizing for pattern-consistency reasons.
- **Why deferred:** No practical benefit; values are emitted to stdout by design.
- **BROADENED (2026-06-21 keymat sweep):** the same class extends beyond decode's intermediate `String` to ALL `--json` emit structs and their secret-bearing owned fields across encode/combine/split/inspect — enumerated in its own first-class entry `ms-cli-json-output-structs-bare-secret-strings` (below). This entry remains the decode-intermediate-`String` leg; the new slug carries the per-struct/per-field surface.
- **Status:** `resolved (ms-cli 0.10.0)` — cycle-15 Lane M: `decode.rs`'s `emit_json` serialized output `String` is now wrapped in `Zeroizing` (the decode-intermediate leg this entry tracked is closed as part of the broader `ms-cli-json-output-structs-bare-secret-strings` fix). `emit_text` prints the already-`Zeroizing`-wrapped `phrase` directly (no new bare intermediate).
- **Tier:** `v1+`

### `rust-codex32-zeroize-upstream` — `codex32::Codex32String` internal payload buffer has no `Zeroize`

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 2 ms-codec envelope work — surfaced while landing the Zeroizing<Vec<u8>> local in `envelope::package`.
- **Where:** Upstream crate `codex32 = "0.1"` (the `rust-codex32` repo). Affects `crates/ms-codec/src/envelope.rs::package` — `Codex32String::from_seed` copies payload bytes into its private buffer during construction; those bytes live for the `Codex32String`'s lifetime (extends until the caller's binding drops).
- **What:** `envelope::package`'s `Zeroizing<Vec<u8>>` local scrubs the `data` buffer when the function exits, but the bytes that `Codex32String::from_seed` copied into its private buffer during construction are NOT scrubbed. Mitigation is lifetime minimization at the ms-codec layer + caller-wrap discipline. Closes when upstream `rust-codex32` adds `impl Drop` + Zeroize on `Codex32String` (or when ms-codec migrates to an internally-controlled codex32 implementation).
- **Status:** `resolved` (Cycle-B, 2026-06-23, ms-codec 0.7.0) — closed via the **vendor/fork** path (`codex32-upstream-dormant-vendor-vs-accept-decision` shape A): codex32 is now vendored inline as `ms_codec::codex32`, and `Codex32String` derives `zeroize::ZeroizeOnDrop` (+ a hand-rolled length-only redacting `Debug`), so its internal payload buffer is scrubbed on drop. The dormant-upstream blocker no longer applies; a compile-time `Codex32String: ZeroizeOnDrop` bound test gates the guarantee.
- **Tier:** `external`

### `rust-codex32-upstream-pr2-recovery-bug-not-exposed` — upstream codex32 PR #2 (shamir recover padding bug); our path verified unexposed + guarded

- **Surfaced:** 2026-06-09, constellation backup/safety gap audit — upstream-repo check on the pinned `codex32 = "=0.1.0"` dep.
- **Where:** Upstream `apoelstra/rust-codex32` **PR #2** (scgbckbone, opened 2026-... [Dec 5 2025], updated Apr 16 2026, **unmerged**): "Serialization to seed & subsequent re-serialization to shares breaks shamir recover result." Root cause: padding — reconstructing a share via `Codex32String::from_seed` from decomposed `data`+metadata recovers a WRONG secret (last-nibble flip on a 16-byte/128-bit secret, `…4979 9` vs `…4979 f`).
- **What:** **Our pipeline is NOT exposed.** `ms_codec::shares::combine_shares` recovers via `Codex32String::interpolate_at` over the parsed share STRINGS (`shares.rs:236`), never the decompose-to-`data` → `from_seed` reload the bug requires — we carry the full codex32 share string end-to-end. Verified two ways: (1) structural (combine never calls `from_seed`); (2) empirical — `ms split`→`ms combine` of PR#2's exact 16-byte secret recovers it correctly across all 2-of-3 pairs; broad cross-length coverage in `tests/spike_kofn.rs` (claim b) + `shares.rs::combine_round_trip_entr_and_mnem_all_lengths` is GREEN. Added a NAMED regression anchor: `crates/ms-codec/tests/codex32_upstream_recovery_regression.rs` (pins PR#2's exact secret round-tripping correctly — fails loudly with a pointer if a future `codex32` bump reintroduces the bug on our path).
- **Status:** `resolved` (our exposure: NONE, verified + guarded). The upstream PR remains open on a dormant crate. **Cycle-B update (2026-06-23):** codex32 is now **vendored inline** in ms-codec (`ms_codec::codex32`, ms-codec 0.7.0); the named anchor `tests/codex32_upstream_recovery_regression.rs` now guards the VENDORED `interpolate_at` recovery path (still GREEN — a future vendored-code change reintroducing the bug would trip it).
- **Tier:** `external` (upstream-tracking; no action required on our side).

### `codex32-upstream-dormant-vendor-vs-accept-decision` — the pinned codex32 crate is abandoned; decide vendor/fork vs accept

- **Surfaced:** 2026-06-09, same audit.
- **Where:** dep `codex32 = "=0.1.0"` (crates.io; source `apoelstra/rust-codex32`). Frozen at **0.1.0 since 2023-03-10**; maintainer note: "as of July 2023 the library is slated to be largely rewritten… may not be worthwhile to improve it until that rewrite arrives" — that rewrite never shipped (3 years on). crates.io carries no repository link. 0 open issues, 1 open PR (the recovery bug above).
- **What:** Both codex32-upstream items (`rust-codex32-zeroize-upstream` + PR#2 above) can never close via an upstream RELEASE — the upstream is dormant. For a steel-backup-of-funds tool sitting on a dormant secret-sharing dep, the dependency posture is a deliberate decision worth making rather than drifting: **(a) accept** (we're unexposed to the recovery bug; the zeroize gap has a working lifetime-minimization mitigation), or **(b) vendor/fork** the crate (own the fixes — adds Zeroize/Drop, de-risks the dormant dep, but takes on maintenance of the BCH/Shamir primitives). Pre-decision: keep the `=0.1.0` exact-pin (no surprise bumps) + the spike/named guards (catch any future bump that breaks invariants).
- **Status:** `resolved` (Cycle-B, 2026-06-23, ms-codec 0.7.0) — **decision MADE: (b) vendor/fork, shape A (inline).** codex32-0.1.0's 3 runtime modules are vendored byte-identical as a private `pub mod codex32` inside ms-codec; the external `codex32 = "=0.1.0"` dep is dropped from the workspace (+ ms-cli + toolkit v0.72.0). Owns the Zeroize/Drop fixes and de-risks the dormant dep; wire encoding is byte-identical (the BIP-93 + captured-golden `codex32_vendor_parity` gate proves it). CC0 LICENSE + attribution headers carried.
- **Tier:** `external`

### `codex32-error-enum-redacting-debug-defense-in-depth` — vendored `codex32::Error` keeps the upstream derived `Debug`; `InvalidChecksum` carries the full ms1 string (2 more carry provenance-bounded fields; NOT reachable today; redacting Debug would be defense-in-depth at the cost of the byte-identical-vendor invariant)

- **Surfaced:** 2026-06-23, Cycle-B post-impl review (vendored-codex32 secret-hygiene sweep, the `Codex32String` drop-scrub fold).
- **Where:** `crates/ms-codec/src/codex32/mod.rs` — `#[derive(Debug)]` on `pub enum Error` (mod.rs:69). Three variants embed the full ms1 string: `InvalidChecksum { checksum, string }` (mod.rs:86), `MismatchedHrp(String, String)` (mod.rs:102), `MismatchedId(String, String)` (mod.rs:106).
- **What:** Unlike the sibling `Codex32String` (which Cycle-B gave a hand-rolled length-only `Debug`), the vendored `codex32::Error` retains upstream's *derived* `Debug`. Strictly, only `InvalidChecksum { string }` (mod.rs:86) embeds the FULL input ms1 string; `MismatchedHrp` (mod.rs:102) and `MismatchedId` (mod.rs:106) carry provenance-bounded fields (hrp=`"ms"` / a 4-char id) that `error.rs:147-153` classifies as safe-but-dropped-for-robustness. A bare `{:?}` of the `InvalidChecksum` variant would echo the secret-bearing string. **This leak is NOT reachable today**, verified four ways: (1) the wrapper `ms_codec::Error::Codex32(_)`'s `Display` peels all 3 leaky arms before its `{safe:?}` fallback (`crates/ms-codec/src/error.rs:157-169`) and the `Debug` impl routes through the same redaction; (2) the toolkit's `friendly_ms_codec` + ms-cli surfaces redact (no bare `{:?}` of a leaky inner variant escapes); (3) no bare `{:?}` of the inner `codex32::Error` exists in `src/`; (4) the `no_echo` / Debug-redaction tests (`codex32_zeroize_debug.rs`, `inspect_report_debug_redaction.rs`, the error-Display redaction cells) prove no ≥8-char secret window reaches any surface.
- **Why deferred (by choice, NOT a defect):** Hand-rolling a redacting `Debug` on `codex32::Error` would be belt-and-suspenders defense-in-depth (it would harden against a *future* code path that `{:?}`-prints a raw inner variant before the wrapper peels it). But the Cycle-B vendor invariant is **byte-identical to upstream codex32-0.1.0 except for the two documented `Codex32String` edits** (the `ZeroizeOnDrop` derive + the redacting `Codex32String` Debug); adding a third hand-rolled impl on `Error` diverges further from that audited-against-upstream baseline. The redaction is therefore enforced at the wrapper boundary (where it is load-bearing and tested) rather than on the vendored type itself. A future cycle could revisit this trade if the vendor-divergence budget is reopened.
- **Status:** `open` (catalog — defense-in-depth, deferred-by-choice; no reachable defect today).
- **Tier:** `external` (vendored-upstream surface).

### `md-mk-private-key-surface-watch` — reopen md/mk Cycle A participation if either repo grows a private-key surface

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-md-mk` class.
- **Where:** `descriptor-mnemonic` repo (md-codec + md-cli) and `mnemonic-key` repo (mk-codec + mk-cli). Currently both hold xpub-only / descriptor-only material with no private-key buffer.
- **What:** Cycle A drops the no-scope-symmetry matrix stubs originally planned for md/mk repos because they have no secret material to audit. If either repo later gains a private-key surface (e.g., a future md-codec descriptor-binding with embedded xprv, or an mk-codec xprv passthrough), this FOLLOWUP fires and Cycle A's hygiene discipline (Zeroizing + SAFETY anchors + matrix delta) reopens for the affected sibling.
- **Why deferred:** No secret material to audit today.
- **Status:** `open` (monitoring)
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` (primary tracker), `descriptor-mnemonic/design/FOLLOWUPS.md`, `mnemonic-key/design/FOLLOWUPS.md` — same `md-mk-private-key-surface-watch` short-id.

### `bip-vector-adoption-v0_8` — cross-repo cycle: BIP-vector adoption v0.8.0

- **Surfaced:** 2026-05-13. Cycle SPEC at `mnemonic-toolkit/design/SPEC_test_vector_audit_v0_8_0.md`. Plan at `/home/bcg/.claude/plans/v0_8_0-bip-vector-adoption.md`. R1 review at `mnemonic-toolkit/design/agent-reports/v0_8_0-phase-0-spec-plan-r1.md`.
- **Where:** mnemonic-secret Phase 2 = BIP-93 inline corpus adoption in `crates/ms-codec/tests/bip93_inline_vectors.rs` (+5 valid cells + 1 parametric cell asserting all 64 BIP-93 §Invalid entries are rejected by `rust-codex32 =0.1.0`).
- **What:** This repo's contribution to the v0.8.0 cross-repo vectors-only patch cycle. Closes when the cycle's audit-matrix successor doc lands at `design/agent-reports/v0_8_0-bip-test-vector-audit-matrix.md` (Phase 4) and the patch tag is cut at Phase E. The v0.7.1 matrix's footnote of "42 invalid strings" was corrected to 64 at Phase 0 via `gh api` count of the live BIP-93 §Invalid `<code>`-bullet list.
- **Status:** `resolved 527c9c7` — ms-codec-v0.1.2 tag pushed; cycle close PR #7 merged. Companion sibling-repo tags: md-codec-v0.32.1 (descriptor-mnemonic ef00e07), mnemonic-toolkit-v0.9.1 (f036737).
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md`, `descriptor-mnemonic/design/FOLLOWUPS.md`, `mnemonic-key/design/FOLLOWUPS.md` — same `bip-vector-adoption-v0_8` short-id in each.

### `bip93-invalid-corpus-granular-error-pin` — BIP-93 §Invalid per-vector error-variant classification deferred

- **Surfaced:** 2026-05-13, v0.8.0 Phase 2 design. File-level doc-comment in `tests/bip93_inline_vectors.rs` records the deferral inline.
- **Where:** `crates/ms-codec/tests/bip93_inline_vectors.rs` — the parametric `all_invalid_vectors_rejected_by_codex32` test asserts only `is_err()`, not which `codex32::Error` variant.
- **What:** `rust-codex32 =0.1.0`'s `Error` enum is granular enough to distinguish bad-checksum vs invalid-char vs length-violation vs mixed-case. The BIP-93 §Invalid section, however, only says "These examples have incorrect checksums" and does not categorize each of the 64 entries. Pinning the variant per entry would amount to pinning `rust-codex32`'s internal classification rather than a BIP-published claim. Resolution path: classify each invalid vector by inspection (truncated HRP / mixed case / bad checksum / etc.) and assert the matching variant; tightens the test against a `rust-codex32` re-classification on a future bump.
- **Status:** `open` (coarse `is_err()` shipped at v0.8.0; granular pin is a future tightening).
- **Tier:** `v1+`
- **Companion:** None (single-repo concern).

### `manual-cli-surface-mirror` — ms-cli flag/API changes must mirror to the toolkit-side user manual

- **Surfaced:** 2026-05-07, m-format-star user manual v0.1 release in `bg002h/mnemonic-toolkit` (`manual-v0.1.0` tag; toolkit PR #1).
- **Where:** Cross-repo coordination only; no ms-codec / ms-cli source change required at filing time. Future ms-cli flag additions must touch `mnemonic-toolkit/docs/manual/src/40-cli-reference/43-ms.md` in lockstep.
- **What:** v0.1 of the m-format-star user manual lives in the `mnemonic-toolkit` repo and mirrors `ms-cli`'s 5 subcommands verbatim against ms-codec v0.1.1 / ms-cli v0.1.0. The manual's `tests/lint.sh flag-coverage` CI step parses `--help` output for each `<binary, subcommand>` pair and asserts each flag appears in the manual chapter. Adding or removing a flag in `ms-cli` without updating the manual will fail the manual-side CI on the next push to `docs/manual/`. **Companion:** primary entry `manual-cli-surface-mirror` in `mnemonic-toolkit/design/FOLLOWUPS.md`; sibling companions in `descriptor-mnemonic/design/FOLLOWUPS.md` and `mnemonic-key/design/FOLLOWUPS.md`.
- **Why filed:** the manual is a separate artifact (its own `manual-v*` versioning); without an explicit mirror invariant, sibling-side flag changes would silently drift the manual.
- **Status:** `open` (mirror invariant active for the lifetime of `mnemonic-toolkit/docs/manual/`)
- **Tier:** `cross-repo`

### `phase-2-3-low-1` — envelope.rs defensive empty-payload arm yields misleading error variant

- **Surfaced:** Phase 2+3 review r1 (`design/agent-reports/phase-2-3-envelope-encode-decode-review-r1.md` low-1).
- **Where:** `crates/ms-codec/src/envelope.rs:108` (the `payload_with_prefix.is_empty()` defensive arm).
- **What:** Returns `Error::ReservedPrefixViolation { got: 0 }`, but `got: 0` is what a *valid* prefix byte looks like — confusing in logs. Unreachable for valid v0.1 strings (rule 9 length check guarantees payload non-empty), but the code path exists for direct envelope-internal calls. Consider `Error::UnexpectedStringLength` or a dedicated invariant-broken variant.
- **Why deferred:** unreachable in practice; cosmetic-only diagnostic improvement.
- **Status:** `resolved 2026-05-03 — defensive empty-check removed entirely. Reasoning documented inline: any string that passed extract_wire_fields (≥sep+20 chars) and Codex32String::from_string (≥48 chars for short codex32) yields a payload of ≥26 codex32 symbols ≈ 16 raw bytes, so payload cannot be empty.`
- **Tier:** `v0.1-nice-to-have`

### `phase-2-3-low-2` — extract_wire_fields length-check arithmetic is cryptic

- **Surfaced:** Phase 2+3 review r1 (low-2).
- **Where:** `crates/ms-codec/src/envelope.rs::extract_wire_fields` length-check expression.
- **What:** `s.len() < sep + PAYLOAD_START_OFFSET + CHECKSUM_LEN_SHORT` is correct but reads cryptically. A comment "minimum sep+20 for any v0.1-shaped string" or refactor against `VALID_STR_LENGTHS.iter().min()` would aid readability.
- **Why deferred:** stylistic.
- **Status:** `resolved 2026-05-03 — added explanatory comment "fixed wire prefix after sep is 7 chars (threshold + 4-char id + share-index) + 13-char short checksum = 20" above the length check.`
- **Tier:** `v0.1-nice-to-have`

### `phase-1-low-1` — `Tag::try_new` wrong-length branch produces noisy diagnostic bytes

- **Surfaced:** Phase 1 review r1 (`design/agent-reports/phase-1-foundation-review-r1.md` low-1).
- **Where:** `crates/ms-codec/src/tag.rs:33-38`.
- **What:** The wrong-length branch reconstructs partial input bytes via `bytes.first().copied().unwrap_or(0)` etc., but those bytes carry no diagnostic value when `len != 4`. Could just return `Error::TagInvalidAlphabet { got: [0; 4] }`.
- **Why deferred:** cosmetic; tests assert variant only, not bytes.
- **Status:** `resolved 2026-05-03 — simplified to Err(Error::TagInvalidAlphabet { got: [0; 4] }) with explanatory comment.`
- **Tier:** `v0.1-nice-to-have`

### `phase-1-low-2` — `Error::Codex32` Display uses `{:?}` on inner

- **Surfaced:** Phase 1 review r1 (low-2).
- **Where:** `crates/ms-codec/src/error.rs::Display::fmt` Codex32 arm.
- **What:** `codex32::Error` doesn't impl Display in v0.1.0. If a future `codex32` patch adds Display, switch from `{:?}` to `{}` for user-facing messages.
- **Why deferred:** dependent on upstream change.
- **Status:** `open`
- **Tier:** `external`

### `phase-1-low-3` — `consts.rs` ceil-div could use `usize::div_ceil`

- **Surfaced:** Phase 1 review r1 (low-3).
- **Where:** `crates/ms-codec/src/consts.rs::tests` bijection test.
- **What:** `(data_bits + 4) / 5` is the standard ceil-div idiom; stable `usize::div_ceil` (Rust 1.73+) is more readable. MSRV 1.85 supports it.
- **Why deferred:** cosmetic.
- **Status:** `resolved 2026-05-03 — switched to data_bits.div_ceil(5).`
- **Tier:** `v0.1-nice-to-have`

### `phase-1-low-5` — `Error::source()` returns `None` always

- **Surfaced:** Phase 1 review r1 (low-5).
- **Where:** `crates/ms-codec/src/error.rs::std::error::Error::source`.
- **What:** Correct given `codex32::Error` lacks `std::error::Error` impl in v0.1.0. If a future `codex32` patch adds the impl, change `Codex32` arm to `Some(e)`. Tracked alongside the parallel `external`-tier note in SPEC §10.1.
- **Why deferred:** dependent on upstream change.
- **Status:** `open`
- **Tier:** `external`

### `plan-r2-nit-followups-slug-format` — Phase 1 Task 1.7 nit-format snippet uses `\`slug\`` heading style

- **Surfaced:** IMPLEMENTATION_PLAN review r1 (2026-05-03; finding nit #1).
- **Where:** `design/IMPLEMENTATION_PLAN_ms_v0_1.md` Phase 1 Task 1.7 Step 4 (FOLLOWUPS entry template).
- **What:** The template uses `### \`phase-1-low-N\`` heading. Other entries in this repo's FOLLOWUPS use kebab-case slugs without backticks. Cosmetic; verify against this file's existing entries' header style and adjust the template before Phase 1 review fires.
- **Why deferred:** template-only; doesn't affect implementation correctness.
- **Status:** `resolved 2026-05-03 — plan template updated to plain kebab-case slug heading (no backticks) per the actual style used by all real entries in this file.`
- **Tier:** `v0.1-nice-to-have`

### `plan-r2-nit-readme-step-granularity` — Phase 7 Task 7.5 README rewrite is one chunky step

- **Surfaced:** IMPLEMENTATION_PLAN review r1 (2026-05-03; finding nit #3).
- **Where:** `design/IMPLEMENTATION_PLAN_ms_v0_1.md` Phase 7 Task 7.5.
- **What:** writing-plans skill recommends 2-5 minutes per step; the README rewrite is a single ~80-line step. Consider splitting into "draft README content" + "verify links" sub-steps for cleaner progress tracking.
- **Why deferred:** cosmetic; doesn't affect content quality.
- **Status:** `wont-fix 2026-05-03 — the plan is now historical (used to drive the implementation, won't be re-executed). Splitting steps post-execution would be churn without value. Future plans should observe the 2-5-minute granularity guideline at draft time.`
- **Tier:** `v0.1-nice-to-have`

### `plan-r2-nit-rule2-comment-wording` — Phase 5 rule_2 test comment wording

- **Surfaced:** IMPLEMENTATION_PLAN review r1 (2026-05-03; finding nit #4).
- **Where:** `design/IMPLEMENTATION_PLAN_ms_v0_1.md` Phase 5 Task 5.1 `tests/negative.rs` rule_2 test (build_with HRP "mq").
- **What:** The "Note:" comment reads as if SPEC §4 mandates rule-9-before-rule-1 ordering. SPEC §4 numbers rules but doesn't strictly mandate check-order; the implementation chose rule 9 first as a defensive optimization. Reword to "implementation choice" not "SPEC mandate."
- **Why deferred:** cosmetic; doesn't affect test behavior.
- **Status:** `resolved 2026-05-03 — comment in tests/negative.rs rule_2 test reworded to clarify rule 9 ordering is an implementation choice / defensive optimization, not a SPEC requirement.`
- **Tier:** `v0.1-nice-to-have`

### `plan-r2-nit-consts-naming-style` — `consts.rs` mixes naming/value-style conventions

- **Surfaced:** IMPLEMENTATION_PLAN review r1 (2026-05-03; finding nit #5).
- **Where:** `design/IMPLEMENTATION_PLAN_ms_v0_1.md` Phase 1 Task 1.2 Step 3 (`crates/ms-codec/src/consts.rs`).
- **What:** Three naming conventions in one file: `THRESHOLD_V01: u8 = b'0'` (ASCII byte literal), `SHARE_INDEX_V01: u8 = b's'` (ASCII byte literal), `RESERVED_PREFIX: u8 = 0x00` (hex literal). Reviewer-flaggable but not behaviorally significant. Pick one convention or document why each chose its form.
- **Why deferred:** cosmetic; doesn't affect code behavior.
- **Status:** `resolved 2026-05-03 — added a Naming-convention paragraph to the consts.rs module-level doc-comment explaining the rule (ASCII byte literals for character semantics, hex literals for byte semantics; both produce u8).`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-spec-r2-nit-1` — §2.4.1 verify validation-order prose clarity

- **Surfaced:** SPEC_ms_cli_v0_1 review r2 (in-conversation; 2026-05-04).
- **Where:** `design/SPEC_ms_cli_v0_1.md` §2.4.1 step 2 prose.
- **What:** "ms1-side error first" framing reads as severity-ordering when it actually means "before phrase parsing." Add a one-line clarification at draft time of the IMPLEMENTATION_PLAN or in a SPEC patch.
- **Why deferred:** cosmetic; impl is unambiguous from §6.1.1 dispatch table.
- **Status:** `resolved 2026-05-04 — §2.4.1 prose clarified inline at user request: "first" explicitly means "earlier in validation pipeline" not severity tier.`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-spec-r2-nit-3` — §2.3.1 inspect cannot route exit 3 for future-format strings

- **Surfaced:** SPEC_ms_cli_v0_1 review r2.
- **Where:** `design/SPEC_ms_cli_v0_1.md` §2.3.1.
- **What:** Inspect on a string that fails BIP-93 parse (e.g., long-checksum framing that's actually a future v0.2+ string) returns exit 1, not exit 3. Only `verify` post-decode can route exit 3. Add a one-line acknowledgement to §2.3.1. (Since the 2026-11-26 constellation exit codes both are 2: a future format is no longer its own code, so this asymmetry is gone.)
- **Why deferred:** correctness is unaffected; users discover this via inspect's `failure_reasons` field.
- **Status:** `resolved 2026-05-04 — §2.3.1 gains explicit "Note on exit-3 routing" paragraph at user request.`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-spec-r2-nit-4` — Per-subcommand clap `about` / `after_long_help` strings unspecified

- **Surfaced:** SPEC_ms_cli_v0_1 review r2.
- **Where:** SPEC §2 (commands) + future IMPLEMENTATION_PLAN.
- **What:** SPEC doesn't pin the `--help` output text per subcommand. md-cli precedent (`crates/md-cli/src/main.rs:50, 59, 95, 144`) uses `after_long_help = "EXAMPLES:..."`. The IMPLEMENTATION_PLAN should write per-subcommand `about` + `after_long_help` strings and SPEC §2.6 should reference them.
- **Why deferred:** mechanical fill-in at IMPLEMENTATION_PLAN draft time.
- **Status:** `resolved 2026-05-04 — new §2.6 added at user request: locks `about` + `after_long_help` strings for all 5 subcommands with concrete EXAMPLES blocks.`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-spec-r2-nit-6` — JSON object key ordering not pinned

- **Surfaced:** SPEC_ms_cli_v0_1 review r2.
- **Where:** SPEC §5.
- **What:** `serde_json` preserves struct-field declaration order, but the SPEC doesn't pin this as a stability guarantee. Tools that diff outputs care. Add one sentence: "JSON object key order is the schema-declaration order (struct field order); stable across v0.1.x."
- **Why deferred:** convention rather than requirement; impl observably stable.
- **Status:** `resolved 2026-05-04 — §5 preamble adds the stability note at user request.`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-spec-r2-nit-7` — Encoder edge-case enumeration in §2.1

- **Surfaced:** SPEC_ms_cli_v0_1 review r2.
- **Where:** SPEC §2.1 "Encoder pre-checks".
- **What:** `--phrase ""`, `--phrase " "`, `--hex ""`, `--hex "ZZ"` produce specific errors but aren't enumerated. All hit exit 1 (Bip39 BadWordCount / Bip39 BadWordCount / PayloadLengthMismatch / BadInput); exit 2 since the 2026-11-26 constellation exit codes, and the two empty ones now say `the input is empty (--phrase)` / `(--hex)`. Adding the enumeration removes test-surface ambiguity.
- **Why deferred:** behaviors are unambiguous; spec can be tightened at IMPLEMENTATION_PLAN time when test fixtures are written.
- **Status:** `resolved 2026-05-04 — §2.1 "Encoder pre-checks" gains a 10-row edge-case table at user request: empty/whitespace/short/odd/non-hex/conflict/missing inputs each map to specific CliError + exit code.`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-plan-r2-nit-N1` — `verify --phrase` uses single `args.language` for both supplied phrase parse + entropy re-derivation

- **Surfaced:** IMPLEMENTATION_PLAN_ms_cli_v0_1 review r2 (in-conversation; 2026-05-04).
- **Where:** `cmd/verify.rs::run` (per IMPLEMENTATION_PLAN Phase 2 Task 2.5).
- **What:** Round-trip check parses supplied phrase with `args.language` AND re-derives mnemonic from decoded entropy with `args.language` — so the comparison happens in language space rather than entropy space. If a user originally encoded with English but supplied `--language french` along with a French phrase, both `parse_in(French)` succeeds (assuming the French phrase has valid checksum) and `from_entropy_in(French)` produces a French mnemonic; the comparison agrees if the user's French phrase happens to encode the same entropy. This is semantically correct (verifies the language-and-phrase tuple round-trips) but doesn't catch "user encoded with English, recorded the French translation, supplied the French translation at verify time" — which would round-trip OK under French even though the originally-engraved card was English-derived. SPEC §6.3 hazard surfaces this orthogonally via the language warning; verify could surface a stronger warning when args.language differs from the encoder's claimed language at engrave time, but ms1 v0.1 wire format doesn't carry that.
- **Why deferred:** correctness for the documented use case; the failure mode requires a language change between encode and verify which is itself an inconsistency the user should have caught at the SPEC §6.3 hazard surface.
- **Status:** `open`
- **Tier:** `v0.1-nice-to-have`

### `ms-cli-v01-plan-r2-nit-N3` — `parse_hex_entropy` defers length-set validation to `ms_codec::encode`

- **Surfaced:** IMPLEMENTATION_PLAN_ms_cli_v0_1 review r2 (2026-05-04).
- **Where:** `cmd/encode.rs::parse_hex_entropy` (per IMPLEMENTATION_PLAN Phase 2 Task 2.2).
- **What:** Hex like `--hex 0011223344` (5 bytes) passes hex parse and is handed to `ms_codec::encode`, which rejects with `PayloadLengthMismatch` (mapped to CliError::PayloadLengthMismatch — exit 1; exit 2 since the 2026-11-26 constellation exit codes). User sees `tag "entr" payload length 5 not in expected set [16, 20, 24, 28, 32]`. Functionally correct but the message wording comes from ms-codec rather than a hex-specific pre-check. SPEC §2.1 edge-case row would prefer "hex decodes to 5 bytes; expected 16/20/24/28/32" wording.
- **Why deferred:** Functionally identical exit code + similar message; cosmetic improvement only.
- **Status:** `open`
- **Tier:** `v0.1-nice-to-have`

### `ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility` — v0.1 `0x00`-prefix-byte design overflows BIP-93 codex32's long-code length bracket for `seed` / `xprv` payloads

- **Surfaced:** 2026-05-03 pre-SPEC spike against `rust-codex32 = "=0.1.0"` (in conversation; before SPEC drafted). Companion mirrors: same-id entry in `mnemonic-key/design/FOLLOWUPS.md` and `descriptor-mnemonic/design/FOLLOWUPS.md`, both at tier `cross-repo`.
- **Where:** SPEC (not yet drafted), `BRAINSTORM_ms_v0_1.md` Q4 closure (locks `seed`/`entr`/`xprv` payload set), `MIGRATION.md` invariant 1 (locks the `0x00` reserved-prefix byte), and the meta-plan `/home/bcg/.claude/plans/c-ultimately-what-we-quirky-avalanche.md` §"ms-codec v0.1 architecture" / §"v0.2 migration seam" / §"RESERVED_TAG_TABLE".
- **What:** BIP-93 codex32 (per the BIP itself, and as implemented in `rust-codex32 = "=0.1.0"`) accepts only two specific length brackets — short (raw payload 16-44 B) and long (raw payload 63-64 B). The locked v0.1 wire format prepends a `0x00` reserved-prefix byte to the raw secret to enable the v0.2 non-breaking migration; this pushes a 64-B BIP-32 master seed to a 65-B effective payload (128-char string, one past the long-bracket max of 127). Empirical spike (encode→decode against `rust-codex32 v0.1.0` over data sizes 60..82) confirmed: encoder produces a string the decoder rejects with `InvalidLength` for every size outside {16-44, 63-64} bytes. `xprv` (78 B) was never inside any BIP-93 bracket, with or without the prefix. Three locked decisions interact (payload set {seed, entr, xprv} + `0x00` reserved-prefix byte + exact-pin `=0.1.0` no-fork), but at most two are simultaneously satisfiable.
- **Why deferred:** Surfaces SPEC-blocker *before* the SPEC is drafted; cannot be deferred. Logged here so future sessions / sibling-repo readers see the discovery provenance once a remediation lands. Active candidates (in conversation): (A) drop `seed`/`xprv`; v0.1 = `entr` only — strongest fit given the engraving thesis. (B) drop the `0x00` prefix; v0.1 uses `id` as sole discriminator and the v0.2 migration loses the non-breaking-for-v0.1-strings property. (C) vendor/fork `rust-codex32` with a wider long-code — requires re-deriving BCH parameters, much heavier than originally framed.
- **Workflow lesson:** the plan-mode r1..r5 reviewer loop did logical/architectural review without an execute-encode/decode-against-locked-deps spike. Five rounds missed the issue. Future wire-format plans riding on locked external deps should include an explicit "verify round-trip against the actual pinned dep before locking the plan" step, parallel to the existing `audit_before_extending` memory entry.
- **Status:** `resolved 2026-05-03 — Option A locked + shipped in ms-codec v0.1.0 (tag ab374ed). v0.1 narrowed to entr-only; seed/xprv reserved-not-emitted with decoder rejection (Error::ReservedTagNotEmittedInV01) and encoder symmetry (SPEC §3.5.1). 50 tests passing including the forward-compat 1..=255 prefix-byte sweep that locks the v0.2-migration contract from day 1. BIP-32 master seed backup use case preserved via the BIP-39 phrase → entropy → ms1 entr → engrave → recover → BIP-39 mnemonic → PBKDF2 routing in SPEC §1.2 / README. Cross-repo mirrors in mk1 + md1 closed in lockstep.`
- **Tier:** `v0.1-blocker`

### `ms-kofn-json-wire-shape-ungated` — `ms split`/`combine`/`inspect`-share + `mnemonic ms-shares` `--json` wire-shapes (and the `--to` value-enum) are NOT schema_mirror-gated

- **Surfaced:** 2026-06-03, ms K-of-N v0.2 cycle Phase 4 (Task 4.2c) — ms-codec 0.4.0 / ms-cli v0.7.0 / mnemonic-toolkit v0.40.0.
- **Where:** `crates/ms-cli/src/cmd/{split.rs,combine.rs,inspect.rs}` (the `--json` emit paths); toolkit `crates/mnemonic-toolkit/src/cmd/ms_shares.rs` (`split`/`combine` `--json` emit). GUI mirror `mnemonic-gui/src/schema/{ms.rs,mnemonic.rs}` (the consumer of the *flag-name* projection).
- **What:** The new K-of-N surface adds `--json` output objects that downstream GUI consumers may parse: `ms split --json` → `{ shares, k, n, id, kind, language? }`; `ms combine --json` → the recovered-secret object; `ms inspect --json` of a share → `{ kind: "share", threshold, id, index }` (with the payload-kind/`prefix_byte` fields suppressed); `mnemonic ms-shares split --json` → `{ "shares": [...] }`; `mnemonic ms-shares combine --json` → the recovered-secret object. The `schema_mirror` gate (`mnemonic-gui/tests/schema_mirror.rs` + `schema_mirror_secret_drift.rs`) enforces ONLY clap **flag-NAME** parity (plus the per-flag `secret` projection) — it does NOT gate the runtime `--json` **wire-shape** of any of these subcommands, nor the `combine --to` value-enum dropdown contents (`phrase|entropy|ms1`). A wire-shape change (renamed/added/removed JSON key, or a new `--to` value) will NOT trip any automated drift gate; it accumulates silently until a GUI consumer mis-parses at runtime.
- **Why deferred:** This is the documented standing posture for ALL toolkit/sibling `--json` wire-shapes (per `mnemonic-toolkit/CLAUDE.md` "Scope of the gate — clap flag-NAME parity, NOT JSON wire-shape"; the broader generalization is the toolkit FOLLOWUP `schema-mirror-flag-name-vs-wire-shape-conceptual-clarification` option (b), v0.30+). Downstream consumers self-update via the **paired-PR rule**: any `--json` wire-shape or `--to` value-enum change to this K-of-N surface MUST land a same-cycle (or paired sibling) PR on `mnemonic-gui` that updates the consumer. This entry records the K-of-N instances so a future wire-shape edit knows where the un-gated consumers live.
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` entry `ms-kofn-json-wire-shape-ungated` (toolkit-side mirror); generalization tracked at toolkit `schema-mirror-flag-name-vs-wire-shape-conceptual-clarification`.
- **Status:** `open` (standing-posture / paired-PR tracking — fires no automated gate by design).
- **Tier:** `cross-repo`

### `ms-codec-inspect-report-payload-bytes-bare-and-debug` — public `inspect()` returns raw entropy in a `#[derive(Debug)]` struct with a bare `Vec<u8>` field

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #1, headline). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** raw BIP-39 entropy `Vec<u8>` / class 1 (bare buffer) + class 2 (Debug leak).
- **Where:** `crates/ms-codec/src/inspect.rs:34` (`#[derive(Debug, Clone)]`), `:36-56` (`pub struct InspectReport`), `:48` (`pub payload_bytes: Vec<u8>`), `:80-103` (populated from the decoded payload). Verified vs current `origin/master`.
- **What:** `InspectReport` is the one PUBLIC codec API surface that hands back un-wrapped raw entropy: it derives `Debug` over a bare `pub payload_bytes: Vec<u8>`, so any `{:?}` / `expect` / log of the report (or a wrapper deriving Debug over it) dumps the full seed, and the `Vec<u8>` lives un-scrubbed until drop.
- **Fix direction:** stop deriving `Debug` over the raw bytes (hand-roll `Debug` to redact `payload_bytes`, mirroring the `ms-codec-error-display-echoes-input` precedent) and/or hold the field as `Zeroizing<Vec<u8>>` — both at the public-API boundary, so callers inherit redaction + scrub.
- **Severity:** **High** (codec-library leak-to-Debug of root entropy + bare buffer; both escalation triggers fire — the single public codec entry point returning raw secret bytes in a Debug-printable, non-scrubbing container).
- **Status:** `resolved (ms-codec 0.6.0)` — cycle-15 Lane M, Design A: `payload_bytes: Zeroizing<Vec<u8>>` + hand-rolled redacting `Debug` (`[REDACTED; N bytes]`); marquee Debug-redaction RED test. `PartialEq` left underived; `Deref` keeps readers green.
- **Tier:** secret-hygiene.
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — siblings in `mnemonic-toolkit` (bip85 / electrum / seedqr derived-output) and `mnemonic-gui` (run-holders); toolkit cycle-14 / L22 closed the clap-arg/handler-field leg, this is the codec/output leg.

### `ms-codec-decode-scrub-defeated-by-clone-into-bare-vec` — `decode()` "scrub" `.clone()`s the entropy into a fresh bare `Vec`, adding an un-scrubbed copy

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #2). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** entropy `Vec<u8>` / class 1 (bare buffer) + class 6 (intermediate not effectively scrubbed).
- **Where:** `crates/ms-codec/src/decode.rs:82-83` (Entr arm) and `:89-90` (Mnem arm). Verified vs current `origin/master`.
- **What:** The scrub pattern is `let scrubbed: Zeroizing<Vec<u8>> = Zeroizing::new(data); let p = Payload::Entr((*scrubbed).clone());` — the `.clone()` allocates a FRESH bare `Vec<u8>` that becomes the live public payload (never scrubbed); the `Zeroizing` only scrubs the already-moved-from `data`. Net effect is an EXTRA un-scrubbed heap copy, not a removed one, and the lint anchors on `let scrubbed: Zeroizing<Vec<u8>>` so it reads GREEN while the clone defeats the intent.
- **Fix direction:** drop the redundant `.clone()` — move the (already de-Zeroized) bytes straight into the public `Payload` (the public boundary is bare-by-design per `ms-codec-payload-zeroize-public-api`, so the honest move is strictly fewer copies than the clone), and tighten the lint so it cannot read GREEN on a clone-into-bare-`Vec`.
- **Severity:** **Med** (entropy-in-bare-buffer in the codec library; a zeroize that visibly does the opposite of its stated purpose is worse than honest caller-wrap, and the lint gives false assurance).
- **Status:** `resolved (ms-codec 0.6.0)` — cycle-15 Lane M: the deref-clone is removed (bytes move straight into `Payload`); the theater lint row is dropped and replaced by a negative-anchor test (`decode_has_no_clone_into_bare_vec`).
- **Tier:** secret-hygiene.
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — siblings in `mnemonic-toolkit` (bip85 / electrum / seedqr derived-output) and `mnemonic-gui` (run-holders); toolkit cycle-14 / L22 closed the clap-arg/handler-field leg, this is the codec/output leg.

### `ms-codec-share-strings-not-zeroized-encode-and-combine` — codex32 share strings + the secret-at-S held in bare `String`-backed types across the whole share spine

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #3). Audited against `origin/master` @ `e80ea3b`. Broadens the tracked `[obs] recovered-secret-string-not-zeroized` (audit-2026-06-10-backlog) from the single recovered-`secret` binding to the full per-binding surface.
- **Secret type / gap class:** codex32 share strings + the full secret-at-S / class 1 (bare buffer) + class 4 (`String`-backed copies escaping).
- **Where:** `encode_shares`: `secret_s: Codex32String` (`shares.rs:130`, the FULL secret at index S), `defining: Vec<Codex32String>` (`:136`), `distributed: Vec<String>` (`:148`), `single` (`:115`). `combine_shares`: `parsed: Vec<Codex32String>` x2 (`:195,210`, every INPUT share), `secret: Codex32String` (`:281`, the recovered full secret), plus the `.clone()` copies `from_string(s.clone())` (`:197`) and `c.to_string().to_ascii_lowercase()` (`:213`). Verified vs current `origin/master`.
- **What:** `Codex32String` is a newtype over `String` (codex32-0.1.0) with NO Drop/Zeroize, so every share string and the secret-at-S string is held bare and dropped un-scrubbed. Each is secret-equivalent (any share leaks partial secret; `secret_s` / the recovered `secret` leak everything). Only the recovered-`secret` binding is currently tracked (`[obs]`); the `parsed` input vectors, `secret_s`, and the clone copies are the same class but un-enumerated.
- **Fix direction:** root cause is the dormant-upstream `rust-codex32-zeroize-upstream` (a `Drop`/`Zeroize` on `Codex32String`) — so the realistic close path is the vendor/fork decision in `codex32-upstream-dormant-vendor-vs-accept-decision`; meanwhile minimize lifetimes and (where cheap) hold the `Vec<u8>`-shaped intermediates in `Zeroizing`. This entry's job is to give that vendor/fork decision the full secret surface (all ~7 bindings, not just one).
- **Severity:** **Med** (codec-library secret material in bare `String`-backed buffers; **arguably High** for `secret_s` and the recovered `secret`, which are total-leak-equivalent).
- **Status:** `resolved` (Cycle-B, 2026-06-23, ms-codec 0.7.0) — the codex32 vendor/fork (shape A inline) closed the root cause: `Codex32String` now derives `ZeroizeOnDrop`, so every share-spine `Codex32String` binding (`secret_s`, `defining`, the `parsed` input vectors x2, the recovered `secret`, `derived`) auto-scrubs on drop. The sole residue is the **public return value** `distributed: Vec<String>` (`shares.rs:148`) + its `.to_string()` copies — irreducibly a caller-responsibility leg (it IS the function's output), honestly documented as such (no false GREEN). The cycle-15 `Vec<u8>` wraps remain. Supersedes the `[obs] recovered-secret-string-not-zeroized` backlog item.
- **Tier:** secret-hygiene (root cause `external`, upstream-blocked via `rust-codex32-zeroize-upstream`).
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — siblings in `mnemonic-toolkit` (bip85 / electrum / seedqr derived-output) and `mnemonic-gui` (run-holders); toolkit cycle-14 / L22 closed the clap-arg/handler-field leg, this is the codec/output leg. Roots in `rust-codex32-zeroize-upstream` + `codex32-upstream-dormant-vendor-vs-accept-decision`.

### `ms-cli-inspect-intake-and-entropy-not-zeroized` — `ms inspect` is the lone ms1-intake command that does NOT wrap its input in `Zeroizing`

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #5). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** ms1 string (seed-secret-equivalent) + raw entropy / class 1 (bare buffer).
- **Where:** `crates/ms-cli/src/cmd/inspect.rs:33` (`let ms1 = read_input(...)` — NOT `Zeroizing`-wrapped), `:34` (`ms_codec::inspect(&ms1)` → bare `InspectReport.payload_bytes` per #1), `:217,247` (`hex::encode(&report.payload_bytes)`). Verified vs current `origin/master`.
- **What:** `ms inspect` is the ONLY ms1-intake command that holds its input in a bare `String` (contrast decode.rs / verify.rs / derive.rs / repair.rs, all `Zeroizing`-wrapped); it also carries the bare `payload_bytes` from finding #1, and prints the full entropy hex on stdout while holding it un-scrubbed.
- **Fix direction:** wrap the `read_input` result in `Zeroizing<String>` to match the sibling intake commands (and let finding #1's `InspectReport` redaction/scrub cover the report bytes).
- **Severity:** **Med** (CLI intake of seed-secret-equivalent material in a bare buffer; the lone asymmetry vs every sibling intake — not enumerated in the zeroize lint's rows).
- **Status:** `resolved (ms-cli 0.10.0)` — cycle-15 Lane M: `inspect.rs` ms1 intake → `Zeroizing<String>`; lint row added; `InspectReport.payload_bytes` redaction/scrub covered by #1.
- **Tier:** secret-hygiene.
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — toolkit cycle-14 / L22 closed the clap-arg/handler-field leg; this is the CLI-intake/output leg.

### `ms-cli-repair-intake-and-report-strings-not-zeroized` — `ms repair` holds the ms1 input + corrected ms1 + report chunks in bare `String`s

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #6). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** ms1 string (seed-secret-equivalent) / class 1 (bare buffer) + class 4 (copies escaping).
- **Where:** `crates/ms-cli/src/cmd/repair.rs:75` (`let original = read_input(...)` — bare `String`), `:63-70` (`struct RepairDetail { original_chunk: String, corrected_chunk: String }`, fields `:65-66`), `:89` (`original.clone()`), `:90,94` (`corrected_chunk.clone()` + `vec![corrected_chunk]`). Verified vs current `origin/master`.
- **What:** `ms repair`'s ms1 input is held bare, cloned into `RepairDetail.original_chunk`/`corrected_chunk` (both bare `String`), and the corrected ms1 — itself a valid, decodable secret string — is collected into `corrected_chunks: Vec<String>`; the whole path carries seed-secret-equivalent material in multiple un-scrubbed buffers.
- **Fix direction:** wrap the `read_input` result + the corrected-chunk vector in `Zeroizing`, and hold `RepairDetail`'s chunk fields as `Zeroizing<String>` (or scrub on the build→emit→drop boundary).
- **Severity:** **Med** (CLI carries seed-secret-equivalent ms1 strings across multiple bare copies; repair re-emits a fully-valid recoverable ms1 — not in the zeroize lint's rows).
- **Status:** `resolved (ms-cli 0.10.0)` — cycle-15 Lane M: ms1 intake + corrected-chunks vector → `Zeroizing`; `RepairDetail` chunk fields → `Zeroizing<String>` and its `#[derive(Debug)]` DROPPED (RULE Z-DEBUG; no `{:?}` consumer); negative-anchor test `repair_detail_does_not_derive_debug` + intake/chunk-field lint rows.
- **Tier:** secret-hygiene.
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — toolkit cycle-14 / L22 closed the clap-arg/handler-field leg; this is the CLI-intake/output leg.

### `ms-cli-derive-xpriv-master-not-zeroized` — derived master/account `Xpriv` (root private key) held in a bare rust-bitcoin type

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #7). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** master/account `bitcoin::bip32::Xpriv` (private key derived from seed) / class 1 (bare third-party type, upstream-blocked).
- **Where:** `crates/ms-cli/src/cmd/derive.rs:226` (`Xpriv::new_master(...)` → `master`), `:238-239` (`master.derive_priv(...)` → `acct_xpriv`); the source seed at `:217-218` IS `Zeroizing<[u8; 64]>` + mlock-pinned (good). (Pre-Wave-2 lines were `:220` / `:232-233`; the Wave-2 `ScrubbedXpriv` rewire shifted the derivation sites to `:226` / `:238-239`.) Verified vs current `origin/master`.
- **What:** The seed is scrubbed+pinned, but the derived `master` and `acct_xpriv` `Xpriv` values hold the root/account PRIVATE keys and have no Drop/Zeroize (rust-bitcoin), so they sat bare until scope-end — same third-party-blocked class as the tracked `rust-bip39-mnemonic-zeroize-upstream`, but for `Xpriv`. `ms derive` is the only place an actual xpriv is materialized.
- **Fix direction:** DONE (in-repo leg) — the two derived `Xpriv` values are now confined in a binary-private move-only `ScrubbedXpriv` newtype whose `Drop` does a best-effort byte-scrub (`SecretKey::non_secure_erase()` + a `write_volatile` chain_code zero-write); `master_fingerprint`/`account_xpub` are materialized before either wrapper drops, so output is byte-identical. The residual CLEAN fix (a `Zeroize`/non-`Copy` `Xpriv`) is upstream-blocked, tracked as `rust-bitcoin-xpriv-zeroize-upstream`.
- **Severity:** **Med** (live root private key in a bare third-party type; defense-in-depth).
- **Status:** `resolved (in-repo leg, ms-cli 0.11.0)` — Wave-2 ms lane: best-effort byte-scrub of the derived master/account `Xpriv` via the `ScrubbedXpriv` newtype (mirrors the toolkit's R0-blessed v0.70.0 pattern); lint row + count (13→14) + byte-identical-output regression + compile-time move-only guard + runtime drop-witness. The seed stays `Zeroizing` + mlock-pinned. RESIDUAL: only the clean `Zeroize`/non-`Copy` `Xpriv` stays upstream-blocked → `rust-bitcoin-xpriv-zeroize-upstream` (stays open).
- **Tier:** secret-hygiene (residual root cause `external`, rust-bitcoin upstream).
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — siblings in `mnemonic-toolkit` (bip85 / electrum / seedqr derived-output) and `mnemonic-gui` (run-holders); toolkit cycle-14 / L22 closed the clap-arg/handler-field leg, this is the derived-output leg.

### `rust-bitcoin-xpriv-zeroize-upstream` — `bitcoin::bip32::Xpriv` has no `Zeroize`/`Drop` (root/account private key held bare)

- **Surfaced:** 2026-06-21, cycle-15 Lane M (filed while landing the `ms-cli-derive-xpriv-master-not-zeroized` PARTIAL). The `Xpriv` analogue of `rust-bip39-mnemonic-zeroize-upstream`. Audited against `mnemonic-secret origin/master` @ `6f9f60b`.
- **Secret type / gap class:** master/account `bitcoin::bip32::Xpriv` (private key derived from seed) / class 1 (bare third-party type, upstream-blocked).
- **Where:** Upstream crate `bitcoin = "0.32"` (rust-bitcoin). Affects `crates/ms-cli/src/cmd/derive.rs:226` (`Xpriv::new_master` → `master`), `:238-239` (`master.derive_priv` → `acct_xpriv`). `Xpriv` is `#[derive(Copy)]` and implements no `Zeroize`/`Drop`, so a CLEAN (spill-proof) scrub of the derived private keys is not authorable in-repo; the Wave-2 in-repo `ScrubbedXpriv` is best-effort only.
- **What:** `ms derive` is the only place an actual xpriv is materialized. The source seed IS `Zeroizing<[u8;64]>` + mlock-pinned, and the named-binding residue is now best-effort byte-scrubbed (Wave-2 `ScrubbedXpriv`), but the `Copy`-spilled transient bit-copies the compiler may have made remain unreachable until rust-bitcoin drops `Copy` + adds `Zeroize`.
- **Fix direction:** upstream — add a `Zeroize`/`ZeroizeOnDrop` impl AND drop the `Copy` derive on rust-bitcoin's `Xpriv` (a breaking change). Until then, the in-repo best-effort byte-scrub ships (`ms-cli 0.11.0`, `ScrubbedXpriv`); this entry tracks only the clean upstream close.
- **Severity:** **Med** (live root private key in a bare third-party type; defense-in-depth, upstream-blocked).
- **Status:** `open` (upstream-blocked — the in-repo best-effort scrub now ships in `ms-cli 0.11.0`; only the clean `Zeroize`/non-`Copy` `Xpriv` remains, which cannot be authored in-repo).
- **Tier:** secret-hygiene (root cause `external`, rust-bitcoin upstream).
- **Companion:** the `Xpriv` analogue of `rust-bip39-mnemonic-zeroize-upstream`; the in-repo leg `ms-cli-derive-xpriv-master-not-zeroized` is now `resolved (in-repo leg, ms-cli 0.11.0)` via the best-effort `ScrubbedXpriv` byte-scrub.

### `ms-cli-json-output-structs-bare-secret-strings` — all `--json` emit structs carry secret hex/phrase/shares/ms1 in bare owned `String`s

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #8). Audited against `origin/master` @ `e80ea3b`. Broadens the tracked `ms-cli-decode-emit-zeroize-intermediate` (decode-only) to the per-struct / per-field surface across encode/combine/split/inspect.
- **Secret type / gap class:** entropy hex / phrase / shares / ms1 in bare `String` / class 1 (bare buffer) + class 4 (copies escaping).
- **Where:** `crates/ms-cli/src/format.rs` — `EncodeJson.entropy_hex` (`:61`), `DecodeJson.entropy_hex`+`.phrase` (`:100-101`), `CombineJson.entropy_hex`+`.phrase`+`.ms1` (`:86-89`), `SplitJson.shares: Vec<String>` (`:69`), `InspectReportJson.payload_bytes_hex` (`:129`); plus each `emit_json`'s `let s = to_string(&json)` serialized buffer. Verified vs current `origin/master`.
- **What:** Every `--json` emit struct holds secret material (hex entropy, full phrase, full share set, ms1) as bare owned `String`/`Vec<String>` fields, plus the serialized output `String`; none are `Zeroizing`. Short-lived (build → serialize → drop) but plaintext-secret in un-scrubbed heap until drop.
- **Fix direction:** hold the secret-bearing fields (and the serialized output `String`) in `Zeroizing` (or scrub on the build→serialize→drop boundary) — consistent with the broader decode-emit treatment in `ms-cli-decode-emit-zeroize-intermediate`.
- **Severity:** **Low** (STDOUT-LEAK-adjacent — the data goes to stdout by design one syscall later; defense-in-depth only).
- **Status:** `resolved (ms-cli 0.10.0)` — cycle-15 Lane M: the serialized secret-bearing output `String` is wrapped in `Zeroizing` before `println!` across encode/decode/combine/split/inspect/repair. (verify/share/derive JSON carry no private material — word counts / xpub / fingerprint — left bare.) The parent decode-intermediate leg `ms-cli-decode-emit-zeroize-intermediate` is now covered.
- **Tier:** secret-hygiene (defense-in-depth; broadens `ms-cli-decode-emit-zeroize-intermediate`).
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — toolkit cycle-14 / L22 closed the clap-arg/handler-field leg; this is the CLI-output leg.

### `ms-cli-verify-derived-to-string-temp-not-wrapped` — `emit_round_trip_ok` materializes the full phrase in an un-wrapped `to_string()` temp

- **Surfaced:** 2026-06-21, secret-key-material hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-mnemonic-secret.md`, finding #9, low-confidence). Audited against `origin/master` @ `e80ea3b`.
- **Secret type / gap class:** BIP-39 phrase `String` / class 1 (bare buffer).
- **Where:** `crates/ms-cli/src/cmd/verify.rs:170` (`_mnemonic.to_string()` inside `emit_round_trip_ok`, fn at `:169`). (Report cited `:146`; verified-current line is `:170` — the cycle-8 verify changes shifted it.) The main compare path at `:116-118` IS wrapped via `derived_str`/`supplied_str`. Verified vs current `origin/master`.
- **What:** `emit_round_trip_ok` calls `_mnemonic.to_string()` to count words — a bare temporary `String` holding the FULL phrase, not `Zeroizing`-wrapped, dropped un-scrubbed. One un-wrapped full-phrase temp slips past the otherwise-thorough verify zeroize discipline.
- **Fix direction:** wrap the `to_string()` temp in `Zeroizing` (or count words off the already-wrapped `derived_str` rather than re-materializing).
- **Severity:** **Low** (a single short-lived phrase temp on the success path; defense-in-depth).
- **Status:** `resolved (ms-cli 0.10.0)` — cycle-15 Lane M: `emit_round_trip_ok` counts words off a `Zeroizing<String>` temp (`wc_src`); the existing FALSE-GREEN verify lint row (anchored `derived_str` at `:117`) is RE-POINTED to the `emit_round_trip_ok` site so it actually guards the former `:170` leak.
- **Tier:** secret-hygiene (defense-in-depth).
- **Companion:** part of the constellation-wide "derived-output + codec-library-internal secret-`String`/`Vec` not zeroized" pattern surfaced by the 2026-06-21 secret-keymat sweep — toolkit cycle-14 / L22 closed the clap-arg/handler-field leg; this is the CLI-output leg.

---

## Resolved items

(none yet)

### `mnemonic-gui-schema-mirror` — companion to `bg002h/mnemonic-gui` schema gate

- **Companion:** `bg002h/mnemonic-gui` `FOLLOWUPS.md` entry `mnemonic-gui-schema-mirror`; CI gate at `.github/workflows/schema-mirror.yml`.
- **Where:** This CLI's clap-derive `Args` blocks for every subcommand the GUI surfaces (v0.1: `ms inspect`; v0.2+: encode/decode/verify/vectors). Also `crates/ms-cli/src/cmd/gui_schema.rs` (the SPEC §7 reflection emitter shipped in `ms-cli-v0.2.0`).
- **What:** The `mnemonic-gui` GUI mirrors this CLI's clap-derive flag surface at pinned tag `ms-cli-v0.1.0` (regex path) / `ms-cli-v0.2.0`+ (JSON path via `ms gui-schema`). Any flag add / remove / rename / `conflicts_with` / `required_unless_present_any` change in this repo's CLI surface must land in lockstep with a companion `mnemonic-gui` PR that bumps the schema + the `pinned-upstream.toml` tag for this CLI. The `mnemonic-gui` CI gate runs `cargo install --locked --git <this-repo> --tag <pin>` + `cargo test --test schema_mirror`, so drift surfaces as a CI failure.
- **Phase C.2 (v0.2):** `ms gui-schema` subcommand added — emits SPEC §7 JSON via `clap::CommandFactory` reflection. Stays in lockstep with `Cli` automatically (no parallel hand-written table to maintain).
- **Status:** `open` (mirror-invariant; tracking only — every flag-surface PR carries this lockstep work).
- **Tier:** `v1 / mirror-invariant`

### `mnem-wordlist-language-hint-on-wire` — v0.2+ payload kind embedding the BIP-39 wordlist language

- **Surfaced:** 2026-05-30, constellation feature-coverage survey → Theme-C cycle-prep recon (`mnemonic-toolkit/cycle-prep-recon-theme-c-footguns.md`, item 1).
- **Where:** reserved tag `mnem` (`crates/ms-codec/src/consts.rs:39` `RESERVED_NOT_EMITTED_V01`); hazard documented at SPEC §6.3 (`design/SPEC_ms_v0_1.md:59`) + `crates/ms-codec/README.md:42`.
- **What:** ms1 v0.1 does not carry the BIP-39 wordlist language on the wire — a non-English user recovering via an English-defaulted *third-party* wallet silently derives a different BIP-32 master seed → different addresses → empty wallet. (Note: `ms decode` ITSELF is not silent — it loud-annotates "DEFAULT" on stdout AND stderr when `--language` is omitted, `crates/ms-cli/src/cmd/decode.rs:43`; the residual risk is other software.) A `mnem` payload kind (entropy + wordlist-language discriminant) makes the card self-describing so ANY decoder is unambiguous.
- **Scope note:** NOT an independent small fix — `mnem` rides the **v0.2 prefix-byte migration** (`0x00`/`0x01` discriminator, SPEC §1.3 `:24-29`), the same framing K-of-N share encoding and the `seed`/`xprv`/`prvk` kinds all require. Sequence WITH the ms-v0.2 cycle, not standalone.
- **Status:** `resolved` (2026-06-02) — **ms-codec 0.3.0 + ms-cli 0.6.0 + mnemonic-toolkit v0.39.0** (crates.io + tags `ms-codec-v0.3.0`/`ms-cli-v0.6.0`/`mnemonic-toolkit-v0.39.0`). Implemented as the `mnem` payload kind behind a **`0x02` prefix byte** (byte-aligned `[0x02][language][entropy]`; the 4-bit-packed form was unconstructible for 3/5 lengths under codex32 `sanity_check`). `ms encode` auto-routes non-English phrases → `mnem`; `ms decode`/`inspect` surface the wire language; the toolkit faithfully DERIVES with + EMITS the per-card wire language (closing the footgun for third-party AND in-toolkit recovery). English/entr byte-identical. K-of-N was de-scoped to a separate later cycle (the prefix-byte migration that `mnem` rides is now shipped, so K-of-N keys on the threshold field — see `SPEC_ms_v0_1.md` §5). SPEC `design/SPEC_ms_mnem_wordlist_language.md`; audit trail `design/agent-reports/ms-mnem-*`.
- **Tier:** `v0.2-feature`.

### `ms-codec-error-display-echoes-input` — ms-codec `Error` Display echoes raw input (the secret share) for checksum/HRP failures

- **Surfaced:** 2026-06-11, mnemonic-toolkit stress Cycle C R0 (fuzzing brainstorm, `mnemonic-toolkit/design/agent-reports/cycle-c-fuzzing-r0-round1-review.md` [C1]) — found at REVIEW time while designing the `ms1_no_secret_leak` fuzz oracle, before any fuzzing.
- **Where:** `crates/ms-codec/src/error.rs:118` Displays `Error::Codex32(e)` as `write!(f, "codex32 parse error: {:?}", e)`, and codex32-0.1.0 carries the FULL input string inside its String-bearing variants (`InvalidChecksum { string }`, `MismatchedHrp(String, String)`, `MismatchedId(String, String)`). A single bit-flip of a valid ms1 share → checksum failure → `Codex32(InvalidChecksum)` → the error string contains every substring of the secret share's data-part. Also `Error::WrongHrp { got }` (`error.rs:122`) echoes the attacker-/input-controlled observed HRP; a data-char→`1` mutation shifts the bech32 separator so the parsed "HRP" is a long prefix of the secret.
- **What:** ms1 is SECRET-BEARING; a library-layer error that embeds the raw input means any caller that logs/prints the error (or formats it into a panic) leaks secret material. The toolkit already withholds this at ITS layer (v0.53.4 friendly-mapper, `[[project_toolkit_v0_53_6_schema_gate_secret_string]]` lineage) — but ms-codec-native callers have no such guard. Fix: bound/withhold the input-derived fields at the ms-codec boundary — drop or length-cap `InvalidChecksum.string` echoes (Display a structural summary, not the raw string), and cap `WrongHrp.got` to the HRP region only (it should never contain data-part symbols). Its own cycle (error-surface change + Display-contract review).
- **Why deferred:** found during a DIFFERENT cycle's R0 (fuzzing infra, test-only NO-BUMP); the fix is library behavior change deserving its own R0. The Cycle-C `ms1_no_secret_leak` fuzz target shipped WITH a documented variant-matched exclusion set (`Codex32(_) | WrongHrp{..}` skip the window-scan) that SHRINKS when this lands — i.e. the oracle becomes the regression gate the moment the echo is withheld.
- **Status:** **resolved** 2026-06-12 (ms-codec **0.4.4**, in-repo) — (1) the `Codex32(e)` Display/Debug arm is a manual variant match intercepting the 3 input-bearing codex32 variants (`InvalidChecksum.string`, `MismatchedHrp`, `MismatchedId`) BEFORE any `{:?}`, rendering them structurally only; the other 13 carry ≤1 echoed char. (2) `WrongHrp.got` is capped to the first 4 chars **at construction** (char-counted, multibyte-safe) at all 3 build sites — so ms-cli `details.got` + the toolkit friendly-mapper inherit the bound for free. (3) `#[derive(Debug)]` → hand-rolled `Debug` delegating to sanitized Display (the derive would dump the leaky fields). The `ms1_no_secret_leak` fuzz exclusion is DELETED — the oracle now scans Codex32(_) and WrongHrp{..} and is the permanent regression gate (90s bring-up clean). 5 red-first leak cells + revert-an-arm non-vacuity proof; R0 ×2 GREEN + impl-review GREEN. ms-cli `friendly_codex32` keeps HRP/ID by design (provenance-bounded). ms-cli pin →`=0.4.4`. **SHIPPED 2026-06-12:** ms-codec 0.4.4 PUBLISHED to crates.io (tag `ms-codec-v0.4.4`); toolkit pin-bumped 0.4.3→0.4.4 at **v0.54.4** (tagged) — the `mnemonic` friendly-mapper + any `{:?}` of `ToolkitError` now inherit the protection. Fully propagated; nothing pending.
- **Tier:** secret-hygiene.
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::ms-codec-error-display-echoes-input` (toolkit-side companion linking the v0.53.4 friendly-mapper withholding precedent).

### `decode-with-correction-panics-on-non-char-boundary-hrp-slice` — `decode_with_correction` aborts (panic) on non-UTF-8 / no-`1` input

- **Surfaced:** 2026-06-11, mnemonic-toolkit stress Cycle C **ms-phase fuzzing** (the `ms1_decode` fuzz target, first local run, found within seconds). Minimal reproducer: a single `0xaa` byte.
- **Where:** `crates/ms-codec/src/decode.rs:150-151` in `parse_ms1_symbols` (the WrongHrp-construction path), reached from the public `decode_with_correction` (decode.rs:221 → :225). At ms-codec 0.4.2.
- **What:** `parse_ms1_symbols` lowercases the input, and when it does not start with `ms1` it tries to report the observed HRP: `let hrp_end = lower.rfind('1').map(|i| i + 1).unwrap_or(lower.len()); let got = lower[..hrp_end.saturating_sub(1)].to_string();`. When the string has **no `'1'`**, `hrp_end = lower.len()`, so the slice is `lower[..len-1]`. If the byte at `len-1` is **inside a multi-byte UTF-8 char** (e.g. a U+FFFD `�` produced by `String::from_utf8_lossy` on stray bytes like `0xaa`/`0xff`), the slice falls on a non-char-boundary and **`str` indexing panics** → libFuzzer abort (exit 77). A single `0xaa` byte (→ `from_utf8_lossy` → `"�"`, 3 bytes, no `'1'`) panics: `"end byte index 2 is not a char boundary; it is inside '�' (bytes 0..3)"`.
- **Scope:** ONLY `decode_with_correction` panics. The non-correcting `decode("�")` returns a clean `Err(UnexpectedStringLength { got: 3, ... })` (its length gate runs first); `inspect("�")` returns a clean `Err(Codex32(InvalidLength(3)))`. So the bug is isolated to `parse_ms1_symbols`' HRP-report slice. Toolkit callers that route arbitrary/untrusted input through `decode_with_correction` (e.g. `ms repair` and the indel-repair oracle) inherit the abort.
- **Severity:** panic-not-corruption (no funds/wrong-card/secret-leak — it aborts before any payload is produced; it is a DoS/robustness bug, the never-panic charter class). Toolkit-side the friendly-mapper / process boundary may already trap or never feed non-UTF-8, but the library contract is "clean error on arbitrary input", which this violates.
- **Fix sketch (its own mini-R0, NOT done this cycle per the fuzz charter's no-src-change rule):** slice on a char boundary — e.g. compute the HRP region with `char_indices()` / `.get(..end)` and fall back to `""`/the whole string, or simply bound `got` to the chars up to (not including) the last `'1'` using a char-safe operation. Add a `decode_with_correction` characterization test pinning the clean-Err behavior on `"�"`, all-non-alphabet bytes, and an empty-after-lossy input.
- **Reproducer (for the fix cycle):** `String::from_utf8_lossy(&[0xaa])` → `decode_with_correction(&s)` panics; equivalently any byte sequence whose `from_utf8_lossy` form contains no `'1'` and ends inside a multi-byte char. The Cycle-C `ms1_decode` fuzz target re-finds it instantly, so it is the regression gate once fixed.
- **Status:** **resolved** 2026-06-12 (ms-codec **0.4.3**, in-repo) — `parse_ms1_symbols` now slices at `rfind('1')` (`'1'` is ASCII, always a char boundary; no Unicode char's UTF-8 bytes contain `0x31`, empirically verified) and uses the whole string as the observed HRP when there is no separator. WITH-`'1'` path byte-identical (leak-neutral; the `WrongHrp.got` echo bounding stays with `ms-codec-error-display-echoes-input`). 2 regression cells in `decode.rs` (red-first: panicked at decode.rs:151 pre-fix). Mini-R0 GREEN (`design/agent-reports/decode-char-boundary-fix-mini-r0-round1-review.md`; the adversarial sweep confirmed `parse_ms1_symbols` is the SOLE char-boundary panic site across all 4 public entries). `ms1_decode` fuzz target re-enabled in the `fuzz-smoke.yml` smoke matrix as the regression gate (3.9M execs clean post-fix). ms-cli exact pin → `=0.4.3` (pin-only, ms-cli version unchanged, per the 0.4.1/0.4.2 precedent). **SHIPPED 2026-06-12:** ms-codec 0.4.3 PUBLISHED to crates.io (tag `ms-codec-v0.4.3`); toolkit pin-bumped to 0.4.3 at **v0.54.3** (tagged) — `mnemonic` / `ms repair` now get the char-boundary fix. (0.4.3 is an ancestor of the same-day 0.4.4 publish; the toolkit is now on 0.4.4.) Fully propagated; nothing pending.
- **Tier:** robustness (never-panic).

### `reproducible-builds` — bit-for-bit reproducible musl release binaries (path-remap + hermetic container + committed vendor/)

- **Surfaced:** 2026-06-24, the constellation **`reproducible-builds-musl`** cycle (toolkit-led — `mnemonic-toolkit`), P3 recon (`mnemonic-toolkit/design/P3_RECON_codec_repos.md`). `ms` had no prior `reproducible-builds` slug; this is the entry of record for its leg.
- **Where:** `.github/workflows/man-release.yml` `musl-binaries` (the published x86_64 + aarch64 `ms` musl binaries) + the new `repro` caller job; the committed `vendor/` tree; `Cross.toml`; `docs/verify-reproducibility.md`.
- **What:** before this work, the `ms` musl release binaries were NOT bit-for-bit reproducible — a default release build bakes the absolute build path into `.rodata` (panic-`Location` / `file!()` literals; also a `$HOME` PRIVACY leak) and lets `cc` stamp `__DATE__`/`__TIME__` into the libsecp256k1 objects, so two builds from byte-identical source at different paths diverged. The published `SHA256SUMS` was therefore an integrity statement only, not a provenance statement.
- **Status:** ✓ **RESOLVED 2026-06-24 — the toolkit-led `reproducible-builds-musl` cycle, P3b (ms leg).** All inputs that made the build non-reproducible are now pinned, and the published `ms` musl binaries are bit-for-bit reproducible:
  - **The `--remap-path-prefix` remap is ADDED**, in the **re-homed** release build (`man-release.yml` `musl-binaries`), not in a committed `.cargo/config.toml` value (a committed config value passes to rustc verbatim with no `$PWD` expansion → no-op + false assurance). The x86_64 leg runs `cargo build … --remap-path-prefix=/build/src=/build` inside the hermetic container at the fixed `/build/src`; the aarch64 (`cross`) leg uses `--remap-path-prefix=/project=/build` for cross's fixed internal mount. CFLAGS `-ffile-prefix-map` + `SOURCE_DATE_EPOCH` close the secp256k1-sys `cc`-under-musl leaks.
  - **Hermetic build env** via the **digest-pinned container** (`rust:1.85.0@sha256:0ff31c…` + musl-tools, homed in the toolkit's `Dockerfile.repro`, consumed BY BUILT-DIGEST) for x86_64 and the **digest-pinned `cross` image** (`Cross.toml`, `ghcr.io/cross-rs/aarch64-unknown-linux-musl@sha256:702154f5…`) for aarch64.
  - **Committed `vendor/`** (the full crates.io dep graph, INERT — no committed `[source]` block) makes the build `--locked --offline`. `ms` is **fork-free** (no miniscript dep) → the **TWO-block** `--config` `[source]` activation (crates-io + vendored-sources; no git-fork stanza). Offline two-block resolution from committed `vendor/` empirically verified (EXIT 0; dropping `vendored-sources.directory` REDs EXIT 101 — the directory block is load-bearing). `cargo vendor` emitted only the two `[source]` blocks (no git source); Cargo.lock byte-unchanged.
  - **Deterministic packaging:** every `tar czf` replaced with `tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@$EPOCH … | gzip -n -9`; per-arch `SHA256SUMS.<arch>` + `PROVENANCE.<arch>.txt` (commit SHA + epoch + container/cross digest) uploaded `--clobber`.
  - **CI proves it** via the toolkit's reusable `reproducible-musl-build.yml` (the `repro` caller job; two-distinct-path double-build + cc-validate + gzip-residue), runnable WITHOUT a release tag via `man-release.yml`'s `workflow_dispatch` (the man-build + release-upload steps and the whole `musl-binaries` job are `if:`-guarded off for a manual dispatch). Per-binary verify recipe authored at `docs/verify-reproducibility.md`. All NO-BUMP (CI-infra + docs).
- **Tier:** ✓ RESOLVED — path-remap + hermetic env + committed vendor/ all delivered by the toolkit-led `reproducible-builds-musl` cycle, P3b.
- **Companion:** the toolkit `reproducible-builds-musl` cycle (`mnemonic-toolkit` — `cycle-prep-recon-reproducible-builds-musl.md` + the P3 recon `design/P3_RECON_codec_repos.md`; the centralized recipe `reproducible-musl-build.yml` + `Dockerfile.repro` + `ci/repro/*.sh` + `Cross.toml`, pinned at toolkit `6e37b18e`). `md` (`descriptor-mnemonic`) was the FIRST codec re-home (proved the cross-repo pattern at `e8474f48`); `ms` follows it, `mk` follows.

### `vendor-freshness-pr-gate` — no PR-time guard that `vendor/` satisfies `Cargo.lock` (companion to mnemonic-toolkit)

This repo commits a `vendor/` tree consumed by the `--offline --locked` reproducible build, but has NO leading PR-time check that it stays in sync with `Cargo.lock` — the same latent bug that broke `mnemonic-toolkit` **v0.74.0**'s reproducible release (a codec dep bump without `cargo vendor` → the tag-triggered repro build could not resolve, caught only at the release tag).

- **Status:** ✓ **RESOLVED (2026-06-28)** — ported `ci/repro/vendor-freshness.sh` + `.github/workflows/vendor-freshness.yml` (TWO-block fork-free form; defensive git-source tripwire added so a future git dep fails closed rather than silently mis-resolving). Empirically verified FRESH→exit 0, STALE→exit 1 (vendor restored byte-clean); workflow runs on PR + push to the default branch, path-filtered. **Tier:** `ci`. **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::vendor-freshness-pr-gate` (RESOLVED there 2026-06-26) + `docs/verify-reproducibility.md`.

### `ms-derive-taproot-justifications-stale` — the two stated reasons for `bg002h-tr` (and against a `bip48-p2tr` template) in `derive.rs` are measurably false today (repo: **mnemonic-secret**; owning phase: **docs fix now; template decision follows the composer's origin ruling**)

Filed 2026-09-01 from the mnemonic-engrave wallet-policy composer recon
`design/agent-reports/composer-recon-taproot-multisig-origin-convention.md`
(persisted there), re-checked by the controller against source.

**Claim 1 — `crates/ms-cli/src/cmd/derive.rs:102-105`:** "There is no
`bip48-p2tr`: BIP-48 registers no Taproot script type, and inventing one would
derive to a path no other wallet looks at." **False:** Coldcard Edge firmware
exports `bip48_3` = `m/48h/{coin}h/{acct}h/3h` marked multisig, and Liana's test
corpus consumes a Coldcard export carrying `"p2tr_deriv": "m/48h/1h/0h/3h"`
(recon findings table, SOURCED). `mnemonic-toolkit` itself sweeps that path as
`bip48-tr-multi-a` (`crates/mnemonic-toolkit/src/cmd/xpub_search/candidate_paths.rs:85`).
The first half stays true: BIP-48 registers only `1'` and `2'`, and bips PR #1473
proposing `3'` was closed unmerged 2024-05-14.

**Claim 2 — `derive.rs:126-133`:** "md requires depth 4 for any multisig script
context." **Stale:** `md encode --key` admits account xpubs at depth 3 OR 4
(`descriptor-mnemonic/crates/md-cli/src/parse/keys.rs:130`, `matches!(depth, 3 | 4)`);
a depth-3 `m/87'/0'/0'` taproot policy encodes and round-trips on md 0.14.0
(measured 2026-09-01).

**What to do.** (1) Fix both doc comments now (docs-only). (2) The TEMPLATE
decision — add `bip48-p2tr` (`…/3'`) and/or `bip87` to `ms derive --template`,
and whether `bg002h-tr` keeps its `270028'/…/0'` purpose — follows the composer
spec's origin ruling (mnemonic-engrave `SPEC_wallet_policy_composer.md` §13 item
1) so that `ms derive` can emit whatever origin the device declares for
seed-derived taproot slots. The constellation is currently inconsistent three
ways: toolkit defaults to BIP-87, `ms` rules `270028'`, the fork ships `48'/…/2'`.

`bg002h-tr` KEEPS its `270028'/…/0'` purpose: the composer spec §4f rules
`48'/…/3'` for seed-derived slots, and nothing in composer Stage 1 removes
`bg002h-tr` — it stays the constellation's own alternative for a layout that
can never be mistaken for BIP-48.

- **Status:** CLOSED 2026-09-02 by composer Stage 1 (bip48-p2tr added; both comments rewritten). **Tier:** was docs + feature.

### `toolkit-manual-ms-hashlock-chapter` — the `ms hashlock` section of the toolkit manual is not written (repo: **mnemonic-toolkit**; owning phase: **H1 Task 10 / the 0.18.0 release, Task 11**)

- **Surfaced:** 2026-09-04, H1 Task 10 Step 3. The H1 implementer's brief scoped
  it to this repo and this worktree only, so no cross-repo edit was made.
- **Where:** `mnemonic-toolkit/docs/manual/src/40-cli-reference/43-ms.md`.
- **What:** add the `ms hashlock` section with every flag of `HashlockArgs`
  (measured from the binary: `--hashlock-phrase`, `--hashlock-phrase-stdin`,
  `--hex`, `--in`, `--random`, `--method`, `--out`, `--json`,
  `--no-engraving-card`, `--group-size`, `--separator`,
  `--allow-argv-secret`, plus the `<MS1>` positional), and MIGRATION §9 item 4's
  note that the by-hand recipe "hash the passphrase to 32 bytes, then hash
  again" is `--method sha256`, NOT the default. Then run the toolkit's manual
  lint, which carries the flag-coverage gate:
  `make -C mnemonic-toolkit/docs/manual lint`.
- **Why it matters here:** SPEC_ms_hashlock §10 puts the manual chapter in
  LOCKSTEP with the release, so this gates ms-cli 0.18.0 (plan Task 11), not
  H1's merge. The man page needs nothing: `cmd/gen_man.rs` walks
  `clap::CommandFactory`, and `ms gen-man` already emits `ms-hashlock.1`
  (verified; `tests/gen_man.rs` 5 passed).
- **Status:** `resolved` (verified shipped 2026-11-28 incomplete-CLI survey: the `ms hashlock` section is toolkit `docs/manual/src/40-cli-reference/43-ms.md:379`). **Tier:** `cross-repo` (RELEASE_PROCESS item 6).

### `ms-inspect-prints-a-preimage-with-no-output-class-advisory` — `ms inspect` puts the preimage on stdout and says nothing, while `ms decode` on the same string fires the advisory (repo: **mnemonic-secret**; owning phase: **0.18.0 release**)

- **Surfaced:** 2026-09-04, H1 post-implementation review M-1
  (`design/agent-reports/ms-hashlock-H1-post-impl-review.md`). Logged, not
  fixed, per the operator's 2026-08-27 ruling: a secret-handling defect is
  never Critical and never Important and may not hold a gate.
- **Where:** `crates/ms-cli/src/cmd/inspect.rs` (no
  `advisory::emit_output_class_advisory` call anywhere in it) against
  `crates/ms-cli/src/cmd/decode.rs::emit_preimage`, which does call it.
- **Reproduction** (re-run at branch `hashlock-h1`, this cycle's tip):

  ```
  $ ms hashlock --hashlock-phrase-stdin --out X.txt --no-engraving-card < phrase.txt
  $ ms inspect --in X.txt
  OK: would decode v0.8
  ...
  payload_bytes: c3e97525442520da4cffd5f57aae3f6273990017f2e0fa30c056e32172e22016
  kind: preimage
                                    <- stderr: 0 bytes
  $ ms decode --in X.txt
  ...
  warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
  ```

- **Scope, measured:** PRE-EXISTING and wider than the new kind — `ms inspect`
  on an entr single prints its entropy the same way and is equally silent
  (checked as a control). So this is not an H1 regression; H1 extended an
  existing shape to a third kind. Fixing it means deciding whether `inspect`
  should emit the advisory for every secret-bearing kind, which is an
  `inspect`-wide change, not a hashlock one.
- **Status:** open. **Tier:** `secret-handling` (non-gating by the 2026-08-27
  ruling).

### `hashlock-phrase-stdin-echoes-the-phrase-at-a-terminal` — the phrase is echoed by the terminal while it is typed (repo: **mnemonic-secret**; owning phase: **0.18.0 release**)

- **Surfaced:** 2026-09-04, H1 post-implementation review M-2. Logged, not
  fixed, per the operator's 2026-08-27 ruling.
- **Where:** `crates/ms-cli/src/hashlock_phrase.rs::read_phrase_stdin` — it
  prints the prompt and reads, and never disables terminal ECHO.
- **Reproduction** (real pty, re-run at this cycle's tip, after the I-1 fix):

  ```
  AFTER-SPAWN(1s): b'Type the hashlock phrase, then Enter.\r\n'
  AFTER-ENTER(2s): b'correct horse battery staple\r\nhash:3cf5d421...\r\n'
                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the phrase, echoed
  ```

- **Notes for whoever takes it:** the phrase is the input to the preimage, so a
  shoulder-surfer or a scrollback buffer gets the material a spend would
  otherwise have to publish. The remedy is the usual `termios` ECHO dance
  around the read (and it must be restored on every exit path, including a
  refusal and a panic). It applies only to the TERMINAL branch;
  `--hashlock-phrase-stdin` from a pipe or a redirected file echoes nothing.
  The sibling channels (`ms derive --passphrase-stdin`) have the same shape, so
  a fix should be considered CLI-wide rather than verb-local.
- **Status:** RESOLVED 2026-11-19 (commit 050384c, branch fix/hashlock-echo). `read_phrase_stdin` and `parse::read_stdin` (ms1/hex/phrase `-` reads, `combine -`) now turn echo off while reading at a terminal, via the passphrase prompt's `EchoOff` guard; pty tests in `tests/echo_off_at_terminal.rs`. **Tier:** `secret-handling`.

### `release-process-real-publish-step` — RELEASE_PROCESS.md stops at the publish DRY RUN; the real `cargo publish -p ms-codec` is undocumented (tier: process; owning phase: the next ms-codec release)

- **Surfaced:** 2026-09-05, at the ms-codec 0.8.0 release. `design/RELEASE_PROCESS.md`
  step 7 requires `cargo publish --dry-run` before the tag and step 8 tags and
  pushes; nothing says when or how the crate actually reaches crates.io, yet
  0.7.0 and now 0.8.0 are there. The controller published 0.8.0 on the fable
  architect's decision (`design/agent-reports/decision-crates-io-publish-ms-codec-0.8.0.md`):
  from a detached worktree at the tag `ms-codec-v0.8.0` (so `.cargo_vcs_info.json`
  carries the tag's commit), `cargo publish -p ms-codec --locked`, no
  `--allow-dirty`, ms-codec only (ms-cli carries a git-rev dependency and is
  not publishable as-is); verified `max_version 0.8.0` on the crates.io API
  (2026-09-05T03:28:43Z).
- **Do:** add step 9 to RELEASE_PROCESS.md — publish from the tag's tree with
  exactly that command, then verify with `curl https://crates.io/api/v1/crates/ms-codec`
  and record the timestamp in the release commit or its follow-up record; state
  that ms-cli is not published (releases ship as GitHub assets).
- **Severity:** Minor (records). The publish itself is irreversible; the step
  belongs in the checklist so it is never again a decision taken at the end.
- **Status:** RESOLVED 2026-12-29. `design/RELEASE_PROCESS.md` has the publish steps, the signature check after a tag, and the rule for old versions on crates.io.

### `ms-has-no-windows-binary-because-mlock-is-posix-only`

- **Surfaced:** 2026-09-17, adding a cross-platform release workflow so every
  constellation CLI ships binaries for the platforms `mnemonic-engrave` supports.
  macOS x86_64 and aarch64 build and pass; **Windows MSVC does not compile**:

  ```
  error[E0425]: cannot find function `sysconf` in crate `libc`
  error[E0425]: cannot find value `_SC_PAGESIZE` in crate `libc`
  error[E0425]: cannot find function `mlock` in crate `libc`
  error[E0425]: cannot find function `munlock` in crate `libc`
  ```

- **Cause, and it is a FEATURE not an accident:** `crates/ms-cli/src/mlock.rs`
  pins secret-bearing heap pages with POSIX `mlock(2)` so they cannot be swapped
  to disk (`SPEC_secret_memory_hygiene_v0_9_B.md` §4 P2). The module carries no
  `cfg(unix)` gating at all — measured, `grep -c 'cfg(unix)' == 0`.
- **The tempting fix is the wrong one.** `cfg`-ing the module out for Windows
  would produce a binary whose seed material is swappable while every other
  platform pins it — a silent downgrade in the one place it matters most, shipped
  to exactly the people who care. If Windows is ever supported, it must be a real
  port, not an absence.
- **What a real fix costs.** Windows has `VirtualLock`/`VirtualUnlock` and
  `GetSystemInfo` for the page size, so the capability exists. But `mlock.rs` is
  an **INLINE COPY** of `mnemonic-toolkit/crates/mnemonic-toolkit/src/mlock.rs`,
  and `tests/mlock_g6_invariant.rs` asserts the two are byte-equal after comment
  normalisation (Cycle B SPEC §6 G6). So the change lands in BOTH repos in one
  session or CI goes red — and it is secret-memory-hygiene code, which is
  risk-set work needing the full gate. A spec cycle, not a build flag.
- **RESOLVED FOR SHIPPING, 2026-09-17, operator decision: Windows ships, and it
  says what it is not doing.** The non-POSIX `sys_mlock_attempt` returns a
  distinct `ERRNO_UNSUPPORTED` rather than a fake `Ok(())`. That routes the gap
  through the SAME attempt/failure counting and the SAME `report_at_exit` a real
  `EPERM` goes through, so the warning is emitted by machinery that is already
  tested instead of a second path bolted alongside it. Every run on a non-POSIX
  build prints:

  ```
  warning: secret memory is NOT locked on this platform.
           N of M secret regions (B bytes) were left unpinned: this build has
           no page-locking implementation, so secret data remains in the heap
           and the OS may write it to the page file. On Linux and macOS these
           regions are pinned with mlock(2) and cannot be swapped.
  hint:    nothing you can configure changes this. Prefer a Linux or macOS
           build when handling real seed material.
  ```

  The POSIX `RLIMIT_MEMLOCK` hint is deliberately NOT printed there — it would
  send someone chasing a limit that does not exist on that platform.

  Mirrored into `mnemonic-toolkit` in the same session; the G6 byte-equality and
  name-manifest gates both pass, and the manifest gained `ERRNO_UNSUPPORTED` in
  both repos (the gate caught the omission, exactly as designed).

- **THE WARNING IS OBSERVED ON A REAL WINDOWS RUN**, not merely compiled. The
  release job runs the binary it just built, and its log carries the message on
  BOTH invocations of the round trip:

  ```text
  ms 0.19.0
  warning: stdout carries private key material (can spend) - redirect or encrypt
  warning: secret memory is NOT locked on this platform.
           unpinned: this build has no page-locking implementation, so
           the page file. On Linux and macOS these regions are pinned
  round trip ok: ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f
  ```

  (`mnemonic-secret` release run 35172007158, `build ms (windows-x86_64)`.) So
  "it warns every run" is measured on the platform in question rather than
  asserted from a POSIX host. Worth keeping: the smoke step exists to prove the
  cross-built artifact EXECUTES, and it turned out to be the only thing that
  exercises this message at all.
- **Still untested:** the failure count and byte totals inside that message, and
  every errno path other than the sentinel.
- **Still the real fix:** a `VirtualLock`/`VirtualUnlock` port, so the regions
  are actually pinned rather than accurately described as unpinned.
- **Status:** open (the port); the shipping decision is settled.
- **Tier:** release-engineering / platform-support. Not a defect: the absence of
  a Windows binary is the correct outcome of a security property.

### `bughunt-ms-fix` — ms bug-hunt Importants: `encode_shares` ZERO tag checks (#1), `combine --to` on preimage shares (#4), `inspect` of the secret share (#5), the non-alphabet refusal during correction (#7, closes #3), `inspect` of an unknown mnem language (T2), the BCH primer's erasure overclaim: build obligations (repo: **mnemonic-secret** + manual companion in **mnemonic-toolkit**; owning phase: **the build of branch `bughunt/triage`**)

- **Surfaced:** 2026-10-31 Claude API bug hunt (`design/agent-reports/bughunt-2026-10-31-ms.md`), triage `bughunt-triage-ms.md`, grades `bughunt-grade-ms.md` (`4755eb9`); round 2: triage `bughunt-triage2-ms.md` (`5399625`), grades `bughunt-grade2-ms.md`. FIX: `design/FIX_bughunt_ms.md` (small-fix track).
- **Grade:** Important ×6 (#1 an unreadable backup from a public API; #4 a silently ignored flag; #5 and T2 a wrong OK verdict; #7 a refusal that names the wrong problem on `ms repair`; the toolkit manual's BCH primer promising erasure correction no tool has), plus #3 (Minor) closed by #7's fix.
- **Companion:** `mnemonic-toolkit` branch `docs/bughunt-ms-manual` (manual 43-ms.md and 65-bch-codex-primer.md, and `design/FOLLOWUPS.md::toolkit-ms-codec-bump-bughunt-ms-fixes`).
- **Build impact (1):** `shares.rs` ZERO path returns `encode()`'s result: `closed@7c1b499`.
- **Build impact (2):** `decode.rs` `parse_ms1_symbols` refuses a non-alphabet character as `InvalidChar` (as typed; non-ASCII never a member): `closed@f92706d`.
- **Build impact (3):** `combine.rs` honours `--to entropy` / `--to ms1` for a preimage, with the text-mode preimage warning on `--to entropy`: `closed@80a016a`.
- **Build impact (4):** `inspect.rs` FAIL verdicts: reason `share-index-secret` for index `s` (#5) and `mnem-unknown-language` for an unknown mnem language code (T2): `closed@d97f575`.
- **Build impact (5):** the four spec replacements (SPEC_ms_v0_2_kofn.md lines 51 and 86, SPEC_ms_hashlock.md line 502, SPEC_ms_mnem_wordlist_language.md line 49): `closed@4c058ae`.
- **Build impact (6):** the RED rows of FIX §6 (tightened, new, ignored), in `bughunt.rs` and `bughunt_t.rs`: `closed@700ce9b`.
- **Build impact (7):** the deferred-minor, needs-triage and planned-feature entries of FIX §9.2, §9.3 and §9.5: `closed@7b6169b`.
- **Build impact (8):** toolkit manual companion PR (FIX §5: 43-ms.md and the BCH primer) and its FOLLOWUPS entry: `closed` (toolkit `451ca5f8`; on toolkit master: `toolkit-ms-codec-bump-bughunt-ms-fixes` in its FOLLOWUPS, and 65-bch-codex-primer.md says no repair tool decodes erasures).
- **Build impact (9):** toolkit consumption recorded, no toolkit code change (FIX §8 item 9): `closed` (toolkit `451ca5f8`, the same FOLLOWUPS entry).
- **Status:** `resolved c166e97` (PR 15; released as ms-codec 0.10.1 + ms-cli 0.20.2, `62b4d9d`) (verified shipped 2026-11-28 incomplete-CLI survey: `inspect.rs:108,262` `share-index-secret` / `mnem-unknown-language`; `combine.rs:169-217` preimage `--to` and its warning; per-item commits as `design/agent-reports/build-bughunt-ms.md` lists them).
- **Tier:** `cross-repo`

### `ms-mlock-unpin-not-refcounted` — dropping one mlock pin unlocks a page another live pin still covers (repo: **mnemonic-secret**, mirrored in **mnemonic-toolkit**; owning phase: **none — ownerless residue; latent until two pins share a page**)

- **Surfaced:** 2026-10-31 bug hunt #2; triage CONFIRMED; graded Minor (`design/agent-reports/bughunt-grade-ms.md`): secret-handling class (operator ruling 2026-08-27), latent.
- **Where:** `crates/ms-cli/src/mlock.rs` `PinnedPageRange::drop` (munlock is unconditional).
- **What:** mlock is not reference-counted, so dropping pin A munlocks a page that live pin B still covers (`Locked:` 4 kB → 0 kB, measured). No caller holds two live pins on one page today.
- **Fix (for later):** a per-page pin count (the triage's `fix-02.patch` shape: count on pin, munlock a page only when its count reaches 0), mirrored byte-for-byte in the toolkit's `mlock.rs` (G6 invariant, `tests/mlock_g6_invariant.rs`).
- **RED row:** `crates/ms-cli/tests/bughunt.rs::bughunt_ms_02_mlock_unpin_not_refcounted`, `#[ignore = "deferred-minor: ms-mlock-unpin-not-refcounted"]`.
- **Why deferred:** Minor; the FIX PR carries only C and I (`design/FIX_bughunt_ms.md`).
- **Status:** `deferred-minor`
- **Tier:** `secret-handling` (non-gating), `cross-repo`

### `ms-codex32-parts-short-data-panic` — `Codex32String::from_string` / `inspect` panic on a checksum-valid string with a 29+ character HRP and a data part of 18 or fewer characters (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-10-31 bug hunt #6; triage CONFIRMED (`ms inspect` exits 101: `byte range starts at 6 but ends at 0`); graded Minor (abort, nothing printed; needs a crafted string).
- **Where:** `crates/ms-codec/src/codex32/mod.rs` `parts_inner` (slices `s[6..s.len() - checksum_len]`).
- **Fix (for later):** guard `parts_inner`, but not with `fix-06.patch`'s `InvalidLength(54)`: the CLI renders that as "string length 54 not a valid codex32 length (need 48-93 short or 125-127 long)", which contradicts itself. Pick an error whose text names the short data part.
- **RED row:** `crates/ms-codec/tests/bughunt.rs::bughunt_ms_06_long_hrp_short_data_panics`, `#[ignore = "deferred-minor: ms-codex32-parts-short-data-panic"]`.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** robustness (non-gating)

### `ms-too-many-errors-says-more-than-8` — `ms repair` says "more than 8 errors; uncorrectable" for 5 errors; the decoder corrects at most 4 (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-10-31 bug hunt #8; triage CONFIRMED; graded Minor (a wrong count inside a correct refusal; exit 2).
- **Where:** `crates/ms-codec/src/error.rs` `Display` for `TooManyErrors` and `crates/ms-cli/src/error.rs` `From<ms_codec::Error>` (`format!("more than {} errors; uncorrectable", bound)`).
- **Fix (for later):** the codec `Display` and the CLI `FormatViolation` message both become exactly `more than 4 errors (or a missing or extra character); uncorrectable`. The `bound: 8` field and JSON `details: {"bound": 8}` stay (pinned by `bch_decode::five_error_too_many`, SPEC_ms_codec_test_hardening T3-ms-2, `error.rs` `too_many_errors_maps_to_format_violation_exit_2`, and the toolkit's "exceeds singleton bound = 8"). Exit 2 unchanged; the manual's repair exit table already says "> 4 substitution errors".
- **RED rows:** `crates/ms-codec/tests/bughunt.rs::bughunt_ms_08_too_many_errors_bound_is_8` and `crates/ms-cli/tests/bughunt.rs::bughunt_ms_08_cli_repair_message_claims_more_than_8`, both `#[ignore = "deferred-minor: ms-too-many-errors-says-more-than-8"]`.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** text (non-gating)

### `ms-cli-mnem-unknown-language-catch-all` — a mnem string with language code 10 or more falls through to "unhandled ms_codec::Error variant", exit 1 (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-10-31 bug hunt #9; triage CONFIRMED (`ms decode` → `error: unhandled ms_codec::Error variant: Error("unknown mnem wordlist-language code: 10")`, exit 1); graded Minor (fails closed; needs a foreign or newer encoder).
- **Where:** `crates/ms-cli/src/error.rs` `From<ms_codec::Error>` (no `MnemUnknownLanguage` arm).
- **Fix (for later):** add the arm `FormatViolation`, exit 2, JSON kind `"MnemUnknownLanguage"`, `details: {"got": <code>}`, message exactly `unknown mnem wordlist-language code <code> (known codes are 0-9)`. Not `fix-09.patch`'s text (Rust range syntax `(0..=9)`); not `FutureFormat`/exit 3.
- **RED row:** `crates/ms-cli/tests/bughunt.rs::bughunt_ms_09_mnem_unknown_language_unhandled` (un-ignored by the fix).
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Update 2026-11-26:** the constellation exit codes moved the catch-all to 101 (INTERNAL), so this became an Important (exit-codes impl review I1). The arm landed as prescribed, and `error.rs` `from_ms_codec_every_variant_has_its_class` now reads ms-codec's `pub enum Error` and fails on any variant without a row.
- **Status:** `resolved ce20d5a`
- **Tier:** text / exit code (non-gating)

### `ms-exit-codes-manual-lockstep` — the toolkit manuals still state ms's old exit codes (repo: **mnemonic-toolkit** `docs/manual` and `docs/manual-gui`; owning phase: the toolkit PR that pins the first ms-cli release with the constellation codes)

- **Surfaced:** 2026-11-26, final exit-code review M-6 (the line list lived only in the implementer's report, outside any repo).
- **What:** ms-cli exits with the constellation codes (CHANGELOG ms-cli Unreleased "Changed (breaking: exit codes)"). The manual chapters must move in lockstep:
  - `docs/manual/src/40-cli-reference/43-ms.md`:
    - `:47` and `:249`: existing `--out` "exit 64" → 8.
    - `:342` `kind: share`: a share that would not combine (index `s`, bad length) exits 2; a combinable share 0.
    - `:368` verify `--phrase` mismatch 4 → 1.
    - `:411` digest-shaped phrase 1 → 8.
    - `:784-791` repair table: 0 clean (a clean share is echoed at 0 too); 20 corrected, card or share (was 4); 22 corrected but neither card nor share (printed, `--out` not written); 2 uncorrectable, or a clean string that is neither (also empty input); 8 an argv secret or `--out` is stdout; 32 I/O (was 1); 64.
    - `:793-815` and `:837`: exit-4/5 prose → 20 (16 + 4).
    - Repair JSON: at 22 `not_a_card: {kind, message}` follows `verdict`. For a share, `share: {threshold, index}` follows. Both fields are absent otherwise.
    - `:889-894` gen-man I/O 1 → 32.
    - `:900` stdout failure: adds 32 to the verb's code (0→32, 20→52, 2→34); 64 is kept. Not detected on Windows (see `ms-closed-stdout-windows-gap`).
    - derive flag table: `--account` is 0 to 2147483647; a larger value is 64, with nothing read.
    - `@env:` with a bad name is 64 before anything is read; unset is 32; a non-UTF-8 value is 2.
    - Each verb's `-h`/`--help` now ends with an `Exit status:` line; mirror it if the chapter quotes the help.
    - Empty input names itself: `the input is empty (stdin)`, exit 2.
  - `docs/manual-gui/src/60-ms/`:
    - `62-inspect.md:84`: 1 → 2; a would-not-decode report exits 2.
    - `63-encode.md:272-276`: 1 → 2.
    - `64-decode.md:158`: 1 → 2. `:160` reserved tag: was "exit 3, silent"; now 2 with the stderr error line.
    - `65-verify.md:5-7,15,27,34,49,179,186-191`: 3 → 2 (no OK line), 4 → 1, contention 1 → 64, parse errors 1 → 2.
    - `66-vectors.md:37`: 1 → 101.
    - `67-split.md:231-232`: K/N 1 → 64; existing `--out` 64 → 8.
    - `68-combine.md`, `6a-repair.md`, `6c-hashlock.md`: the same moves. For repair this includes 20/22, the share rule and the two JSON fields.
  - New JSON `kind`s `Refused`, `Io`, `Internal`, `MnemUnknownLanguage`; an existing `--out` moved from `Usage` to `Refused` (GUI manual and mnemonic-gui).
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md` (to be mirrored by the toolkit agent with these lines).
- **Status:** `open`
- **Tier:** `cross-repo`

### `ms-closed-stdout-windows-gap` — a closed stdout still exits 0 with the output lost on Windows and on Unix targets without the probe (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-26, exit-code impl review M4 and final review M-8.
- **Where:** `crates/ms-cli/src/sink.rs`: the `closed_fds` constructor probe is cfg'd to linux, android, freebsd, netbsd, openbsd, dragonfly and macos, and `read_only` is `false` off unix.
- **What:** std reopens a closed standard handle as a success on Windows. On illumos, Solaris, AIX and Haiku the probe is not built. On these platforms `ms vectors >&-` exits 0 with the output lost, against R8. Documented in the CHANGELOG and `SPEC_ms_cli_v0_1.md` §6.
- **Fix (for later):** on Windows, check `GetStdHandle(STD_OUTPUT_HANDLE)` for null or `INVALID_HANDLE_VALUE` at the first stdout write and record an EBADF equivalent. Extend the unix cfg list once each target's constructor section is confirmed. The macOS and BSD probes were not run either; they are built only.
- **Status:** `open`
- **Tier:** exit code (non-gating)

### `ms-out-same-file-as-input` — `ms encode --in F --out F` overwrites F, exit 0 (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-26, final exit-code review (cross-CLI table, "`--out` is an input"). The behaviour is older than the exit-code change.
- **What:** md and mk refuse an `--out` that is the same file as an input (8, REFUSED). ms refuses only an `--out` that is stdout. `ms encode --in F --out F` replaces the phrase file with the card, exit 0, and `ms repair --in F --out F` exits 20. Losing the phrase file to its own card is recoverable only from the card.
- **Fix (for later):** in `out.rs`, refuse an `--out` whose device and inode, or whose canonical path, equals `--in`'s before anything is read (8, `Refused`). Cover `encode`, `repair`, `split`, `hashlock` and `combine`, with a row per verb.
- **Status:** `open`
- **Tier:** exit code / data safety (non-gating)

### `ms-repair-accepts-mixed-case-with-typo` — `decode_with_correction` repairs a mixed-case string that also has an error, though the same string without the error is refused (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-10-31 bug hunt (unrated item X1); triage CONFIRMED as behaviour; graded Nit (the output is the right codeword, exit 4 UNVERIFIED; BIP-93 line 159 permits treating wrong-case characters as erasures; the defect is inconsistency with `decode`/`combine`, U4).
- **Where:** `crates/ms-codec/src/decode.rs` `parse_ms1_symbols` (case-folds every character).
- **Fix (for later):** `decode_with_correction` refuses a mixed-case string with the same `Codex32(InvalidCase(..))` that `decode` returns for it, naming the same character (`ms decode` names `S` for `ms10entrSqz4…` and `s` for `MS10ENTRsQZ4…`); message `mixed case at character '<c>' (codex32 strings must be all-lower or all-upper)`, exit 2 (was 1 before the 2026-11-26 constellation exit codes). Not `fix-x1.patch` verbatim (it names the first uppercase character).
- **RED row:** `crates/ms-codec/tests/bughunt.rs::bughunt_ms_x1_mixed_case_correction`, `#[ignore = "deferred-minor: ms-repair-accepts-mixed-case-with-typo"]`.
- **Why deferred:** Nit; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** consistency (non-gating)

### `ms-length-error-lists-entr-set-only` — `decode`'s length error lists only the entr lengths, so a 52-character string from a 51-character mnem card is told the valid set is [50, 56, 62, 69, 75] (repo: **mnemonic-secret**, text mirrored in **mnemonic-toolkit** `friendly.rs:119`; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, the triage's #7 open question; graded Minor in `bughunt-grade-ms.md` (fails closed and names the problem; needs a non-English mnem card plus a dropped or added character). Untested: a RED row is owed.
- **Where:** `crates/ms-codec/src/decode.rs` `decode` pre-dispatch gate (`allowed: VALID_STR_LENGTHS`); `crates/ms-cli/src/error.rs` `CliError::UnexpectedStringLength` (hard-coded `[50, 56, 62, 69, 75]` in `message()` and `details()`).
- **Fix (for later):** the codec pre-dispatch gate reports the union `[50, 51, 56, 58, 62, 64, 69, 70, 75, 77]`; the CLI carries `allowed` through (the hunt report's #7 mapping fix) and prints `string length <got> not in the valid set [50, 51, 56, 58, 62, 64, 69, 70, 75, 77]`, JSON `details.allowed` the same list. Exit 1 unchanged.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** text (non-gating)

### `ms-combine-accepts-non-ms-hrp` — `ms combine` recovers a share set whose HRP is not `ms`, while `decode` refuses such a single with `WrongHrp` (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, bug-hunt triage round 2, T3 (`design/agent-reports/bughunt-triage2-ms.md`), CONFIRMED; graded Minor (`bughunt-grade2-ms.md`): the output is exactly the secret the strings encode, and no ms, toolkit or BIP-93 artifact carries a non-`ms` HRP (BIP-93 line 70); a typo in a real share's HRP breaks its checksum, and a mixed `ms`/`xx` set is refused.
- **Where:** `crates/ms-codec/src/shares.rs` `combine_shares` (no HRP check; `envelope::discriminate` has one for singles).
- **Fix (for later):** `combine_shares` refuses a set whose canonical HRP is not `ms` with `Error::WrongHrp { got }` (the first 4 characters, as `discriminate` reports), so `ms combine` prints `error: wrong HRP: got "xx", expected "ms"`, exit 2, as `ms decode` does for a single (the triage's `fix-t3.patch` shape). In the same change `ms inspect` reports such a share as `FAIL: would NOT combine` with the existing reason `wrong-hrp` (`HRP is not "ms"`), `would_decode` and `would_combine` false, exit 0 (as the #5 ruling).
- **RED row:** `crates/ms-cli/tests/bughunt_t.rs::bughunt_ms_t3_combine_accepts_non_ms_hrp`, `#[ignore = "deferred-minor: ms-combine-accepts-non-ms-hrp"]`.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** consistency (non-gating)

### `ms-encode-shares-zero-validate-order` — FIX 2.1's "returns `encode(tag, secret)` unchanged, error included" is false when the payload is also invalid: `encode_shares` runs `secret.validate()?` before the ZERO branch (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-1 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** `design/FIX_bughunt_ms.md` 2.1 Behaviour and the 2.1 spec "New" text; `crates/ms-codec/src/shares.rs` `encode_shares` (runs `secret.validate()?` before the ZERO branch); `encode` checks the tag first.
- **What:** measured with a scratch test on the patched tree: `seed` + `Entr(15 B)`: `encode` gives `ReservedTagNotEmittedInV01`, `encode_shares(ZERO)` gives `PayloadLengthMismatch`; `hash` + `Entr(15 B)`: `TagKindMismatch` vs `PayloadLengthMismatch`; `seed` + `Mnem{10}`: `ReservedTag…` vs `MnemUnknownLanguage(10)`. Both sides refuse, so nothing is minted. The risk: a builder honouring the behaviour text could move `validate()` and diverge from section 3 item 1. Conditions: a library-only ZERO caller (none exists), a bad tag AND an invalid payload.
- **Fix (for later):** 2.1 Behaviour, after "error included", add ", for any `secret` that passes `Payload::validate()`; `encode_shares` keeps running `secret.validate()?` first, so an invalid payload is refused with its own error whatever the tag". In the 2.1 spec New text, after "`TagKindMismatch` for a tag that names another kind", add "; a payload that fails `validate()` is refused with that error first, as before".
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** text (non-gating)

### `toolkit-primer-length-damage-bullet-contradicts-indel` — the BCH primer's "Correction of length-changing damage is not supported" (lines 177-181, and "only physical inspection can recover" at 186) contradicts the new "Unreadable characters" subsection (repo: **mnemonic-toolkit** manual, companion PR; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-2 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** `docs/manual/src/60-appendices/65-bch-codex-primer.md` lines 177-181 and 186 at toolkit `c2b09861`, untouched by the FIX; 5.6.6 tells the holder to create a deletion and let `mnemonic repair --max-indel` find it.
- **Fix (for later):** replace the lines 177-181 bullet with:

  ```text
  - **The decoder does not correct length-changing damage.** It
    reports "string length out of range" or "checksum invalid"
    without identifying the missing or extra character's position.
    The polynomial syndrome encodes substitution-error positions, not
    insertion / deletion positions. `mnemonic repair --max-indel N`
    searches for up to 4 missing or extra characters instead; see
    *Unreadable characters: what to type* below.
  ```

- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `toolkit-primer-long-code-erasures-15` — 5.6.4 keeps "same as regular code: 4 / 8 / 13" for the long code; BIP-93 says the long checksum corrects up to 15 consecutive erasures (repo: **mnemonic-toolkit** manual, companion PR; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-3 (`design/agent-reports/bughunt-fix-review-r1-ms.md`); BIP-93 `bip-0093.upstream.mediawiki` line 398.
- **Where:** FIX 5.6.4, the long-code table row of `65-bch-codex-primer.md` (line 121 at `c2b09861`). The text is one the FIX touches, and no tool decodes erasures, so the error is harmless today.
- **Fix (for later):** New cell: `4 / 8 / 15 by the code (BIP-93's long checksum: up to 15 consecutive erasures); the repair tools implement the 4 substitutions only`.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `fix-primer-insert-instruction-eats-heading` — FIX 5.6.6's insertion instruction, followed literally, folds the next heading into the previous bullet (repo: **mnemonic-secret** `design/FIX_bughunt_ms.md`; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-4 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** FIX 5.6.6 heading: "Replace the heading line (with its preceding blank line) by the subsection followed by the heading". That leaves no blank line between `  auditable on the plate.` and `### Unreadable…`; pandoc then renders `…auditable on the plate. ### Unreadable characters: what to type</li>`, so every *Unreadable characters…* cross-reference points at nothing. `make lint` and `make anchor-check` do not catch it. The script (`toolkit-manual-edits.py`, ninth edit: `'\n## Hand…\n'` → `'\n### Unreadable…'`) does it right.
- **Fix (for later):** reword the instruction to "Insert the subsection, then one blank line, between the blank line that precedes the heading and the heading itself (the script's ninth edit does exactly this)." The build applies the manual by the script.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `toolkit-ms-codec-bump-followup-text-incomplete` — FIX 9.4's toolkit FOLLOWUPS text omits T2 and the hashlock plate that `mnemonic repair` cannot read at ms-codec 0.7.0 (repo: **mnemonic-toolkit**; owning phase: **the toolkit's ms-codec bump, `toolkit-ms-codec-bump-bughunt-ms-fixes`**)

- **Surfaced:** 2026-11-01, FIX review r1 M-5 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** FIX 9.4 ("What"). Its ms-cli half lists `ms combine --to` and `ms inspect` of the secret share but not T2 (`ms inspect` of an unknown mnem language, described by 5.5). It does not record that `mnemonic repair` cannot read a hash plate at ms-codec 0.7.0, which is why the new primer text sends a hashlock plate to `ms repair`.
- **Fix (for later):** say "`ms inspect` of the secret share and of an unknown mnem language", and append: "(c) At 0.7.0, `mnemonic repair --ms1` cannot read a hashlock preimage plate (`ms10hash…`): a clean, corrected or `--max-indel` input exits 2 (`reserved-prefix byte was 0x03, expected 0x00`). The BCH primer's *Unreadable characters: what to type* says so; revisit that sentence at the bump."
- **Why deferred:** Minor; the FIX PR carries only C and I. Burn down with the bump.
- **Status:** `deferred-minor`
- **Tier:** `cross-repo`, docs (non-gating)

### `ms-repair-exit-table-char-outside-alphabet` — the `ms repair` exit table's row 2 ("structural ms1 error before correction could run") misleads for a character outside the alphabet, which exits 1, now 2 under the 2026-11-26 constellation exit codes (repo: **mnemonic-toolkit** manual `43-ms.md`, companion PR; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-6 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** `docs/manual/src/40-cli-reference/43-ms.md` exit table (line 780 onward at `c2b09861`); FIX 5.3 keeps it as is. A character outside the alphabet (including a typed `?`, which the primer now discusses) is exactly that structural error, yet #7's message exits 1. It fails closed.
- **Fix (for later):** the row `` | `1` | I/O error or other generic failure. | `` becomes `` | `1` | I/O error or other generic failure, including a character outside the codex32 alphabet (`invalid character '<c>' (not in codex32 alphabet)`, e.g. a typed `?`). | ``, and 5.3 says so.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `primer-printed-commands-have-no-executed-pin` — the BCH primer's printed commands have no executed pin: no RED row, no `verify-examples` transcript (repo: **mnemonic-toolkit** manual, companion PR; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 M-7 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** FIX 2.6 and 5.6.6. 2.6 ran the commands once, on test cards (and again after FIX review r1). Every FIX section 6 row that pins a printed command does run it, so the gap is only the manual's commands.
- **Fix (for later):** the companion PR adds a `verify-examples` transcript (or a toolkit test) per route, on a damaged test card.
- **Why deferred:** Minor; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs / test (non-gating)

### `ms-invalid-char-message-invisible-char` — the #7 message names the character as typed, so an invisible character prints invisibly (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 N-1 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** `friendly_codex32` text for `InvalidChar(c)` (`crates/ms-cli/src/error.rs`). A pasted U+200B gives `error: invalid character '​' (not in codex32 alphabet)`, exit 1 (measured; 2 since the 2026-11-26 constellation exit codes); `ms decode` says `string length 53 …` for the same input.
- **Fix (for later):** an escaped form (`'\u{200b}'`) for non-printing characters would name it.
- **Why deferred:** Nit; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** text (non-gating)
- **Widened (whole-diff s1 N-2, 3bca6ae):** **N-2:** this extends the filed `ms-invalid-char-message-invisible-char`; it is not a re-report. A printable non-ASCII lookalike is named as typed, so U+212A KELVIN SIGN prints `invalid character 'K'`, which reads as an ASCII letter whose lowercase is in the alphabet. It fails closed (exit 1). Fix (later): the filed item's escaped form should cover any non-ASCII character, not only non-printing ones.

### `fix-9-5-cite-toolkit-indel-erasure-item` — FIX 9.5 should cite the existing toolkit item `m-format-indel-erasure-decode-extend-to-8` (repo: **mnemonic-secret** `design/FIX_bughunt_ms.md`; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r1 N-2 (`design/agent-reports/bughunt-fix-review-r1-ms.md`).
- **Where:** FIX 9.5 (`impl-bch-erasure-decoding-ms`). The toolkit item is at `design/FOLLOWUPS.md:4175` (open); its "Companion" line expects an ms entry "to be filed in lockstep when scheduled", and Brian's `?`-in-indel direction is the same work.
- **Fix (for later):** add the item to 9.5's Companions line.
- **Why deferred:** Nit; the FIX PR carries only C and I.
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `fix-2-6-mk1-card-displays-truncated` — FIX 2.6's three `mk1` card displays are cut at 80 columns, so those transcripts do not reproduce as printed (repo: **mnemonic-secret** `design/FIX_bughunt_ms.md`; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r2 (`design/agent-reports/bughunt-fix-review-r2-ms.md`), graded Minor (M-1).
- **Where:** FIX 2.6, lines 527, 541 and 552 (the `mk1` strings of the three transcripts).
- **What:** those lines print the first `mk1` string as 80 characters; the real string is 111. Run with the cards as printed at 527 and 541, the three commands that read them exit 2 (`could not be recovered` and, for the guess, `too many errors ... singleton bound = 8`), not the recorded 5, 4 and 5. Line 552 is truncated too, but its recorded exit 2 is the same either way. With the full strings every recorded result reproduces (exit 5, exit 4 with `--max-subst 1`, exit 5 with the `'2' -> '9'` correction). Conditions: evidence section only, no holder text; the next reader who re-runs 2.6 sees a false failure.
- **Fix (for later):** in those three lines append `zpn3glvvquvgpms6mzamgctgratycf` to lines 527 and 552 (they end `…rfg8rw7dk`) and `kzpn3glvvquvgpms6mzamgctgratycf` to line 541 (it ends `…rfg8rw7d`). The full lines are `mk1qpg397pqqsq5gjlzeeutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms6mzamgctgratycf` (527, 552) and `mk1qpg397pqqsq5gjlze2eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms6mzamgctgratycf` (541).
- **Why deferred:** Minor; the FIX PR carries only C and I (`design/FIX_bughunt_ms.md`).
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `primer-leave-out-two-strings-silent` — the primer's leave-out route exits 2 when characters are left out of two strings of one `mk1`/`md1` card, and the text is silent (repo: **mnemonic-toolkit** manual, via this FIX's 5.6.6; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r2 (`design/agent-reports/bughunt-fix-review-r2-ms.md`), graded Minor (M-2); pre-existing in the text.
- **Where:** FIX 5.6.6 (New block), the paragraph that ends "(not only the damaged one)."
- **What:** characters left out of two strings of one `mk1`/`md1` card: the leave-out command exits 2, and the text is silent. One character out of each of the two `mk1` strings: `--max-indel 1` and `--max-indel 2` both exit 2. One string left out and a (wrong) guess typed in the other works (exit 5; exit 4 with `--max-subst 1`), and route 2 with one wrong guess in each string works (exit 5). Fails closed; the text's scope is "in one string". Conditions: an `mk1`/`md1` card, two of its strings each with an unreadable character, and the leave-out route chosen.
- **Fix (for later):** after "(not only the damaged one)." in 5.6.6: "If unreadable characters are in more than one string of an `mk1` or `md1` card, leave characters out of one string only and type a best guess for the others."
- **Why deferred:** Minor; the FIX PR carries only C and I (`design/FIX_bughunt_ms.md`).
- **Status:** `deferred-minor`
- **Tier:** `cross-repo`, docs (non-gating)

### `fix-2-6-ms-split-transcript-abridged` — FIX 2.6's `ms split` transcript is not what `ms split` prints (repo: **mnemonic-secret** `design/FIX_bughunt_ms.md`; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r2 (`design/agent-reports/bughunt-fix-review-r2-ms.md`), graded Nit (N-1).
- **Where:** FIX 2.6, the `ms split` transcript.
- **What:** the doc shows `share 1: ms12h997qq65…`; the tool prints all N shares on stdout (grouped in fives) and `share i of N:` labels on stderr. The shares used afterwards are valid (the `ms combine` block reproduces).
- **Fix (for later):** show `$ ms split …` as three stdout lines of share strings and note that the `share i of N:` labels are on stderr, or mark the line "(abridged)".
- **Why deferred:** Nit; the FIX PR carries only C and I (`design/FIX_bughunt_ms.md`).
- **Status:** `deferred-minor`
- **Tier:** docs (non-gating)

### `primer-lowercase-rule-after-subst-hint` — the primer's leave-out bullet gives the lowercase rule after the `--max-subst 1` hint that cannot help a capitals card, and its preamble says "as you read it" (repo: **mnemonic-toolkit** manual, via `design/FIX_bughunt_ms.md` 5.6.6; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-01, FIX review r3 (`design/agent-reports/bughunt-fix-review-r3-ms.md`), graded Minor (M-1).
- **Where:** FIX 5.6.6 New block (and the ninth edit of the script): the preamble "Put the card in `card.txt` as you read it", the code block, and the sentence order "Exit 2 means nothing was found: if the string may also hold a wrong character, run the command again with `--max-subst 1` added ... This search reads lowercase only: if your plate is engraved in capitals, type the card in lowercase for this command".
- **What:** A holder with an engraved capitals plate follows the preamble ("as you read it", so capitals), runs the printed command (exit 2), and reads the next sentence, which sends them to `--max-subst 1`; that also exits 2 on every capitals card (measured above). The rule that fixes it is four lines later in the same bullet. Fails closed (exit 2, no wrong string); the text does say what to do. Conditions (the likelihood test): (a) a capitals plate, which is the fork's default for an `ms1` seed plate, so not unusual; (b) the holder runs the command before reading the end of the bullet; (c) on exit 2 they follow the `--max-subst 1` hint without reading the next sentence. (b) and (c) are two unusual conditions, and the tool fails closed, so this is Minor; no printed command fails once the bullet is read to its end.
- **Fix (for later):** In 5.6.6, move the sentence so the rule precedes the command. Delete from the end of the first bullet: "This search reads lowercase only: if your plate is engraved in capitals, type the card in lowercase for this command (the second way takes either case). " and in the bullet's first sentence replace "Give `--max-indel` the number you left out (1 to 4; this example left out 1):" with "Type the card in lowercase for this command, even if your plate is engraved in capitals: this search reads lowercase only (the second way takes either case). Give `--max-indel` the number you left out (1 to 4; this example left out 1):". Same edit in the script's ninth edit; re-record its sha256.
- **Why deferred:** Minor; the FIX PR carries only C and I (`design/FIX_bughunt_ms.md`).
- **Status:** `deferred-minor`
- **Tier:** `cross-repo`, docs (non-gating)

### `ms-decode-calls-punctuation-mixed-case` — `ms decode` and `ms inspect` call `?` or `!` in a lowercase string "mixed case", where `ms repair` (after FIX_bughunt_ms) says "invalid character" (repo: **mnemonic-secret**; owning phase: **the next ms triage pass**)

- **Surfaced:** 2026-11-01, while checking `design/FIX_bughunt_ms.md`, and the round-2 triage's open question (`/scratch/cache/bughunt/ms2/reach-t1-decode-chars.txt`). No RED row yet. Proposed grade Minor: it fails closed and names the character, but calls it a case error; it needs a holder who types a punctuation mark, such as BIP-93's `?`, into `decode` or `inspect` on a lowercase string.
- **What:** on ms 0.20.1, `echo 'ms10entrsqz4?42424242424242424242424q8lurdrzjnyn08' | ms decode -` prints `error: mixed case at character '?' (codex32 strings must be all-lower or all-upper)`, exit 1; `!` gives the same; `b` gives `invalid character 'b' (not in codex32 alphabet)`; the all-uppercase twin with `?` gives `invalid character '?'`. Cause: the vendored codex32 `set_check_case` (`crates/ms-codec/src/codex32/checksum.rs:166`) treats any ASCII character that is neither a digit nor lowercase as uppercase.
- **Proposed fix (for the triage to confirm):** only an ASCII letter sets or checks the case; any other character outside the alphabet is `InvalidChar(c)`, so `ms decode` and `ms inspect` print `invalid character '?' (not in codex32 alphabet)`, exit 1, the text `ms repair` prints after FIX_bughunt_ms. It edits vendored codex32 code, whose parity gate covers valid strings only. The toolkit's `mnemonic repair` already refuses with its own accurate text (`non-bech32 char '?' at position N`, exit 2).
- **Status:** `needs-triage`
- **Tier:** text (grade at triage)

### `impl-bch-erasure-decoding-ms` — erasure decoding of `?` for ms1, the third leg of `impl-bch-erasure-decoding-md-mk` (repo: **mnemonic-secret**, first step in **mnemonic-toolkit**; owning phase: **after the bug-hunt fix PR**)

- **Surfaced:** 2026-11-01, bug-hunt triage round 2, T1 and T1b (`design/agent-reports/bughunt-triage2-ms.md`, `bughunt-grade2-ms.md`). BIP-93 line 152: "up to 8 unreadable characters (called erasures)"; lines 155 and 158: "we recommend that: … Implementations interpret "?" as an erasure." Brian 2026-11-01: "Fix bugs before erasure feature work". The bug-fix PR (`design/FIX_bughunt_ms.md`) makes a `?` a correct refusal (`invalid character '?' (not in codex32 alphabet)`, exit 1) and corrects the toolkit manual's BCH primer, which promised 8-erasure correction.
- **Companions:** `descriptor-mnemonic/design/FOLLOWUPS.md` and `mnemonic-key/design/FOLLOWUPS.md` → `impl-bch-erasure-decoding-md-mk`, filed 2026-07-10 by the BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-1), which downgraded md1/mk1's erasure MUST to SHOULD/informative. ms was outside that cycle. This entry is the ms1 leg.
- **Code:** ms1's string layer is the vendored rust-codex32 0.1.0 (`crates/ms-codec/src/codex32/`; no erasure code). Its substitution decoder is ms-codec's own `bch.rs`/`bch_decode.rs` (BIP-93's regular code, target `MS_REGULAR_CONST = 0x10ce0795c2fd1e62a`). `bch_decode.rs` was forked from mk-codec v0.3.1 and mirrors md-codec's, so the three legs share one decoder shape and differ in target residue.
- **Measured (controller, `/scratch/cache/bughunt/ms2/controller-subst-probe.txt`):** `ms repair` corrects 1, 2, 3 and 4 random substitutions to the original in 300/300 trials each and refuses 5 and 6 in 300/300, with no miscorrection. One or two `?` gave exit 1 with #7's length message in 20/20. Rewriting each `?` as `q` and then repairing corrected every case up to 4 marks (300/300 at k = 4). Also measured: leaving 1-4 characters out and running `mnemonic repair --max-indel N` recovers them (exit 5; controller `controller-indel-probe.txt`, grading `/scratch/cache/bughunt/ms-grade/probe/indel_probe.txt`).
- **Triage estimate:** polymod is GF(2)-linear in the symbols, so an erasure solve is a 65-equation system in 5e unknowns; the triage's Python oracle (`/scratch/cache/bughunt/ms2/erasure_oracle.py`) recovers 1-8 scattered and 8 or 13 consecutive erasures uniquely. The work: `?` parsing, the solver, a policy for erasures mixed with substitutions, `CorrectionDetail.was = '?'`, exit 4, spec and TRACE rows, manual lockstep, then an ms-codec release and a toolkit bump. About 150-250 lines of production code, 20+ tests, three repos. Fill-and-check (32^e candidates) is exact for small e and not usable at 8.
- **Design direction (Brian 2026-11-01, "So maybe a better fix is to add "?" feature to indel?"):** the preferred first step. The toolkit's `mnemonic repair` accepts `?`, fills each marked position with all 32 symbols (32^k candidates; practical to about k = 4-5), checksum-checks, and reports through the existing indel/VERIFY-ME exits for ms1, mk1 and md1 alike. A valid fill of 8 or fewer marked positions is unique by BIP-93's 8-erasure guarantee, and with substitutions mixed in while marks + 2 × substitutions ≤ 8 (md1/mk1 need their code distance confirmed). True BCH erasure decoding (to 8 marks, and re-upgrading the md1/mk1 BIP MUST) stays the later leg.
- **Journey input (Brian 2026-11-01, "Knowing exactly which character on a plate is unreadable will be common and user might even be able to tell that only a few options are possible for the unreadable character"):** known-position fill is the primary model. Per-position candidate sets (for example `[ce]`; `?` = any of the 32 symbols) cut the search to the product of the set sizes. At most 8 marks stays unique; with more marks the tool lists every valid candidate as VERIFY-ME and refuses to pick. `?` and `[` are shell glob characters, so the feature spec settles quoting (ms1 already reads stdin or `--in`). The feature spec starts with a live journey walk with Brian.
- **Rows:** `crates/ms-codec/tests/bughunt_t.rs::bughunt_ms_t1_question_mark_erasure` and `::bughunt_ms_t1b_eight_erasures_recovered`, both `#[ignore = "planned-feature: impl-bch-erasure-decoding-ms"]`; they test `ms_codec::decode_with_correction`, so they stay ignored until ms-codec itself fills `?`. That change also flips the `?` cases of `bughunt_ms_07_codec_non_alphabet_is_invalid_char` and `bughunt_ms_07b_repair_names_char_as_typed` from refusal to recovery, and the BCH primer's "Unreadable characters: what to type".
- **Status:** `planned-feature`
- **Tier:** `feature` / cross-repo

### `ms-encode-shares-zero-n-check-order-unpinned` — `encode_shares` ZERO: the FIX's "`n != 1` is checked first" has no row (mutant F1c survives) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), M1; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **M1 (F1c). `encode_shares` ZERO: "`n != 1` is checked first" is unpinned.** FIX 2.1 says `n != 1` still returns `InvalidShareCount { k: 0, n }` first. Moving `encode(tag, secret)?` ahead of the `n` check survives: a reserved tag with `n = 2` then returns `ReservedTagNotEmittedInV01` instead of `InvalidShareCount`. Conditions: a library caller passing `Threshold::ZERO` (none does; `ms split -k 0` refuses earlier), with `n != 1`, with a reserved or mismatched tag. Both outcomes are refusals. Fix text (one more assertion in row 01): `assert!(matches!(encode_shares(seed_tag, Threshold::ZERO, 2, &entr16), Err(Error::InvalidShareCount { k: 0, n: 2 })));`

### `ms-first-non-alphabet-char-unpinned` — "first non-alphabet character ends the parse" has no row: every row has one bad character (mutant F2e survives) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), M2; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **M2 (F2e). "First" non-alphabet character is unpinned.** FIX 2.4 says the first data-part character not in the alphabet ends the parse. A variant that scans on and reports the last one survives (every row has a single bad character). Conditions: two or more non-alphabet characters in one `ms repair` input. It still refuses, naming a character that really is invalid. Fix text (codec 07): `format!("{}b?{}", &good[..12], &good[14..])` must give `InvalidChar('b')`.

### `ms-combine-json-preimage-phrase-unpinned` — `ms combine --json` (default `--to phrase`) on a preimage set is unpinned (mutant F3b2 survives) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), M3; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **M3 (F3b2). `ms combine --json` (default `--to phrase`) on a preimage set is unpinned.** Passing `false` instead of `args.json` to `emit_preimage` survives: `--json` would print the text record. The build rewrapped this line in the new `if args.to == CombineTo::Phrase`. Conditions: a future edit to that line, on a preimage set, with `--json`. Fix text (new row next to 04e): `ms combine --json -` on the preimage shares exits 0 with stdout equal to `ms decode --json -` on `encode(Tag::HASH, &x)`.

### `ms-combine-to-ms1-stderr-unasserted` — `ms combine --to ms1` stderr is unasserted (mutants F3i, F3j survive) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), M4; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **M4 (F3i, F3j). `--to ms1` stderr is unasserted.** Printing the "these 64 hex characters" warning on `--to ms1` text mode survives (F3i), as does dropping the PrivateKeyMaterial advisory on `--to ms1` (F3j; no test anywhere asserts that advisory for `--to ms1`, for any kind, so this half is older than the build, and it is secret-handling, which is never C or I). Conditions: a regression in a one-arm code path, on a preimage set with `--to ms1`. Fix text: add `assert_eq!(err_s(&o), format!("{PRIVATE_KEY_ADVISORY}\n"));` to rows 04 and 04c.

### `ms-inspect-t2-pinned-at-one-point` — `ms inspect` T2 (`mnem-unknown-language`) is pinned at one point only (mutants F5b, F5c, F5d survive) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), M5; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **M5 (F5b, F5c, F5d). T2 is pinned at one point.** Row t2 uses code 10 with a valid length. Survivors: the reason pushed after `payload-length-mismatch` (FIX 2.5 and section 3 item 5 say before it); `get(code as usize + 1)` (flags code 9, Portuguese, as unknown: a false FAIL on a valid card; no test inspects a mnem string with code 9); `code == 10` only (codes 11..255 and 0x10 unflagged). The real code is one expression, `MNEM_LANGUAGE_NAMES.get(code as usize).is_none()`, so these need a future edit. Conditions: an edit to that expression, and (for the order) a hand-made string with both an unknown code and a bad length. Fix text (extend row t2): inspect a language-9 mnem string and assert `OK: would decode v0.2`; inspect a language-0x10 string and assert `mnem-unknown-language`; inspect language 10 with a payload of 17 bytes after the code and assert `failure_reasons` starts `["unexpected-string-length", "mnem-unknown-language", "payload-length-mismatch"]` (check the exact vector against the built `ms` before pinning).

### `ms-inspect-secret-share-k3-to-9-unpinned` — `ms inspect` secret share at k = 3..9 is unpinned: only k = 2 has a row (mutant F4e survives) (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), N1; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **N1 (F4e). Secret share at `k` = 3..9.** Only `k` = 2 is pinned; a predicate narrowed to `threshold == 2` survives. The predicate is `share_index == 's'` and `is_share` already gates on `2..=9`, so it is hypothetical.

### `ms-combine-to-ms1-read-back-claim-unpinned` — FIX 2.2 and manual 5.1 say `ms decode` and `ms hashlock --in` read the `--to ms1` string; no row runs them (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s2.md` (commit 4dfdc39), N2; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **N2. The read-back claim has no row.** FIX 2.2 and manual 5.1 say the `--to ms1` string is read by `ms decode` and `ms hashlock --in`. Row 04 compares it to `ms_codec::encode(Tag::HASH, ...)` but never runs those commands. They work on the built `ms` (checked above).

### `ms-repair-exit4-unverified-line-for-hashlock-plate` — the primer sends a damaged hashlock plate to `ms repair`, whose exit-4 "confirm the derived address/xpub" line does not fit a preimage (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s1.md` (commit 3bca6ae), N-1; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** **N-1:** the primer newly sends a damaged hashlock plate to `ms repair` ("use the second way for those"). `ms repair`'s unchanged exit-4 stderr then says "confirm the derived address/xpub against a known-good copy". A preimage has neither, and `ms derive` refuses it. The primer's own "compare the result with the plate" is the usable check, and a wrong preimage cannot spend, so no funds are at risk. Fix (later): a preimage-kind variant of the UNVERIFIED line, for example "confirm with `ms hashlock --in` that its digest matches the hash in your wallet policy".

### `ms-decode-repair-advise-combine-for-s-index-share` — `ms decode` and `ms repair` on an s-index share still advise `ms combine`, which `ms combine` refuses (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Status:** `deferred-minor`
- **Source:** `design/agent-reports/whole-diff-bughunt-ms-s1.md` (commit 3bca6ae), first bullet of "Design lines (ungraded)"; filed 2026-11-01 from the bug-hunt ms whole-diff review.
- **What:** `ms decode` and `ms repair` on an s-index share (threshold 2-9) still advise "use `ms combine` to recombine K shares", which `ms combine` refuses. That is pre-existing text, and it now contradicts the new `inspect` reason for the same string.

### `verb-ownership-docs-review-minors` — arch-docs whole-diff s1 Minor m-2 and Nit n-3 (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

deferred-minor. From the toolkit-side review report `agent-reports/whole-diff-arch-docs-s1.md` (coordinator repo), 0C/1I/2M/4N; I-1 is fixed in this PR.

- m-2: `crates/ms-cli/README.md` "press Enter, then Ctrl-D" does not end input in a Windows console (Ctrl-Z then Enter). Fails closed: the tool keeps waiting. Suggested: "(paste the string, press Enter, then Ctrl-D; in a Windows console, Ctrl-Z then Enter)".
- n-3: `README.md:85` "one of three sibling format crates" and `CLAUDE.md` "Four-way star" omit mt-codec and mr-codec.
- Owed when `ms repair` is removed: it cannot go before the toolkit's ms-codec pin reaches 0.8 or later (`toolkit-ms-codec-bump-bughunt-ms-fixes`) and `mnemonic repair` reads kind `0x03` (hashlock preimage plates); the README's "planned for removal" sentence and its hashlock sentence change with it.

### `ms-output-sink-fix-r1-m1-mr-manual-line` — the FIX document cites `45-mr.md:48`, which is L45 at toolkit f1388e8c (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-1 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (line 37 at head 778014c): `45-mr.md:48` is L45 at toolkit f1388e8c. Correct the cite.

### `ms-output-sink-fix-r1-m2-manual-says-nothing-of-closed-stdout` — the manual paragraph says nothing of `>&-` (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-2 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (line 91 at head 778014c, the manual paragraph) says nothing of `>&-` (exit 0, output discarded), which mr's row states. The grade's text is held verbatim, so adding it is a ruling, not a builder edit.

### `ms-output-sink-fix-r1-m3-flush-in-out-write-unseen` — no row can see the flush in `Out::write` (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-3 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `crates/ms-cli/tests/output_errors.rs` (section 4): no row can see the flush in `Out::write`; a plant removing it survives. Equivalent today because every output ends in a newline.

### `ms-output-sink-fix-r1-m4-build-order-no-commit-step` — build order step 2 has no commit and the mutation gate has no build-order step (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-4 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (lines 983-990 and 1006 at head 778014c): step 2 of the build order has no "commit", and the mutation gate has no build-order step.

### `ms-output-sink-fix-r1-m5-cite-ms-manual-exit-codes` — P-2 should cite toolkit `ms-manual-exit-codes` as the owner of exit-3 text (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-5 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (lines 1074-1078 at head 778014c, P-2): cite toolkit `ms-manual-exit-codes` (f1388e8c `design/FOLLOWUPS.md` L6613) as the owner. The R1 fold already applied this wording as part of the P-2 ruling; the entry stays so the finding has a trace.

### `ms-output-sink-fix-r1-m6-only-the-sink-names-stdout-platform-and-alias` — `only_the_sink_names_stdout` sits under the linux cfg and misses an alias (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding M-6 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `crates/ms-cli/tests/output_errors.rs:11`: `only_the_sink_names_stdout` is platform-free but sits under the file's `cfg(target_os = "linux")`; its text match misses an alias (`use std::io::stdout as so; so()`).

### `ms-output-sink-fix-r1-n1-short-sha-without-a-length` — P-1 says "short sha" without a length (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding N-1 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (line 1069 at head 778014c, P-1): say "the 7-character short sha".

### `ms-output-sink-fix-r1-n2-tier-v1plus-for-a-resolved-entry` — block 3.8 `ms-future-format-silent-exit-3` has Tier `v1+`, defined as "deferred indefinitely", for a resolved entry (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding N-2 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** Block 3.8, entry `ms-future-format-silent-exit-3`: Tier `v1+` is defined as "deferred indefinitely" (this file's tier list) for a resolved entry.

### `ms-output-sink-fix-r1-n3-rule-q4-line-range` — the FIX document cites rule Q4 as L102-124 and the brief cites L102-151 (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-ms-output-sink-r1.md` finding N-3 (review of `design/FIX_ms_output_sink.md` at head 778014c).
- **What:** `design/FIX_ms_output_sink.md` (line 13 at head 778014c): cites rule Q4 as L102-124; the brief cites L102-151.

### `ms-output-sink-wd-s1-m1-changelog-history-json-forms` — the CHANGELOG history sentence says `split` and `derive` exited 0 on a failing stdout; their `--json` forms panicked (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-ms-output-sink-s1.md` finding M-1 (whole-diff review of PR #25 at head c5f43b7a).
- **What:** `CHANGELOG.md` (lines 12-14 at head c5f43b7a) says `split` and `derive` "dropped the error and exited 0". Run on the base with `>/dev/full`: `derive --json` and `split -k 2 -n 3 --json` exit 101 (panic); `split` in its text form, `hashlock --json` and `decode --json` of a preimage plate exit 0. The new behaviour is described correctly; only the history sentence is inexact. Wording: "`split` and `derive` (their text forms), `hashlock`, `decode` of a hashlock preimage plate, `--help` and `--version` dropped the error and exited 0".

### `ms-output-sink-wd-s1-m2-sigxfsz-file-size-limit` — a stdout file over `ulimit -f` kills ms with SIGXFSZ (exit 153), before and after the output sink (repo: **mnemonic-secret**; owning phase: **ms-output-sink-followups**)

- **Status:** `deferred-minor`
- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-ms-output-sink-s1.md` finding M-2 (whole-diff review of PR #25 at head c5f43b7a; not from that diff).
- **What:** `bash -c 'ulimit -f 2; ms gui-schema > f'` dies by signal (exit 153) with 2048 bytes written, on the base and on the head. It fails closed. With `trap '' XFSZ` the head exits 1 with `ms: cannot write the output: File too large (os error 27)`. Possible change: ignore SIGXFSZ at start so a file-size limit is a write error like the others.

### `vendor-freshness-shared` — one shared vendor-freshness gate for five repos

- **Spec:** mnemonic-toolkit `design/SPEC_vendor_freshness_shared.md`.
- **Status:** resolved -- shipped by this PR
- Companion: mnemonic-toolkit design/FOLLOWUPS.md::vendor-freshness-shared

### `ms-output-sink` — a stdout write error panicked (exit 101) or was dropped (exit 0, output lost) (repo: **mnemonic-secret**; owning phase: this PR)

- **Surfaced:** 2026-11-13, the crash sweep's F1 family rule (coordinator `agent-reports/grade-mk-crash-sweep-1.md` Q4) and the ms triage (`agent-reports/triage-ms-output-errors.md`); graded in `agent-reports/grade-ms-md-output-errors.md`: full stdout Important, silent exit 0 Important, closed reader Minor (fixed here at no extra cost).
- **Where:** every `println!`/`print!` of `crates/ms-cli/src`, the four direct writers (`cmd/decode.rs` `emit_preimage`, `cmd/split.rs` `emit_text`, `cmd/derive.rs` text, `cmd/hashlock.rs`), and clap's `e.print().ok()` in `main.rs`.
- **What:** One stdout path, `src/sink.rs` (`out.rs` is `--out FILE`): a closed pipe stops the output and keeps the verb's code; any other stdout error prints `ms: cannot write the output: <error>` and exits 1 for an `Ok` return (0, `repair`'s 4), keeping an `Err` return's code (1, 2, 3, 4, 64); a stderr error is ignored. Since the 2026-11-26 constellation exit codes it ADDS 32 to the verb's code below 64 (0 becomes 32, `repair`'s 20 becomes 52) and keeps 64 and 101. Rows: `tests/output_errors.rs`.
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md::ms-manual-when-stdout-fails` (the `43-ms.md` section; it lands with the toolkit PR that pins the first ms-cli release carrying this fix).
- **Status:** `resolved cf996a7`
- **Tier:** `cross-repo`

### `ms-future-format-silent-exit-3` — a reserved-tag ms1 made decode/derive/hashlock/repair exit 3 with no output (repo: **mnemonic-secret**; owning phase: this PR)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/architect-crash-sweep-exit-sets.md` Q4 E4 (Important: the tool did not name the problem).
- **Where:** `crates/ms-cli/src/main.rs` `emit_error`: the text-mode skip for `CliError::FutureFormat`.
- **What:** The skip exists because `verify` prints its own `OK: valid future format` line on stdout (`cmd/verify.rs` `emit_future_format`); `decode`, `derive`, `hashlock` and `repair` print nothing, so a reserved-tag ms1 (`seed`) exited 3 with stdout and stderr empty. The skip now applies to `verify` only; the other four print `error: tag "seed" reserved-not-emitted in v0.1; deferred to v0.2+`. Rows: `tests/future_format_names_the_problem.rs`.
- **Status:** `resolved cf996a7`
- **Tier:** `v1+`

### `ms-derive-phrase-arm-no-one-liner` — the argv guard's derive phrase arm says "there is no one-liner", but one exists (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/grade-ms-remedies.md` ("Logged, no grade"); graded Minor.
- **Where:** `crates/ms-cli/src/argv_guard.rs` `private_channels`, the `"derive"` phrase arm (F-581's text).
- **What:** the arm prints two commands (`ms encode --in seed.txt --out card.ms1`, then `ms derive --in card.ms1`) and the comment says there is no one-liner. `ms derive --phrase - < seed.txt` exits 0 (measured), so the text costs the holder one extra step. Not wrong, and nothing fails as printed.
- **Why deferred:** Minor; the passphrase still needs its own channel, and the remedy-text FIX carries only the Important items.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `ms-remedies-review-minors` — Minors and Nits of the remedy-text diff review (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-ms-remedies-diff.md` (0 C / 2 I / 9 M / 3 N; both Importants fixed on the branch).
- **Where:** `crates/ms-cli/tests/argv_remedy_runs.rs`, `crates/ms-cli/src/argv_guard.rs` `private_channels`, `crates/ms-cli/src/cmd/hashlock.rs`, `design/SPEC_ms_hashlock.md`.
- **What:**
  - M-1: `c_phrase_stdin_remedy` runs a retyped list, not the refusal's own text; the review gives the row `c2_phrase_stdin_refusal_channels_run_as_printed` (run, not added).
  - M-2: no row drives the shared ms1 arm for `derive`, `inspect`, `combine`; rows `k_derive_ms1` and `k_inspect_ms1` are given (run, not added).
  - M-3: the derive passphrase line can lose `< pass.txt` unseen (the row feeds an empty stdin).
  - M-4: the printed `-k K -n N` and `FILE` are placeholders; pasted as printed, `ms split -k K -n N --in seed.txt` exits 64. The text never says K and N are numbers.
  - M-5: mutation survivor `cmd/hashlock.rs:603` (`!(args.json && args.no_engraving_card)` replaced by `true`): no row with `--json --no-engraving-card`; older than this fix.
  - M-6: `design/SPEC_ms_hashlock.md` :300, :510, :876 cite `payload_lang.rs:61`; the `unreachable!` arm is at :68.
  - M-8: for a preimage plate through `verify`/`derive`, an entropy card through `hashlock` and an `s` card through `combine`, the guard prints an `--in FILE` line that then exits 1 or 2; it fails closed and the refusal names the right verb.
  - N-1: `ms derive --passphrase X` leads with `ms encode --in seed.txt --out card.ms1`, which replaces an existing `card.ms1` (the 2026-08-26 overwrite ruling).
  - N-2: `ms hashlock --passphrase X` (not a hashlock flag) prints `--hashlock-phrase-stdin < phrase.txt`.
- **Why deferred:** Minor and Nit; the review stops at 0 C / 0 I.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `ms-split-out-refuses-existing` — `ms split --out` overwrote an existing share set (repo: **mnemonic-secret**; owning phase: this PR)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/grade-ms-remedies.md` §7; owner ruling 2026-11-13 ("Refuse"); graded Important.
- **Where:** `crates/ms-cli/src/cmd/split.rs` (`run`, `write_shares`), `crates/ms-cli/src/out.rs` (`refuse_existing_out`, `write_artifact_create_new`).
- **What:** `--out FILE` over an existing file exited 0 and replaced the old set; a new set does not combine with the old one (`id mismatch among shares`). Now exit 64 before the secret is read, and the create is `create_new`. Rows: `tests/split_out_refuses_existing.rs`, the unit test in `cmd/split.rs`.
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md::ms-split-out-refuses-existing-manual` (`43-ms.md`, `67-split.md`); mnemonic-gui `design/FOLLOWUPS.md::ms-split-out-help-mirror` (`src/schema/ms.rs` split `--out` help).
- **Status:** `resolved 97d5170` (PR 27) (verified shipped 2026-11-28 incomplete-CLI survey: `split.rs:203,293`, `out.rs:97-146` `refuse_existing_out` / `write_artifact_create_new`; rows `tests/split_out_refuses_existing.rs`).
- **Tier:** `cross-repo`

### `ms-split-out-review-minors` — Minors and Nits of the `split --out` refusal review (repo: **mnemonic-secret**; owning phase: **none — ownerless residue**)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-ms-split-out-diff.md` (0 C / 1 I / 2 M / 2 N; the Important, a missing row, is added on the branch).
- **Where:** `crates/ms-cli/src/out.rs` `write_artifact_create_new`, `design/SPEC_ms_v0_2_kofn.md` §3, `crates/ms-cli/tests/f677_help_matches_behaviour.rs`.
- **What:**
  - M1: a write that fails after the create (no space, a quota, a file-size limit) exits 1 and leaves a 0-byte FILE; the next run refuses it as "the old one". Also true of `hashlock --random`. The review gives the fix (remove the file this run created when the write fails) and the row `a_failed_write_leaves_no_file_behind` (run, not added).
  - M2: the kofn spec bullet says the refusal comes "before the secret is read"; a FILE that appears after the check is refused at the create (exit 64, after the read), and `FILE/` naming a regular file fails at the create with exit 1. Both fail closed. The review gives the sentence to append.
  - N1: f677 `fixtures()` returns early for split, so a fixture added after that point is silently absent under split.
  - N2: the refusal could say the old file is unchanged; ruled text, not changed.
- **Why deferred:** Minor and Nit; the review stops at 0 C / 0 I.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `hashlock-echo-pty-sleep-flake` — echo_off_at_terminal pty helper types after a fixed 700 ms sleep (repo: **mnemonic-secret**; owning phase: **none — end batch**)

- **Surfaced:** 2026-11-19, coordinator `agent-reports/review-directfix-ms-hashlock-echo.md` (Minor, M).
- **Where:** `crates/ms-cli/tests/echo_off_at_terminal.rs` `on_pty`, the 700 ms sleep before typing.
- **What:** fixed 700 ms sleep before typing; on a loaded runner the child may not have set the mode yet, so the pty echoes and the test fails spuriously (flaky red, never a false green). Poll the slave termios (or wait for the stderr prompt) instead.
- **Why deferred:** Minor; flaky red only, never a false green.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `hashlock-echo-restore-and-notty-untested` — no pty row covers restore-after-exit or the non-tty path (repo: **mnemonic-secret**; owning phase: **none — end batch**)

- **Surfaced:** 2026-11-19, coordinator `agent-reports/review-directfix-ms-hashlock-echo.md` (Minor, M).
- **Where:** `crates/ms-cli/tests/echo_off_at_terminal.rs`.
- **What:** no test covers restore-after-exit (error path, e.g. a bad ms1 via `decode -`), `combine -`, or the non-tty no-change path; only the two happy paths are pinned. Add a pty row that reads a bad ms1, then checks the pty termios ECHO bit is back on before the slave closes.
- **Why deferred:** Minor; the happy paths are pinned and the review stops at 0 C / 1 I.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `hashlock-echo-bool-ignored` — the `bool` from EchoOff::new is ignored at the echo guards (repo: **mnemonic-secret**; owning phase: **none — end batch**)

- **Surfaced:** 2026-11-19, coordinator `agent-reports/review-directfix-ms-hashlock-echo.md` (Nit, N).
- **Where:** `crates/ms-cli/src/hashlock_phrase.rs` (`is_tty.then(crate::passphrase_input::EchoOff::new)`) and `crates/ms-cli/src/parse.rs` `read_in_file`.
- **What:** `is_tty.then(EchoOff::new)` and the parse.rs variant bind a `(EchoOff, bool)` tuple option; the `bool` (echo actually disabled) is ignored, so if tcsetattr fails the read proceeds silently visible. Matches "no prompt" behaviour of the sibling but is worth a line in the comment.
- **Why deferred:** Nit; matches the sibling's behaviour.
- **Status:** `deferred-minor`
- **Tier:** `v1+`

### `in-dev-tty-echoes` — `--in /dev/tty` echoes a typed secret at a terminal (repo: **mnemonic-secret**; owning phase: **none — end batch**)

- **Surfaced:** 2026-11-19, coordinator `agent-reports/review-directfix-ms-hashlock-echo.md` (Nit, from I1).
- **Where:** `crates/ms-cli/src/parse.rs` `read_in_file`.
- **What:** `--in /dev/tty` echoes as well. It is a different fd from stdin, so it is out of the `/dev/stdin` fix's shape.
- **Why deferred:** Nit; a separate fd and not part of the `/dev/stdin` fix.
- **Status:** `deferred-minor`
- **Tier:** `v1+`
- [ms-changelog-restore-wording] status=open grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-ms30-changelog.md#m1 repo=mnemonic-secret :: CHANGELOG (echo-off bullet) and hashlock_phrase.rs:110 say the terminal mode is "restored on every exit path"; not true for SIGKILL or abort and no test asserts restoration. Proposed text: "the terminal mode is restored when the read ends, on an error, and on Ctrl-C or other termination signals;".
- [ms-changelog-stdin-path-wording] status=open grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-ms30-changelog.md#n1 repo=mnemonic-secret :: CHANGELOG names only `--in /dev/stdin`; path_is_stdin also matches /dev/fd/0, /proc/self/fd/0 and any path resolving to fd 0. Proposed text: "`--in /dev/stdin` (or any path naming stdin)".
- [ms-hashlock-json-record-notice-antecedent] status=open grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#m-1 :: under ms hashlock --emit-record --json the card ends THIS RECORD CARRIES THE PHRASE although the record is only in the JSON (phrase_record); architect to word the --json variant.
- [ms-hashlock-out-dev-stdout-card-claim] status=open grade=N kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#n-1 :: ms hashlock --out /dev/stdout puts the preimage on stdout while the card says it is in the file and stdout carries only the digest.
- [ms-hashlock-group-size-help-card] status=open grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: ms hashlock --group-size help says the ms1 is grouped on the card, but under --out or --json the card prints no ms1; reword to say the flag applies in text mode without --out.
- [sp-ms-fix-stale-proposed-and-q2-text] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: ms FIX section 2b heading still says PROPOSED and section 10 Q2 still says the hex stays on stderr (before its Ruled sentence); header provenance omits the r2 folds.
- [ms-hashlock-random-json-only-copy] status=open grade=N kind=secret owner=none filed=2026-11-22 src=coordinator/agent-reports/architect-hashlock-stderr-preimage.md :: under --random --out F --json the notice says F is the only copy while the JSON on stdout also carries the preimage; proposed wording in the report.
- [ms-repair-out-help-stdout-report] status=open grade=N kind=secret owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B021.md repo=mnemonic-secret :: `ms repair --in F --out OUT` still prints the report with the corrected ms1 on stdout (ruled, repair.rs:159); the help example main.rs:154 says "the repaired ms1 alone, to an owner-only file", which reads as if stdout is quiet; say the report stays on stdout.
- [ms-argv-flaglike-passphrase-echo] status=open grade=M kind=secret owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B022.md repo=mnemonic-secret :: under --allow-argv-secret, `--passphrase -X` is refused with the value quoted (argv_guard.rs:389-399 `{whole} was given {shown:?}`); a passphrase that really begins with `-` is echoed on stderr. Name the flag and length only.
- [ms-combine-entropy-json-language-null] status=open grade=N kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B042.md :: ms combine --to entropy --json emits language null for a non-English mnem set (combine.rs:259-270); the hex is correct and the stderr non-English advisory fires.
- [alpha-ci-m1-ms] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=ms :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2).
- [alpha-ci-m3-ms] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=ms :: cron table not matched: fuzz is 19 7; confirm intended.
- [alpha-ci-m6-ms] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=ms :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise).
- [alpha-ci-m7-ms] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m7 repo=ms :: fuzz-smoke smoke job has a redundant if (schedule || dispatch) && (schedule || (dispatch && full)), equivalent to the plain gate; simplify.
- [alpha-ci-m3-ms] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=ms :: cron table not matched: fuzz is 19 7; confirm intended. (2026-11-24: intended: fuzz 19 7 (493c5de) predates the ruling, which adds a cron only to a file with none)
- [alpha-ci-m1-ms] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=ms :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2). (2026-11-24: intended: the ruling keeps an existing concurrency group; the run_id group predates it (7b470ea) and never cancels a nightly run)
- [alpha-ci-m6-ms] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=ms :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise). (2026-11-24: stale for ms: a fuzz-path push runs the ungated build job (fuzz-smoke.yml:54), the compile gate; only smoke is skipped)
- [ms-combine-entropy-json-language-null] status=wontfix@architect-followups-decisions-1124 grade=N kind=ux owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B042.md :: ms combine --to entropy --json emits language null for a non-English mnem set (combine.rs:259-270); the hex is correct and the stderr non-English advisory fires. (2026-11-24: language, phrase and word_count are null for every --to entropy set, English included (emit_entropy); no phrase is emitted, and stderr names the language)
- [ms-verify-mnem-labelled-entr] status=open grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-I5 repo=mnemonic-secret :: ms verify (no --phrase) prints "valid v0.1 entr" for a Mnem card (verify.rs:172,177); render the payload kind and language; wording pending grade-ms Q7
- [ms-vectors-default-not-compact] status=open grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M1 repo=mnemonic-secret :: ms vectors default prints the 38-line asset verbatim (vectors.rs:29-34) against SPEC_ms_cli_v0_1 §2.5 "compact by default"; serialize compact and assert one line
- [ms-fuzz-lockfile-stale] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M2 repo=mnemonic-secret :: fuzz/Cargo.lock pins ms-codec 0.4.4 and registry codex32 0.1.0 (crate is 0.10.1); fuzz-smoke.yml:77 builds unlocked; refresh and add a --locked metadata check
- [ms-readme-scope-obsolete] status=open grade=M kind=docs owner=fix-bughunt1119-ms-docs filed=2026-11-24 src=bug-hunt-2026-11-19-M3 repo=mnemonic-secret :: README.md:5,60-70 and crates/ms-codec/README.md:12,42 still say entr-only, shares planned and mnem future; rewrite to current capabilities
- [ms-verify-stdin-alias-slips-guard] status=open grade=M kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M5 repo=mnemonic-secret :: ms verify --in /dev/stdin --phrase - passes the single-stdin guard (verify.rs:75-84) and misreports "word count 0"; add path_is_stdin as derive.rs:452 does
- [ms-mlock-unpin-not-refcounted] status=open grade=M kind=secret owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R1 repo=mnemonic-secret :: unconditional munlock on drop (mlock.rs:85-97) can unpin a page another live pin covers; latent (one caller, derive.rs:518) (2026-11-24: regraded M, converted)
- [ms-codex32-parts-short-data-panic] status=open grade=M kind=input owner=fix-bughunt1119-ms-codex32-ctors filed=2026-11-24 src=bug-hunt-2026-11-19-R2 repo=mnemonic-secret :: Codex32String parts_inner slices unguarded (codex32/mod.rs:255-270) and panics on a long-HRP short-data checksum-valid string (2026-11-24: regraded M, converted)
- [ms-too-many-errors-says-more-than-8] status=open grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R3 repo=mnemonic-secret :: "more than 8 errors" for 5 substitutions (ms-codec error.rs:240, ms-cli error.rs:218); say 4 substitutions, keep bound:8 (2026-11-24: regraded M, converted)
- [ms-cli-mnem-unknown-language-catch-all] status=resolved grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R4 repo=mnemonic-secret :: reserved Mnem language code hit the catch-all (exit 1, then 101 under the constellation codes); typed exit-2 arm added in the exit-code fold (2026-11-24: regraded M, converted)
- [ms-exit-codes-manual-lockstep] status=open grade=M kind=docs owner=toolkit filed=2026-11-26 src=exit-codes-final-review-M-6 repo=mnemonic-toolkit :: 43-ms.md and manual-gui 60-ms still state ms's old exit codes; line list in the full entry
- [ms-closed-stdout-windows-gap] status=open grade=M kind=exit owner=none filed=2026-11-26 src=exit-codes-impl-review-M4 repo=mnemonic-secret :: closed stdout exits 0 with output lost on Windows and unprobed unix (sink.rs closed_fds cfg list)
- [ms-out-same-file-as-input] status=open grade=M kind=data owner=none filed=2026-11-26 src=exit-codes-final-review-table repo=mnemonic-secret :: `ms encode --in F --out F` overwrites F at 0; md and mk refuse with 8
- [ms-codec-corrections-on-decode-failure] status=open grade=N kind=api owner=none filed=2026-11-26 src=exit-codes-impl-review-N2 repo=mnemonic-secret :: `ms repair` re-runs the BCH steps in ms-cli (`cmd/repair.rs` `correct_only`) to show a corrected string that does not decode (exit 22); next ms-codec minor: return the corrections with the post-correction decode error (e.g. `decode_with_correction` -> `Err` carrying `Vec<CorrectionDetail>`, or a `correct(s) -> Result<Vec<CorrectionDetail>>`), then drop `correct_only`. Drift guard until then: `cmd::repair::tests::correct_only_matches_decode_with_correction`
- [ms-repair-accepts-mixed-case-with-typo] status=open grade=N kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R5 repo=mnemonic-secret :: decode_with_correction lowercases before the case check (decode.rs:173-174), so repair accepts mixed case when one typo is also present (2026-11-24: regraded N, converted)
- [ms-combine-accepts-non-ms-hrp] status=open grade=M kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R6 repo=mnemonic-secret :: combine_shares (shares.rs:207-229) has no HRP check; a foreign-HRP set recombines while decode refuses WrongHrp (2026-11-24: regraded M, converted)
- [ms-length-error-lists-entr-set-only] status=open grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R7 repo=mnemonic-secret :: decode length error lists only VALID_STR_LENGTHS (decode.rs:51, ms-cli error.rs:91,114), omitting mnem and preimage lengths; report the union (2026-11-24: regraded M, converted)
- [ms-decode-calls-punctuation-mixed-case] status=open grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R8 repo=mnemonic-secret :: set_check_case (codex32/checksum.rs:166-177) classifies punctuation as upper case, so "?" in a lowercase string reports mixed case; check the alphabet first (2026-11-24: regraded M, converted)
- [ms-inspect-prints-a-preimage-with-no-output-class-advisory] status=open grade=M kind=secret owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R9 repo=mnemonic-secret :: ms inspect prints payload bytes (preimage and BIP-39 entropy) with no output-class advisory (inspect.rs:324,354), while decode.rs:144,270 emits one (2026-11-24: regraded M, scope widened to entropy, converted)
- [ms-repair-exit4-unverified-line-for-hashlock-plate] status=open grade=N kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R10 repo=mnemonic-secret :: repair's exit-4 line (repair.rs:197-200) asks for an address/xpub on a preimage plate; add a preimage-kind line pointing to ms hashlock --in (2026-11-24: regraded N, converted)
- [ms-encode-shares-zero-validate-order] status=open grade=M kind=docs owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R12 repo=mnemonic-secret :: encode_shares rustdoc (shares.rs:88-90) promises encode's exact refusal, but :108 validates first; fix the doc and add a doctest (2026-11-24: regraded M, converted)
- [ms-create-new-partial-file-blocks-retry] status=open grade=M kind=input owner=fix-bughunt1119-ms-out-writes filed=2026-11-24 src=bug-hunt-2026-11-19-R13 refs=ms-split-out-review-minors repo=mnemonic-secret :: write_artifact_create_new (out.rs:61-76) leaves a partial 0600 file on a write_all error and the retry exits 64; unlink what this call created, or publish via a temp file and link
- [ms-decode-repair-advise-combine-for-s-index-share] status=closed@907a327a grade=M kind=ux owner=none filed=2026-11-01 refs=bh-ms-r11 :: ms decode/repair on an s-index share advised ms combine, which refuses it (2026-11-24: fixed by FIX #46 R5).
- [ms-secret-share-read-path] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/FIX_bughunt1119_ms_printed_commands.md refs=bh-ms-r11 :: No ms command reads a threshold 2-9 index-s string, though BIP-93 says its threshold is ignored and BIP-93 recovery (any tool, volvelle) emits exactly that string for an ms split set; the shares still recover via ms combine.
- [ms-r11-text-wording-nits] status=open grade=N kind=docs owner=none filed=2026-11-24 refs=bh-ms-r11 :: Index-s text: "of a K-of-N set" is not implied by BIP-93; "does not take it" vs inspect/manual "refuses it"; JSON row stream unnamed in FIX section 4.
- [ms-out-hard-link-split-undocumented] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s1.md#m1 repo=mnemonic-secret :: ms encode/repair/hashlock --out on a hard-linked FILE replaces that name only (io-lib 0.1.3 rename), so the other name keeps the old artifact; H1 and the CHANGELOG do not say so.
- [ms-out-writes-gate-catalog-row] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s1.md#m2 repo=mnemonic-secret :: No coordinator scripts/catalog/mnemonic-secret.tsv row for scripts/ms-out-writes-fix-gate.sh; only the ms scripts/README.md row exists. Add the tsv row copied from that README row.
- [ms-out-writes-second-look-untested] status=open grade=I kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#i1 repo=mnemonic-secret :: write_failure's "is unchanged."/"Nothing was written." second look survives deletion (plants m02-m04); add the five out.rs unit tests.
- [ms-out-o8-sentence-conditional] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m1 repo=mnemonic-secret :: bh1119_ms_out_writes.rs o8 asserts the "/dev/stdout is unchanged." sentence only if S2 is intact, so an io-lib regression to cutting S2 still passes; assert s2_intact and the sentence unconditionally now 0.1.3 is pinned.
- [ms-out-o6-root-silent-pass] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m2 repo=mnemonic-secret :: o6 returns early (silent PASS) when run as root; print a skip line or report it as ignored so a root CI leg does not count it green.
- [ms-out-r4-same-inode-unplanted] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m3 repo=mnemonic-secret :: R4 partial-file removal has no row that plants a different file at the path (same-inode check, mutant m06 survives); only a unit test could. Optional.
- [ms-vendor-freshness-git-branches-idle] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m4 repo=mnemonic-secret :: vendor-freshness.test.sh now reports 13 passed, 11 skipped (vendor-git-sources.txt is comment-only), so the git-source branches of vendor-freshness.sh are no longer exercised in ms CI. Note only.
- [ms-out-fifo-row-no-timeout] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#n1 repo=mnemonic-secret :: o20 (FIFO) has no timeout: if ms does not open the FIFO, the reader thread and test hang forever.
- [ms-out-fix-o8-row-text-stale] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#n2 repo=mnemonic-secret :: The FIX o8 row text still describes "0.1.2 cuts it"; superseded by 0.1.3.
- [ms-doclint-test-signal-leak] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#m1 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh: SIGTERM/SIGHUP mid-run leave the t1 dir (a bare EXIT trap does not fire on a fatal TERM/HUP); add trap 'exit 143' TERM HUP INT after trap cleanup EXIT.
- [ms-doclint-test-inherited-env-removed] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#m2 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh: an inherited t1/t2 env dir is removed if the script exits between trap cleanup EXIT and the t1= assignment; put t1= t2= on the line before the trap.
- [ms-doclint-test-cleanup-no-force] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#n1 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh cleanup removes the clone without a force flag, which could prompt on 0444 clone files with a tty stdin; unobserved on a pty.
- [ms-printed-fix-gate-mktemp-leak] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md repo=mnemonic-secret :: scripts/ms-printed-commands-fix-gate.sh:27 leaks a mktemp dir (no trap).
- [ms-out-writes-second-look-untested-closed] status=closed@da0609d7 grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-ms42-s2-i1.md refs=ms-out-writes-second-look-untested repo=mnemonic-secret :: ms-out-writes-second-look-untested (grade I, filed open 2026-11-24 in 3334a7f4) was already fixed by da0609d7 in #42 before merge; convert that line to closed@da0609d7 when next touched.
- [ms-codec-correct-checksum-release] status=open grade=L kind=release owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#ms1 repo=mnemonic-secret :: ms-cli's K-of-N share repair (ms#1) calls the new additive `ms_codec::correct_checksum`, which is not in ms-codec 0.10.1 on crates.io while ms-cli pins `ms-codec = "=0.10.1"` (path); publishing ms-cli needs an ms-codec release carrying it and the pin moved (Brian's call).
- [ms-bh1125-toolkit-parity] status=open grade=L kind=cross-repo owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#ms2,ms3 refs=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-fable.md#minor repo=mnemonic-toolkit :: the toolkit shares the passphrase rule (vectors/passphrase_channels.json) and repair text with ms-cli: consider the same control-character passphrase warning (ms#3) and a share-specific note in `mnemonic ms-shares combine` (ms#1); the manual's ms chapter (43-ms.md) should mention the new `ms encode`/`ms split` refusal of a non-English --language with --hex, the `ms combine` default-language annotation and the `ms repair` share path. Fable review M1: three shipped manual lines are now false ("--language ... ignored under --hex"): toolkit docs/manual/src/40-cli-reference/43-ms.md:87 and :255, and docs/manual-gui/src/60-ms/67-split.md:35 (plus mnemonic-gui src/schema/ms.rs:612, see ms-bh1125-gui-split-hex-language); they fail closed (a usage error), and the manual is knowingly behind until the next ms pin bump. Companion entries in mnemonic-toolkit's and mnemonic-gui's FOLLOWUPS are owed.
- [ms-bh1125-gui-split-hex-language] status=open grade=M kind=cross-repo owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m1 repo=mnemonic-gui :: mnemonic-gui src/schema/ms.rs:607-616,990-996 has no conditional hiding --language under --hex for ms split and its help says --language is "ignored under --hex"; a non-English selection plus --hex now exits 64 (fails closed, help text false). Proposed fix (r1): add an `ms_split` conditional in src/form/conditional.rs mirroring `ms_encode`'s (hide --language when --hex is set) and correct the help text.
- [ms-bh1125-spec-hex-language] status=open grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m2 repo=mnemonic-secret :: design/SPEC_ms_cli_v0_1.md:57 still says --language is "ignored under --hex"; ms#2 now refuses a non-English --language with --hex.
- [ms-bh1125-correct-checksum-length] status=open grade=M kind=input owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m4 repo=mnemonic-secret :: ms_codec::correct_checksum (decode.rs:299-350) does not bound string length. Mechanism as corrected by review r2 (design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r2.md#minor, reproduced): an error at an aliased position is refused (chien_search finds two roots, so TooManyErrors), not mis-corrected; the exposure is that on a string of the wrong length correct_checksum can return Ok with genuine short-code corrections, or Ok "clean" when an equal-magnitude error pair 93 apart cancels, for a string that is no valid codex32/ms1. ms repair cannot use it (the share path needs decode's IsShareNotSingleString, which requires a valid length), but ms combine's new note can wrongly send the holder to ms repair, and a library caller that treats Ok as validity is misled. Proposed fix: refuse lengths outside the ms1 set inside correct_checksum. Note (r2): that also changes decode_with_correction, so an over-long string with an aliased error would get UnexpectedStringLength instead of TooManyErrors (ms repair exit 2 "more than 8 errors" today), an error kind the toolkit's RepairError mapping consumes; it needs a toolkit parity check and tests for r2's probes P2b, P2c and P2d. (r1 M3, the release of this API, is already ms-codec-correct-checksum-release.)
- [ms-bh1125-review-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#nits refs=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-fable.md#nit repo=mnemonic-secret :: (1) ms repair --help omits the share path; (2) the ms#2 refusal's printed remedy drops --json and --group-size (corrected by the Fable review N3: --out is kept, e.g. `ms encode --out='e.out' --phrase - --language japanese`); (3) the corrected share is briefly in an unscrubbed buffer (repair.rs:170, matches existing posture); (4) the ms#3 warning says "--passphrase from stdin" for --passphrase-stdin (side note, out of scope: `char::is_control` misses U+200B, U+00A0 and U+2028, so those still draw no warning); (5) no regression test for a damaged index-s share; (6) repair JSON cannot tell a corrected share from a corrected single card (schema shared with the toolkit).
- [ms-bh1125-review-r2-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r2.md#nit repo=mnemonic-secret :: (1) `ms-codec-correct-checksum-release` carries grade=L (outside the I/M/N scale) and does not cite review r1, which folded r1 M3 into it; add the r1 src; (2) `ms-bh1125-gui-split-hex-language` has no companion line in mnemonic-gui's FOLLOWUPS.md (its `bh1125-gui-review-r1-residue` section), against the mirrored-companion convention; (3) the new share path in ms repair (repair.rs:161-175) inherits `ms-repair-accepts-mixed-case-with-typo`: a mixed-case damaged share is repaired (exit 4) while the same undamaged share is refused as mixed case; when that is fixed, put the case check in correct_checksum so the share path and the combine note are covered.
- [ms-bh1125-review-fable-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-fable.md#nit repo=mnemonic-secret :: (N1) `ms combine`'s note (combine.rs:238) says "share I of N is not an ms1 share string" for a share with one character outside the codex32 alphabet (b, i, o, 1); for Error::Codex32(InvalidChar) say it holds a character not in the codex32 alphabet that `ms repair` cannot correct, keeping the current text for WrongHrp; (N2) no regression rows in tests/bh1125_share_repair.rs for header damage on a share (threshold 2 to 0, index to s), which work by probe through decode_with_correction and the `index != 's'` guard (repair.rs:162); add two rows.
- [ms-seed-xprv-payload-framing-plan] status=open grade=M kind=ux owner=none filed=2026-11-28 src=ms#52 :: Plan framing for the seed (64 B) and xprv (78 B) payloads (Brian 2026-11-28: keep, do not retire; warn and never exit 0 until they work); toolkit @N.xprv slot depends on it.
- [ms-cli-spec-exit3-stale] status=open grade=M kind=docs owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m1 :: design/SPEC_ms_cli_v0_1.md:208 and :466 still specify verify's stdout `OK: valid future format` for a reserved tag; ms#52 removed it.
- [ms-repair-reserved-tag-hides-correction] status=open grade=M kind=ux owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m4 :: ms repair on a reserved-tag card with a correctable error corrects it, then exits 3 without saying an error was corrected.
- [ms-inspect-reserved-tag-exit0] status=open grade=M kind=ux owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m5 :: ms inspect exits 0 with FAIL on a reserved-tag card; confirm Brian ruling 8 (never exit 0) does not reach inspect.
- [ms-verify-future-format-dead-ok0] status=open grade=N kind=tooling owner=none filed=2026-11-29 src=rv-ms52-s1-1129#n1 :: verify.rs reserved-tag arm keeps an unreachable `return Ok(0)`; return Err(FutureFormat) directly and drop emit_future_format.
- [ms-argv-guard-accept-warn] status=open grade=M kind=ux owner=after-w3 filed=2026-11-29 src=design/SPEC_repair_move.md#32 refs=toolkit-argv-guard-accept-warn repo=mnemonic-secret :: ms's argv guard changes from refusing (8) a secret ms1 share on argv to accept + warn per Brian 2026-11-29 (Batch 5b): used as given, normal output and exit code, stderr warning that never echoes it plus the purge block; in lockstep with the toolkit (SPEC_repair_move section 3.2 item 4).
- [ms-verify-comment-nothing-checked] status=open grade=M kind=docs owner=none filed=2026-11-29 src=re-rv-ms52-s1-1129 :: crates/ms-cli/src/cmd/verify.rs:113 comment still says "nothing was checked"; reword to "only the checksum was checked" (or drop with the literal `return Ok(0)`, rv-ms52-s1 N1).
- [ms-hide-repair-subcommand] status=open grade=M kind=ux owner=repair-move filed=2026-11-30 src=coordinator/agent-reports/unfinished-sweep-1201.md#a16 refs=repair-move repo=ms :: Hide ms repair (ms-cli/src/main.rs:166-182 still shows Repair) now that repair moves to mnemonic repair. Held by the no-crates.io rule: ms-codec-v0.10.2 is tagged but not published. Only the broad repair-move slug covers it.
- [ms-46-secmn-batch-draft] status=open grade=M kind=tooling owner=after-w4 filed=2026-11-30 src=coordinator/agent-reports/unfinished-sweep-1201.md#a25 repo=ms :: ms #46 (Secret M/N batch ms-2, branch fix/secmn-ms-2-1125) is a stale open draft since 2026-11-25; #45 is merged. Only continuity mentions it. Rebase and land it, or close it with a recorded reason.
- [ms-out-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=ms :: macOS: crates/ms-cli/src/out.rs:86 same_file(Endpoint::Path(path), [Stdout]) stats the --out path, so a stream-alias --out never matches stdout there; untested; fixed by io-lib-stdio-alias-identity.
- [ms-flaky-share-plate-test] status=open grade=M kind=test owner=alpha-residue filed=2026-12-01 src=crates/ms-cli/tests/exit_codes_constellation.rs:409 repo=ms :: repair_of_a_share_plate_is_0_or_20 asserts !share.starts_with("ms12s") on a share whose id char is random, so it fails about 1 run in 32; it stopped the ms-r4c release (ci/staging run 46442586967, aarch64 musl); make the share deterministic or drop the prefix assertion. (reports: release-ms-r4c-1130.md)
- [ms-readme-status-line-stale] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=README.md:5 repo=ms :: the Status line still reads "ms-codec 0.10.1 / ms-cli 0.21.0" though ms-codec 0.10.2 and ms-cli 0.22.0 are out (rv-prep-ms-r4 Minor); bump it in each release-prep PR. (reports: prep-ms-r4-1130.md, rv-prep-ms-r4-1130.md)
- [ms-fuzz-lock-codec-version-drift] status=open grade=N kind=tooling owner=alpha-residue filed=2026-12-01 src=fuzz/Cargo.lock:133 repo=ms :: the tracked fuzz/Cargo.lock keeps ms-codec at 0.10.1 and drifts on every release, and the gate's fuzz-build then dirties the tree; bump it in the prep PR or stop tracking the version. (reports: prep-ms-r4-1130.md, rv-prep-ms-r4-1130.md)
- [ms-io-lib-pin-behind] status=open grade=N kind=supply owner=alpha-residue filed=2026-12-01 src=crates/ms-cli/Cargo.toml:29 repo=ms :: mnemonic-io-lib is pinned at "0.1.3" (comment :21-22: published from mnemonic-engrave 12adba30) while mnemonic-engrave has released 0.1.4 with stdio_alias_of still private; decide whether to move to 0.1.4 or record why 0.1.3 stays (sibling-ref scan of io-lib v0.1.3). (reports: release-ms-r4c-1130.md)
- [ms-claude-md-codex32-contact-surface-stale] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-ms-1201.md#m1 :: CLAUDE.md:60 still says the vendored codex32 contact surface "is concentrated in crates/ms-codec/src/envelope.rs", but crate::codex32:: is also used in decode.rs, error.rs, inspect.rs and shares.rs (e.g. shares.rs:233, error.rs:303); say "mostly envelope.rs (also decode.rs, error.rs, inspect.rs, shares.rs use crate::codex32::)" or drop "concentrated".
- [ms-mlock-unpin-not-refcounted] status=open grade=M kind=secret owner=ms-mlock-release-window filed=2026-11-24 src=bug-hunt-2026-11-19-R1 repo=mnemonic-secret :: unconditional munlock on drop (2026-12-01: fix ba9acdf split from ms#46 into ms#59; lands with an ms-cli tag and a tk mlock.rs mirror + install.sh:58 pin bump in one commit; architect-ms46-1201 B)
- [ms-decode-combine-out] status=open grade=M kind=secret owner=secmn-ms-batch8 filed=2026-12-01 repo=mnemonic-secret :: ms decode/combine gain --out FILE (0600, one secret line, in=out and stdout-alias refused exit 8); texts and RED rows in architect-ms46-1201 A2; lockstep tk 43-ms.md and mnemonic-gui src/schema/ms.rs
- [ms-out-same-file-as-input] status=open grade=M kind=input owner=none filed=2026-11-26 src=exit-codes-final-review-table repo=mnemonic-secret :: encode/repair/split/hashlock --out F with --in F (2026-12-01: kind data is not a valid kind, now input; decode/combine covered by ms-decode-combine-out; reuse out::refuse_out_names_input)
- [ms-echo-warn-site-untested] status=open grade=M kind=test owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: no test shows the echo-shown warning reaches stderr at read_in_file, read_stdin or read_phrase_stdin; a site routed to io::sink() (parse.rs:198, parse.rs:141, hashlock_phrase.rs:113) passes all 20 echo rows; fix: split each site writer into a _to(err) form and unit-test with a pipe fd
- [ms-echo-warn-nonunix-every-read] status=open grade=N kind=ux owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: on non-unix new_on returns (guard,false) so the echo warning prints on every tty read; accurate there, no action unless it proves noisy
- [ms-zf-musl-install-unchecked] status=open grade=M kind=test owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms60-1202.md#m1 repo=ms :: since ms#60 zf_main_installs_zero_free runs on glibc only, so on musl no test checks that ZeroFree is the installed #[global_allocator] (zero_free.rs tests check the wrapper, not main.rs:213); a musl-safe check would read a still-mapped freed block or assert the allocator type
- [ms-in-console-nonunix-no-echo-notice] status=open grade=N kind=secret owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms61-s1-1202.md#m2 repo=mnemonic-secret :: on non-unix (the Windows binary) read_in_file's echo guard is cfg(unix) (parse.rs:137), so `--in CONIN$` reads a typed secret with echo on and prints neither the echo-shown warning nor any notice; the stdin sites do warn; fix: on non-unix call echo_off_or_warn when the opened file is_terminal, or document the gap
- [ms-release-tag-version-unchecked] status=open grade=N kind=tooling owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms61-s1-1202.md#n1 repo=mnemonic-secret :: release.yml derives VER from the tag (`${TAG##*-v}`) and smoke-runs `ms --version` without comparing them, so an ms-cli-vX tag on a commit whose crates/ms-cli/Cargo.toml says another version ships archives named X holding a binary that prints the other; fix: in the smoke step, `[ "$("$BIN" --version)" = "ms ${GITHUB_REF_NAME##*-v}" ]` on tag runs
- [ms-test-share-plate-id-prefix-flake] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/fix-nightly-mnemonic-secret-1204.md repo=mnemonic-secret :: crates/ms-cli/tests/exit_codes_constellation.rs:409 asserts !share.starts_with("ms12s") on encode_shares' random 4-char id (meant: the share index, byte 8), so ~1 run in 32 is a false red (gh run 47369692063 id "sm29"); fix: assert share.as_bytes()[8] != b's'
- [ms-bughunt-ms02-linux-only] status=open grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/review-ms62-1204.md repo=mnemonic-secret :: ms#62 gates bughunt_ms_02_mlock_unpin_not_refcounted to Linux (reads /proc/self/smaps); macOS and FreeBSD keep only the lib mlock::tests refcount check, no integration-level one
[cc1205-ms4-index-s-import] status=parked grade=N kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md repo=ms :: no direct import of a recovered index-S codeword (SPEC_ms_v0_2_kofn.md:67,71 as specified); Brian's product call, recommendation park: ms combine of K shares re-derives the secret and a second entry point widens the secret surface; options: ms decode accepts index S (changes C1/I1) or a toolkit import verb.
[cc1205-ms4-verify-says-entr] status=open grade=N kind=ux owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md repo=ms :: bare ms verify of a Mnem card prints "valid v0.1 entr"; print mnem (verify.rs; scratch ms-all-fix.diff); with verify's move to the toolkit.
[cc1205-ms4-split-rng-panic] status=open grade=M kind=input owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md repo=ms :: UNRESOLVED: getrandom::fill(..).expect(..) at ms-codec shares.rs:140,155 panics instead of returning an error; no seam forces getrandom to fail; add an injectable randomness source, then a RED row.
[cc1205-ms4-parts-debug-prints-data] status=open grade=M kind=secret owner=none filed=2026-12-05 src=coordinator/agent-reports/grade-codex-constellation-1205.md refs=codex32-error-enum-redacting-debug-defense-in-depth repo=ms :: derived Debug on codex32 Parts (codex32/mod.rs:469) and the public payload types print the secret's data characters; redacting Debug impls (RED test item8 in the ms triage).
- [ms-quoted-phrase-nfc-row-no-japanese] status=open grade=M kind=test owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-10-1207.md#m1 repo=ms :: secmn_ms_unquoted_phrase_window_nfc_input covers Korean, Spanish and French but not Japanese (NFKD dakuten list, also affected before the fix); add bip39::Language::Japanese to the loop.
- [ms-unquoted-phrase-after-secret-flag-echo] status=open grade=M kind=secret owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-9-1206.md#m-1 repo=ms :: ms encode --allow-argv-secret --phrase w1..w12 exits 64 with clap echoing word 2: the run after a secret flag's value is not collapsed (substitute_with, argv_guard.rs:906-916); count the flag value as part of the run.
- [ms-invalidchar-debug-carries-char] status=open grade=N kind=secret owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-9-1206.md#n-1 repo=ms :: Debug of InvalidChar/InvalidCase still carries one input character (as the derive did; out of R1's string scope).
- [codex32-error-enum-redacting-debug-defense-in-depth] status=closed@ae2c933 grade=N kind=secret owner=none filed=2026-06-23 src=design/FOLLOWUPS.md repo=ms :: vendored codex32::Error redacting Debug (2026-12-07: fixed by ms#64, merge ae2c93316: hand-rolled Debug renders the String fields as [REDACTED; N chars]).
- [ms-fuzz-lock-stale-under-fuzz-build] status=open grade=N kind=tooling owner=none filed=2026-12-07 src=coordinator/reports/serde-json-bumps-b-1207.md :: fuzz/Cargo.lock on origin/master (443a5a2) has ms-codec 0.10.2 while crates/ms-codec/Cargo.toml is 0.10.3, so the gate's fuzz-build edits the tracked lock (1 line) after the commit; regenerate and commit it (recon-mscodec-pin-bumps-1207.md leaves it alone per spec)
- [ms-hashlock-write-failure-pin-root] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-ms69-1208.md repo=ms :: argv_ms1_hashlock_out_value_named_write_failure relies on a 0500 directory refusing the write; as root the write succeeds and the test fails; skip when geteuid()==0 or note it in the test comment.
- [ms-clapecho-dash-verb-tip] status=open grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#M1 repo=ms :: `ms -` and an ms1 token typed as the verb (guard substitutes `-`) print clap's tip `a similar subcommand exists: 'gui-schema'`, a similarity artefact of `-`, pinned by ms_argv_accept_warn::argv_ms1_no_verb_not_taken; drop suggestions when the rejected subcommand is `-`.
- [ms-clapecho-spec-no-error-overclaim] status=open grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#M2 repo=ms :: SPEC_ms_cli_v0_1.md:588 (after FIX_ms_argv_echo_class) says no error prints a path or any argument's text, but the --in hex note's command keeps the --in and --out paths and parsed numbers are shown (`invalid share count n=77`); name both carve-outs.
- [ms-clapecho-declared-flag-form-undocumented] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#N1 repo=ms :: FIX_ms_argv_echo_class §2 and MSE-W1 omit the kept form `error: unexpected argument '--out' found` (a flag declared by another verb; no position), printed by `ms derive --out=x`.
- [ms-clapecho-test-names-say-path] status=open grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: after the argv echo fix (FIX_ms_argv_echo_class) three ms-cli test names still say a path is shown or a text is unchanged (in_flag_six_verbs::a_missing_in_file_names_the_path_and_does_not_fall_back_to_stdin, secmn_ms_stops_1206::r8_5_override_ordinary_in_path_shown, split_out_refuses_existing::hashlock_random_refusal_text_is_unchanged) while their bodies pin the flag name; rename when next touched.
- [ms-kofn-spec-split-out-exit] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: design/SPEC_ms_v0_2_kofn.md:85 says an existing `ms split --out FILE` is refused "with exit 64"; split_out_refuses_existing::json_mode_refusal_is_the_refused_envelope pins exit 8 (REFUSED); the spec sentence is stale.
- [ms-both-source-unreachable] status=open grade=M kind=test owner=none filed=2026-12-08 src=agent-reports/review-build-ms70-s2.md#m1 repo=ms :: parse.rs:91 and combine.rs:85 flag_path sites are unreachable behind clap's conflict; no test can pin them.
- [ms-share-plate-test-id-flake] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/handoffs/coordinator-continuity.md repo=ms :: crates/ms-cli/tests/exit_codes_constellation.rs:409 asserts `!share.starts_with("ms12s")` to mean "not the secret share", but char 5 is the first char of the random 4-char id, so the test fails ~1 run in 32 (master run 48020490758, aarch64 musl, 2026-12-08); check the share index (char 9: `share.as_bytes()[8] != b's'`) or derive shares with a fixed id.
- [ms-in-dash-stdin] status=closed@397adbe grade=M kind=ux owner=none filed=2026-12-08 src=design/FIX_in_dash_stdin.md :: ms --in - opened a file named -; now stdin on all nine verbs (§6j J1).
- [gui-ms-in-dash-help-mirror] status=open grade=M kind=docs owner=none filed=2026-12-08 src=agent-reports/review-build-in-dash-stdin-ms-1208.md repo=gui :: ms#71 makes `ms <verb> --in -` read stdin and adds "`-` reads stdin; a file named `-` is `./-`." to nine ms-cli `--in` helps; at the ms pin move that carries it, append "`-` reads stdin; a file named `-` is `./-`." to the `--in` help strings at src/schema/ms.rs:77, 187, 244, 305, 464, 519, 647, 707 (the combine one at 707 reads "Read the shares from FILE, one per line"); no test compares help text, so nothing fails if skipped.
- [ms-in-dash-source-both-arm-untested] status=open grade=N kind=test owner=none filed=2026-12-08 src=agent-reports/review-build-in-dash-stdin-ms-1208.md repo=ms :: Source::new's `(Some(arg), Some("-"))` arm and combine's `args.is_empty()` guard survive deletion (unreachable behind clap and hashlock's count); add a parse.rs unit test or accept as defensive.
- [ms-in-dash-long-help-private-channel-wording] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-ms-1208.md repo=ms :: The long help of decode, inspect, verify, derive and repair still says "The private channel that frees stdin ..." under a first line that now says `--in -` reads stdin (not wrong, the next sentence explains); word it in the later J2 pass.
- [ms-bom-refused] status=closed@a620e156 grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: one leading UTF-8 BOM is removed from ms1, phrase, hex and share inputs (§6j J4) (2026-12-09: fixed).
- [ms-decode-joined-lines-message] status=closed@a620e156 grade=N kind=ux owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: stdin with several lines says they were joined (§6j J4) (2026-12-09: fixed).
- [ms-out-dash-is-file] status=closed@a620e156 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=mnemonic-secret :: ms --out - is stdout (§6j J6); the constellation item stays open for md, mk, mt, me.
- [ms-out-replace-notice] status=closed@a620e156 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=mnemonic-secret :: ms prints ms: replaced <path> (§6j J8); the constellation item stays open for the other tools.
- [ms-silent-tty-wait] status=closed@a620e156 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=mnemonic-secret :: ms stdin reads at a terminal print the §6j J3 hint; the constellation item stays open for mk, md, mt, me.
- [ms-leading-dash-remedy] status=closed@a620e156 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=ms-mk-leading-dash-no-remedy repo=mnemonic-secret :: ms clap leading-dash errors carry the §6j J10 remedy; the mk half stays open.
- [ms-split-spec-exit-stale] status=open grade=N kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: design/SPEC_ms_v0_2_kofn.md:85 says an existing split --out is refused with exit 64; the code and SPEC_ms_cli_v0_1 §6 say 8.
- [ms-fixdoc-r36-d8-conflict] status=closed@a620e156 grade=N kind=docs owner=none filed=2026-12-09 src=agent-reports/build-stdio-contract-ms-1209.md repo=mnemonic-secret :: FIX_stdio_contract R36 pins "invalid character" for two BOMs but D8 strips one first, so the text is "string length 53" (ruled 2026-12-09: the doc pins the post-D8 text).
- [ms-second-bom-message-names-length] status=open grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: with two leading BOMs, ms decode reports "string length 53 not in v0.1 set", which names a length, not the BOM (R36).
- [ms-stdio-leading-dash-value-required] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m1 repo=mnemonic-secret :: a leading-dash value whose next letter is a declared short flag (--in -h.txt, split --out -n.txt) gets "a value is required" with no J10 remedy.
- [ms-stdio-hashlock-out-help-grammar] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m2 repo=mnemonic-secret :: FIX_stdio_contract §3.2 hashlock --out help says stdout must not be the --in file; it is --out that must not be.
- [ms-stdio-exit-status-help-lines] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m3 repo=mnemonic-secret :: encode/split/repair/hashlock Exit status help lines do not name the new exit-8 cause (--out is the --in file).
- [ms-stdio-split-in-dash-rows] status=open grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m4 repo=mnemonic-secret :: no row pins the J3 hint on split or the phrase label/thing for --in - on encode and split.
- [ms-stdio-followups-order] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m5 repo=mnemonic-secret :: FIX_stdio_contract §8 closes and refs ids that are only architect §E proposals; push order can leave fixed items open.
- [ms-stdio-manual-line-ref] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n1 repo=mnemonic-secret :: FIX_stdio_contract §7 cites 43-ms.md line 40 for the echo paragraph; it is line 42 at ff9eda0f.
- [ms-stdio-changelog-remedy-scope] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n2 repo=mnemonic-secret :: CHANGELOG says the leading-dash remedy follows --in/--out only; D11 gives it after any value option.
- [ms-stdio-control-char-def] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n3 repo=mnemonic-secret :: D7 "control character" is undefined; me shell_word uses is_ascii_control.
- [ms-stdio-numeric-dash-tip] status=open grade=N kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n4 repo=mnemonic-secret :: the D11 tip on a numeric option (-k=VALUE) always leads to a range error.
- [ms-stdio-hashlock-module-comment] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n5 repo=mnemonic-secret :: hashlock.rs:15 module comment keeps the pre-D3 "--json is stdout" wording.
- [ms-stdio-bom-strip-copy] status=open grade=M kind=secret owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#s1 repo=mnemonic-secret :: D8 must strip the BOM in place on the Zeroizing buffer, not through a new String.
- [ms-stdio-coordinator-side-word] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md repo=mnemonic-secret :: design/FIX_stdio_contract.md §5 still says "coordinator-side"; drop the word
- [ms-out-same-file-as-input] status=closed@a620e156 grade=M kind=input owner=none filed=2026-11-26 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: --in F --out F refused with exit 8 on encode, split, repair, hashlock (§6j J8) (2026-12-09: fixed).
- [ms-seed-read-hidden] status=closed@6791128d grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_seed_visible.md repo=mnemonic-secret :: ms turned echo off for seed reads at a terminal (stdin records, --in <tty>, the hashlock phrase); Brian 2026-12-09 wants a typed seed visible; echo is left as it is and the hint drops (typing is hidden) (2026-12-09: fixed).
- [ms-read-stdin-echo-guard-unreachable] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_seed_visible.md refs=ms-echo-warn-site-untested repo=mnemonic-secret :: parse::read_stdin turns echo off only when stdin is a terminal, but its one caller (passphrase_input.rs:475, the passphrase path) calls it only when stdin is not one; after FIX_seed_visible no production path prints ECHO_SHOWN_WARNING; remove the guard or keep it as defence (passphrase unit decides).
- [ms-seedvis-moot-records] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M1 repo=mnemonic-secret :: FIX_seed_visible records omit hashlock-echo-bool-ignored, ms-changelog-restore-wording and the hashlock-phrase-stdin-echoes block (mooted or reversed by Q1); in-dev-tty-echoes old block is Nit but the new line says M
- [ms-seedvis-closure-src-carry] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M2 repo=mnemonic-secret :: FIX_seed_visible section 8 closure lines rewrite src= instead of carrying the filing src over
- [ms-seedvis-d3-no-row] status=open grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M3 repo=mnemonic-secret :: FIX_seed_visible section 2 says every point is in a RED row; D3 (non-unix warning) has none
- [ms-seedvis-cfg-unix-wording] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N1 repo=mnemonic-secret :: FIX_seed_visible section 6 asks for a file-level cfg(unix) with two exceptions; use per-test cfg
- [ms-seedvis-write-import] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N2 repo=mnemonic-secret :: FIX_seed_visible section 3.1 record_hint needs Write imported in parse.rs
- [ms-seedvis-repair-typed-row] status=open grade=N kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N3 repo=mnemonic-secret :: no typed-seed V row for repair --ms1 - (same read path as V1; H5 covers the hint)
- [ms-hint-in-file-with-dash-arg] status=open grade=M kind=ux owner=none filed=2026-12-09 src=agent-reports/review-ms73-s2-1209.md repo=mnemonic-secret :: the stdin hint "(Or give it with --in FILE.)" for repair --ms1 - and encode --phrase - reads as "add --in FILE", but --in conflicts with --ms1/--phrase; the - argument must be dropped (ran: clap refuses). Hint text from ms#72, kept by FIX_seed_visible D2.
- [ms-old-fix-docs-echo-off-stale] status=open grade=N kind=docs owner=none filed=2026-12-09 src=agent-reports/review-ms73-s2-1209.md repo=mnemonic-secret :: design/FIX_in_dash_stdin.md and FIX_ms_hashlock_phrase_dash.md describe echo-off for seed reads, superseded by FIX_seed_visible; add a one-line superseded note.
- [ms-in-console-nonunix-no-echo-notice] status=wontfix@brian-2026-12-09-seed-visible grade=N kind=secret owner=none filed=2026-12-02 src=design/FIX_seed_visible.md repo=mnemonic-secret :: --in CONIN$ showing a typed seed with no notice is the wanted behaviour under the 2026-12-09 ruling (2026-12-09: withdrawn by ruling).
- [ms-echo-warn-nonunix-every-read] status=closed@6791128d grade=N kind=ux owner=none filed=2026-12-01 src=design/FIX_seed_visible.md repo=mnemonic-secret :: no seed read turns echo off, so the non-unix build no longer warns before them; the passphrase prompt keeps its own (input will be visible) (2026-12-09: fixed by FIX_seed_visible D3).
- [ms-echo-warn-site-untested] status=closed@6791128d grade=M kind=test owner=none filed=2026-12-01 src=design/FIX_seed_visible.md repo=mnemonic-secret :: the read_in_file and read_phrase_stdin warn sites are removed by FIX_seed_visible; read_stdin's is tracked by ms-read-stdin-echo-guard-unreachable (2026-12-09: moot).
- [ms-run-rows-fd0] status=open grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: ms design/FIX_stdio_contract.run-rows.sh reads its rows on fd 0; in one me run with pty rows two rows went missing; the me copy reads on fd 3 and gives every row stdin /dev/null.
- [ms-docs-claude-release-process-unverified] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-ms-1212.md#m1 repo=ms :: CLAUDE.md:67 "Wire format SHA is pinned at v0.1.0 release per design/RELEASE_PROCESS.md" sits in a docs-refresh changed file and was not verified (the file exists); check the claim against RELEASE_PROCESS.md.
- [ms-docs-claude-migration-contract-wording] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-ms-1212.md#n1 repo=ms :: CLAUDE.md:25 still says SPEC covers the "v0.1 -> v0.2 migration contract"; true of the SPEC file name and scope, but reword if the SPEC scope has moved on.
- [ms-docs-claude-release-process-unverified] status=closed@d201319b grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-ms-1212.md#m1 repo=ms :: CLAUDE.md:67 "Wire format SHA is pinned at v0.1.0 release per design/RELEASE_PROCESS.md" sits in a docs-refresh changed file and was not verified (the file exists); check the claim against RELEASE_PROCESS.md. (2026-12-12: fixed in the merged docs followups PR, merge d201319b)
- [ms-docs-claude-migration-contract-wording] status=wontfix@coordinator/agent-reports/docs-followups-ms-1212.md grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-ms-1212.md#n1 repo=ms :: CLAUDE.md:25 still says SPEC covers the "v0.1 -> v0.2 migration contract"; true of the SPEC file name and scope, but reword if the SPEC scope has moved on. (2026-12-12: not a defect per the builder report)
- [ms77-r1-s1-m6-file-safety-rows] status=open grade=M kind=test owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#m-6 repo=mnemonic-secret :: SPEC_daybreak_ms1 TRACE lacks rows for the dangling-symlink refusal, --replace through a symlink on decode/combine/hashlock, hashlock --replace success and the decode/combine late create_new refusal.
- [ms77-r1-s1-m7-add-json-with-out-dash] status=open grade=M kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#m-7 repo=mnemonic-secret :: hashlock --emit-record --no-engraving-card refusal advises "Add --json"; with --out - on the line that gives J6's exit 64.
- [ms77-r1-s1-n1-hardlink-old-secret] status=open grade=N kind=secret owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-1 repo=mnemonic-secret :: --replace help "the old contents are gone" is false for a hard-linked FILE; the old secret survives, unwiped, under the other link.
- [ms77-r1-s1-n4-advisory-session-scope] status=open grade=N kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-4 repo=mnemonic-secret :: DP1 advisory umask/noclobber persists in the interactive shell; a subshell form would scope it (WORDING_REVIEW W1).
- [ms77-r1-s1-n5-out-help-drops-facts] status=open grade=N kind=docs owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-5 repo=mnemonic-secret :: New encode and repair --out help drops the base --in same-file refusal and, for repair, the stdout refusal.
- [ms77-r1-s1-n6-fish-noclobber] status=open grade=N kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/architect-ms77-r1-1213.md repo=mnemonic-secret :: DP1 advisory 'set -o noclobber' is a bash/sh/zsh form; fish has no noclobber (recorded Nit, brief settled).
- [tk-repair-ms1-out-stdout-secret] status=open grade=I kind=secret owner=daybreak-tk-r filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s2-1213.md#s2-i5 repo=mnemonic-toolkit :: mnemonic repair --ms1 --out FILE still prints the report and corrected ms1 on stdout (and corrected_chunks under --json); tk-R takes the ms-1 DP2/DP3 shapes and runs cli_repair_parity with ms-cli 0.25.0.
- [ms05-consumer-unwiped-window] status=open grade=M kind=secret owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/architect-ms77-r1-1213.md refs=tk-repair-ms1-out-stdout-secret repo=mnemonic-secret :: Until tk-R, me-R and mr-R repin to ms-codec 0.11.0, Payload values those consumers hold are not wiped on drop; only bytes taken into Zeroizing are. Closes at the last repin.
- [tk-manual-ms1-x-is-a-character] status=open grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-ms1-walk-1214.md#ms1-w5 repo=mnemonic-toolkit :: docs/manual/src/30-workflows/31-singlesig-steel.md Step 5 gains, after "re-derive it from the seed and re-stamp.": "Never strike out a wrong character with an X: x is an ms1 character, so an X reads as an extra character. Stamp a new plate, or cover the wrong character with a mark that is no letter or digit and stamp the right one beside it; then type the plate into ms verify - to check it."
- [gui-ms-advisory-piped-text] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-ms1-walk-1214.md#ms1-w3 repo=mnemonic-gui :: the GUI runs ms and mnemonic with stdout piped, so it shows the piped private-key advisory ("encrypt it (e.g. '| age -e ...')"), shell advice a GUI holder cannot follow; the GUI could show its own note beside secret output (Save to an --out file, clear the window) and hide that line.
- [ms-stdin-same-file-out-asymmetry] status=open grade=N kind=input owner=none filed=2026-12-13 src=coordinator/agent-reports/architect-daybreak-ms1-stops-1213.md refs=ms-out-same-file-as-input repo=mnemonic-secret :: encode, split, repair and hashlock never compare stdin with --out (FIX_stdio_contract J8 D6, pin R16: `ms encode --in - --replace --out p.txt < p.txt` replaces p.txt) while decode and combine refuse it (A2, Daybreak DP5); give all six --out verbs one rule.
- [tk-manual-gui-daybreak-advisory-pin-move] status=open grade=N kind=docs owner=daybreak-gui-r filed=2026-12-13 src=coordinator/agent-reports/architect-tk1-stops-1213.md#r8 repo=mnemonic-toolkit :: manual-gui 32:199 and 4b:201 quote the pre-Daybreak advisory, and 4f/4g lack the passphrase note, until manual-gui pins a toolkit tag carrying tk-1; take architect R5/R6 texts and re-capture 42/44/46/49/4b with that pin
- [ms1-w4-share-and-prefix-text-decided] status=owed-to-build grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-daybreak-ms1-spec-r3-1214.md#i1 repo=mnemonic-secret :: SPEC_daybreak_ms1.md 1.15 sentence "A share, and a single whose extra or missing character is the 10th or 11th, keep the text above" contradicts the list rule (a share's list is the ten lengths, so a 49-character share gets the W4 text); the build follows the review's fix text (a string keeps the 1.15 text only when its length is in the list it reads) and adds a RED row for a 49-character share (W4 text, ten lengths) and a 51-character share (1.15 text).
- [ms-combine-note-nocardlength] status=owed-to-build grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-daybreak-ms1-spec-r3-1214.md#i2 repo=mnemonic-secret :: ms-codec NoCardLength replaces TooManyErrors in correct_checksum, so combine's note_failing_checksums (src/cmd/combine.rs:243) falls to its catch-all and prints "is not an ms1 share string" for a share with a character missing; add the NoCardLength arm to the TooManyErrors note and a RED row (T74 in the review's fix text) in the combine tests.
- [ms1-p5-exclusive-write-exists] status=closed@76d9210 grade=I kind=test owner=ms-1-build filed=2026-12-14 src=design/PLAN_daybreak_ms1.md:233 repo=ms :: RED row P5-14 (T58 exclusive_write_refuses_a_file_that_appeared_after_the_check): out::write_artifact_create_new (out.rs:122) exists at base; GREEN adds a fourth parameter offers_replace: bool (split and hashlock --random pass false); RED is a FAIL on the BRIAN-1 refusal text, not E0425.
- [ms1-p8-readme-version-lines] status=closed@e959a69 grade=I kind=docs owner=ms-1-build filed=2026-12-14 src=design/PLAN_daybreak_ms1.md:332 repo=ms :: COMMAND rows P8-04 and P8-05: P8 GREEN sets README.md line 5 status line (ms-codec 0.11.0 / ms-cli 0.25.0) and crates/ms-cli/README.md:10 install tag (ms-cli-v0.25.0).
- [ms1-plan-cov-n3] status=closed@e959a69 grade=N kind=docs owner=ms-1-build filed=2026-12-14 src=coordinator/agent-reports/review-plan-daybreak-ms1-r3-1214.md repo=ms :: design/PLAN_daybreak_ms1-coverage.tsv maps spec section 3 row 11 (panics, inspect and split) only to P2-10 (the inspect half is P2-04), and spec line 144 ("An existing FILE follows BRIAN-1 below ... replaces A2's R3a overwrite") has no quote row of its own.
- [ms1-p6-22a-hashlock-order-leg] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m1 repo=ms :: Plan P6-22 clause (a) cannot fail (no --out); replace it with `ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --kind sha256 --out f < pp.txt > f` exit 64 DP2 text (usage before alias, mutant gives 8).
- [ms-codec-0-11-changelog-gaps] status=open grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m2 repo=ms :: CHANGELOG ms-codec 0.11.0 omits NoCardLength (MS1-W4), the TooManyErrors Display change (MS-15), the codec mixed-case refusal (MS-14) and encode_shares RandomnessUnavailable (MS-18); ms-cli 0.25.0 omits the JSON error kind NoCardLength.
- [ms-split-advisory-rerun-new-set] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m3 repo=ms :: Split's <P>/<T> "rerun with --out FILE" draws a new share set; the text does not say to discard the first set, so mixed half-sets can strand a recovery (WORDING_REVIEW W1).
- [ms1-plan-p8-05-line-7] status=open grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n1 repo=ms :: Plan P8-05 After-GREEN cell and GREEN sentence say README line 5; after MS-11 it is line 7 (`7:Status: ms-codec 0.11.0 / ms-cli 0.25.0.`).
- [ms-advisory-t-on-out-dev-stdout] status=open grade=N kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n2 repo=ms :: `<T>` says "rerun with --out FILE" to a holder who already passed --out /dev/stdout (spec-ruled; WORDING_REVIEW W1 candidate).
- [ms-replace-help-hardlink] status=open grade=N kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n3 repo=ms :: --replace help says "the old contents are gone"; a hard-linked FILE keeps the old secret under its other name, and rename never wipes blocks.
- [ms78-s2-m1-early-refusal-repair-hashlock] status=closed@60775f8 grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m1 repo=mnemonic-secret :: Early existing --out refusal in repair and hashlock is untested with a bad input (plants C-repair-exist, C-hashlock-exist); patch test existing_out_is_refused_before_repair_and_hashlock_read_their_input.
- [ms78-s2-m2-id-draw-swallow] status=closed@60775f8 grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m2 repo=mnemonic-secret :: MS-18 unit test fails every draw after the first failure, so a swallowed identifier-draw failure (plant B23) passes; patch test fails one draw only.
- [ms78-s2-m3-getrandom-wrapper-map] status=open grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m3 repo=mnemonic-secret :: encode_shares maps a getrandom error to RandomnessUnavailable in an untested wrapper (plant B24); factor and unit-test the map.
- [ms78-s2-m4-write-artifact-for-dispatch] status=closed@60775f8 grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m4 repo=mnemonic-secret :: write_artifact_for dispatch (create_new without --replace) is untested apart from a race (plant A4); patch adds a unit test.
- [ms78-s2-m5-script-skip-passes] status=open grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m5 repo=mnemonic-secret :: terminal_advisory_names_the_screen returns PASS without running when util-linux script is absent, so the DP1 pty row cannot fail there.
- [ms78-s2-n1-combine-reads-stdin-overbroad] status=open grade=N kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#n1 repo=mnemonic-secret :: combine reads_stdin returning true for --in FILE (plant E6) only adds a fail-closed refusal; no test pins the narrower rule.
- [ms78-s2-n4-repair-plate-kind-placeholder] status=open grade=N kind=docs owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#n4 repo=mnemonic-secret :: repair plate advice names --kind <TYPE>; hashlock help names the value <KIND>.
- [ms78-s2-secret-m1-preimage-out-temp] status=open grade=M kind=secret owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#secret-m1 repo=mnemonic-secret :: emit_preimage writes the preimage hex through an unwiped format! temporary at decode.rs:282; wrap it in Zeroizing as the phrase path does.
- [ms78-s2-secret-n1-out-body-no-lint] status=open grade=N kind=secret owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#secret-n1 repo=mnemonic-secret :: Zeroizing wrap of the new --out bodies (decode.rs:162, combine artifact_body, split.rs:182) has no lint row; unwrapping passes the suite.
- [ms1-combine-note-vs-write-order] status=closed@60775f8 grade=N kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/build-ms1-1214.md repo=ms :: combine --out writes the file before the passphrase note (plan leg of T19 vs spec 1.10 "first on stderr"), so `ms: replaced <path>` precedes the note on a --replace success; spec 1.10 and T55 do not pin the order, decide it.
- [ms1-ms-codec-changelog-frozen] status=open grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/build-ms1-1214.md repo=ms :: The plan's P8 GREEN says "both CHANGELOGs", but crates/ms-codec/CHANGELOG.md stops at 0.7.0 (its header); both release entries went into the root CHANGELOG.md.
- [ms79-spec-796-glibc-only] status=open grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#m1 repo=ms :: SPEC_daybreak_ms1.md:796 still shows the glibc-only ELOOP text "Too many levels of symbolic links (os error 40)" with no musl note.
- [ms79-t59-libc-text-unpinned] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#m2 repo=ms :: The T59 test asserts the prefix and "(os error 40)" separately, so the text between them is not pinned to one of the two libc texts T59 names.
- [ms79-t59-err-s-bind-once] status=open grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#n1 repo=ms :: The T59 test calls err_s(&o) in each of its three asserts; bind it once.
- [ms-share-plate-test-flake] status=closed@bc28620651b4 grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/commit-ms79-1214.md repo=ms :: exit_codes_constellation.rs:416 asserts !share.starts_with("ms12s"), which tests the random identifier's first character (encode_shares draws it with getrandom), not the share index; it fails 1 run in 32 (seen on the 0dd0a2cc gate). Fix: assert the share-index character.
- [ms-gate-script-shell-pin] status=closed@bc28620651b4 grade=M kind=test owner=daybreak-ms1 filed=2026-12-15 src=coordinator/agent-reports/review-daybreak-ms-B1-1215.md#m1 repo=ms :: scripts/plan-gate-daybreak-ms1.sh:190 and scripts/spec-gate-daybreak-ms1.sh:123 run rows under the inherited SHELL/BASH_ENV, so T69 (script -qec 'ms ...') can run ~/.cargo/bin/ms under a fish login shell and false-pass. Fix: env -u BASH_ENV SHELL=/bin/bash bash -c "$cmd" in both.
- [ms82-s1-m1-alias-regular-stdout] status=open grade=M kind=secret owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m1 :: With stdout a regular file or socket, --out through /proc/thread-self/fd/1, /proc/self/../self/fd/1 or d/1 (d -> /dev/fd) writes the secret to stdout with no advisory and --replace prints a false "ms: replaced" (the /dev/fd/N dup case is closed in ms#82); classify should try stdio_alias_of first and fd_identity accept every file type.
- [ms-spec-daybreak-stdout-file-stale] status=open grade=M kind=docs owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m2 :: SPEC_daybreak_ms1.md:63-70 still defines the stdout stream by metadata identity and says a regular-file stdout never fires the advisory; since ms#82 --out /dev/stdout > f does fire it, and split --out /dev/stdout > f went from exit 8 to a write with exit 0 (line 211 says split refuses any entry).
- [ms-spec-daybreak-iolib-013-stale] status=open grade=M kind=docs owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m3 :: SPEC_daybreak_ms1.md:209 and T61 (line 566) still give exit 32 for --out /dev/null from io-lib 0.1.3; with 0.1.7 it is exit 0.
- [ms-fifo-mode-refusal-undocumented] status=open grade=M kind=docs owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m4 :: T60 (SPEC_daybreak_ms1.md:565) and the U5 check in architect-constellation-replace-1213 use a plain mkfifo; under umask 022 io-lib 0.1.7 refuses that FIFO (mode 644, exit 32), so both need mkfifo -m 600, and neither ms --out help (and split.rs:38 doc) nor the toolkit manual 43-ms.md mentions the refusal (also another user's terminal; --out /dev/stdout on the same FIFO is not refused).
- [ms82-pr-body-fifo-text] status=open grade=N kind=docs owner=none filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#n1 :: The ms#82 body says a FIFO with group/other bits is refused "with Permission denied"; the printed text is "a FIFO other users could have opened (mode 644): use a new FIFO made with mkfifo -m 600".
- [ms-out-devtty-adv-1220] status=open grade=N kind=ux owner=none filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s2.md#n1 :: --out /dev/tty on a terminal gives no advisory (a different device from the pty, so no match) and the secret appears on the screen; unchanged from base.
- [ms-inspect-unread-version-prints-payload] status=open grade=M kind=ux owner=none filed=2026-12-22 src=agent-reports/fold-versioning-B-1222.md repo=ms :: ms inspect still prints the payload bytes of a card whose version or kind it does not read
- [ms-readme-tag-vs-release-script] status=open grade=I kind=tooling owner=none filed=2026-12-23 src=coordinator/agent-reports/release-prep-ms-1223.md repo=ms :: cut-release.sh moves ms-cli's version but not crates/ms-cli/README.md's --tag line, which ci/bh1119-doc-lint.test.sh row I7 requires to match; the release commit fails the clippy job unless a prep PR moves both.
- [ms-unknown-word-position-zero-based] status=open grade=I kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/grade-gui-journey-b-1224.md#j-i8 repo=ms :: the unknown BIP-39 word is counted from 0 (bip39_friendly.rs:20), so the holder checks the wrong word
- [ms-unknown-word-position-zero-based] status=closed@03e40848 grade=I kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/grade-gui-journey-b-1224.md#j-i8 repo=ms :: the unknown BIP-39 word is counted from 0 (bip39_friendly.rs:20), so the holder checks the wrong word (2026-12-24: fixed by ms#86, merge 03e40848).
- [ms-out-writes-second-look-untested] status=closed@da0609d7 grade=I kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#i1 repo=mnemonic-secret :: write_failure's "is unchanged."/"Nothing was written." second look survives deletion (plants m02-m04); add the five out.rs unit tests. (2026-12-24: five write_failure tests in ms-cli/src/out.rs.)
- [ms1-w4-share-and-prefix-text-decided] status=closed@86229c0 grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-daybreak-ms1-spec-r3-1214.md#i1 repo=mnemonic-secret :: SPEC_daybreak_ms1.md 1.15 sentence "A share, and a single whose extra or missing character is the 10th or 11th, keep the text above" contradicts the list rule (a share's list is the ten lengths, so a 49-character share gets the W4 text); the build follows the review's fix text (a string keeps the 1.15 text only when its length is in the list it reads) and adds a RED row for a 49-character share (W4 text, ten lengths) and a 51-character share (1.15 text). (2026-12-24: test repair_share_length_text_follows_the_list_it_reads.)
- [ms-combine-note-nocardlength] status=closed@86229c0 grade=I kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-daybreak-ms1-spec-r3-1214.md#i2 repo=mnemonic-secret :: ms-codec NoCardLength replaces TooManyErrors in correct_checksum, so combine's note_failing_checksums (src/cmd/combine.rs:243) falls to its catch-all and prints "is not an ms1 share string" for a share with a character missing; add the NoCardLength arm to the TooManyErrors note and a RED row (T74 in the review's fix text) in the combine tests. (2026-12-24: test combine_note_for_a_wrong_length_share.)
- [ms-hashlock-optional-salt-decision] status=open grade=I kind=secret owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#15999 repo=mnemonic-secret :: F-469: fixed hardened salt allows one shared precomputation table; ruled no --salt for that cycle, still undecided after it
- [ms-argv-flaglike-passphrase-echo] status=closed@ce87281 grade=M kind=secret owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B022.md repo=mnemonic-secret :: under --allow-argv-secret, `--passphrase -X` is refused with the value quoted (argv_guard.rs:389-399 `{whole} was given {shown:?}`); a passphrase that really begins with `-` is echoed on stderr. Name the flag and length only. (2026-12-24: secmn_ms_stops_1206.rs fl1_flaglike_passphrase_not_echoed; backlog-secret-list)
- [ms-mlock-unpin-not-refcounted] status=closed@67aec95 grade=M kind=secret owner=ms-mlock-release-window filed=2026-11-24 src=bug-hunt-2026-11-19-R1 repo=mnemonic-secret :: unconditional munlock on drop (2026-12-01: fix ba9acdf split from ms#46 into ms#59; lands with an ms-cli tag and a tk mlock.rs mirror + install.sh:58 pin bump in one commit; architect-ms46-1201 B) (2026-12-24: bughunt_ms_02 (ran); backlog-secret-list)
- [ms-readme-tag-vs-release-script] status=closed@24f6aa2055c9 grade=I kind=tooling owner=none filed=2026-12-23 src=coordinator/agent-reports/release-prep-ms-1223.md repo=ms :: cut-release.sh now moves crates/ms-cli/README.md's --tag line with the version (mnemonic-engrave pull request 132) (2026-12-24: fixed).
- [ms-changelog-restore-wording] status=wontfix@brian-2026-12-09 grade=M kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-ms30-changelog.md#m1 repo=mnemonic-secret :: CHANGELOG (echo-off bullet) and hashlock_phrase.rs:110 say the terminal mode is "restored on every exit path"; not true for SIGKILL or abort and no test asserts restoration. Proposed text: "the terminal mode is restored when the read ends, on an error, and on Ctrl-C or other termination signals;". (2026-12-24: minor sweep, MOOT: echo-off for seed reads reversed by Brian 2026-12-09 (CHANGELOG.md:67; FIX_seed_visible); the bullet's subject is gone)
- [ms-verify-mnem-labelled-entr] status=closed@86229c0 grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-I5 repo=mnemonic-secret :: ms verify (no --phrase) prints "valid v0.1 entr" for a Mnem card (verify.rs:172,177); render the payload kind and language; wording pending grade-ms Q7 (2026-12-24: minor sweep, DONE: ran: `OK: valid mnem (spanish)`; verify.rs:182-186; test daybreak.rs:508)
- [ms-readme-scope-obsolete] status=closed@64298cc grade=M kind=docs owner=fix-bughunt1119-ms-docs filed=2026-11-24 src=bug-hunt-2026-11-19-M3 repo=mnemonic-secret :: README.md:5,60-70 and crates/ms-codec/README.md:12,42 still say entr-only, shares planned and mnem future; rewrite to current capabilities (2026-12-24: minor sweep, DONE: README.md:5 and Scope rewritten; ms-codec README Scope too)
- [ms-codex32-parts-short-data-panic] status=closed@86229c0 grade=M kind=input owner=fix-bughunt1119-ms-codex32-ctors filed=2026-11-24 src=bug-hunt-2026-11-19-R2 repo=mnemonic-secret :: Codex32String parts_inner slices unguarded (codex32/mod.rs:255-270) and panics on a long-HRP short-data checksum-valid string (2026-11-24: regraded M, converted) (2026-12-24: minor sweep, DONE: guard at codex32/mod.rs:320-325; test bughunt.rs bughunt_ms_06_long_hrp_short_data_panics)
- [ms-too-many-errors-says-more-than-8] status=closed@86229c0 grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R3 repo=mnemonic-secret :: "more than 8 errors" for 5 substitutions (ms-codec error.rs:240, ms-cli error.rs:218); say 4 substitutions, keep bound:8 (2026-11-24: regraded M, converted) (2026-12-24: minor sweep, DONE: ran repair: `uncorrectable: repair fixes up to 4 changed characters, or up to 8 ... marked '?'`; old text gone from src; test daybreak.rs:53 UNCORRECTABLE)
- [ms-combine-accepts-non-ms-hrp] status=closed@86229c0 grade=M kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R6 repo=mnemonic-secret :: combine_shares (shares.rs:207-229) has no HRP check; a foreign-HRP set recombines while decode refuses WrongHrp (2026-11-24: regraded M, converted) (2026-12-24: minor sweep, DONE: HRP check shares.rs:277-280; test daybreak.rs combine_shares_names_a_non_ms_hrp)
- [ms-decode-calls-punctuation-mixed-case] status=closed@86229c0 grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R8 repo=mnemonic-secret :: set_check_case (codex32/checksum.rs:166-177) classifies punctuation as upper case, so "?" in a lowercase string reports mixed case; check the alphabet first (2026-11-24: regraded M, converted) (2026-12-24: minor sweep, DONE: ran: `invalid character '?'`; codex32/checksum.rs:166-173; test bughunt.rs:271)
- [ms-inspect-prints-a-preimage-with-no-output-class-advisory] status=closed@e0eabee grade=M kind=secret owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R9 repo=mnemonic-secret :: ms inspect prints payload bytes (preimage and BIP-39 entropy) with no output-class advisory (inspect.rs:324,354), while decode.rs:144,270 emits one (2026-11-24: regraded M, scope widened to entropy, converted) (2026-12-24: minor sweep, DONE: ran inspect on entr and preimage cards: private-key advisory printed; test cli_output_class.rs:283)
- [ms-create-new-partial-file-blocks-retry] status=closed@4ca3969 grade=M kind=input owner=fix-bughunt1119-ms-out-writes filed=2026-11-24 src=bug-hunt-2026-11-19-R13 refs=ms-split-out-review-minors repo=mnemonic-secret :: write_artifact_create_new (out.rs:61-76) leaves a partial 0600 file on a write_all error and the retry exits 64; unlink what this call created, or publish via a temp file and link (2026-12-24: minor sweep, DONE: out.rs:466-478 removes the partial file; test in bh1119_ms_out_writes.rs (R4); test bh1119_ms_out_writes.rs o9b_create_new_retry_after_failed_write)
- [ms-cli-spec-exit3-stale] status=closed@d54e140 grade=M kind=docs owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m1 :: design/SPEC_ms_cli_v0_1.md:208 and :466 still specify verify's stdout `OK: valid future format` for a reserved tag; ms#52 removed it. (2026-12-24: minor sweep, DONE: `OK: valid future format` gone from SPEC_ms_cli_v0_1.md; exit table rewritten)
- [ms-repair-reserved-tag-hides-correction] status=closed@e822b72 grade=M kind=ux owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m4 :: ms repair on a reserved-tag card with a correctable error corrects it, then exits 3 without saying an error was corrected. (2026-12-24: minor sweep, DONE: ran: rc 22, `1 correction at position 17`, `NOT an ms1 card`; test ms_repair_of_an_unread_card_says_corrected_but)
- [ms-inspect-reserved-tag-exit0] status=closed@ff7cb4e grade=M kind=ux owner=none filed=2026-11-29 src=rv-ms52-s1-1129#m5 :: ms inspect exits 0 with FAIL on a reserved-tag card; confirm Brian ruling 8 (never exit 0) does not reach inspect. (2026-12-24: minor sweep, DONE: ran: rc 2; tests/inspect_reserved_tag.rs asserts code 2)
- [ms-argv-guard-accept-warn] status=closed@ead848e grade=M kind=ux owner=after-w3 filed=2026-11-29 src=design/SPEC_repair_move.md#32 refs=toolkit-argv-guard-accept-warn repo=mnemonic-secret :: ms's argv guard changes from refusing (8) a secret ms1 share on argv to accept + warn per Brian 2026-11-29 (Batch 5b): used as given, normal output and exit code, stderr warning that never echoes it plus the purge block; in lockstep with the toolkit (SPEC_repair_move section 3.2 item 4). (2026-12-24: minor sweep, DONE: ran decode/inspect with the string on argv: `It was taken as ms1 input.` accepted with warning; test ms_argv_accept_warn.rs:59)
- [ms-verify-comment-nothing-checked] status=closed@f51c8a6 grade=M kind=docs owner=none filed=2026-11-29 src=re-rv-ms52-s1-1129 :: crates/ms-cli/src/cmd/verify.rs:113 comment still says "nothing was checked"; reword to "only the checksum was checked" (or drop with the literal `return Ok(0)`, rv-ms52-s1 N1). (2026-12-24: minor sweep, DONE: no `nothing was checked` comment left in verify.rs)
- [ms-46-secmn-batch-draft] status=closed@32fbd43 grade=M kind=tooling owner=after-w4 filed=2026-11-30 src=coordinator/agent-reports/unfinished-sweep-1201.md#a25 repo=ms :: ms #46 (Secret M/N batch ms-2, branch fix/secmn-ms-2-1125) is a stale open draft since 2026-11-25; #45 is merged. Only continuity mentions it. Rebase and land it, or close it with a recorded reason. (2026-12-24: minor sweep, DONE: gh pr view 46: MERGED 2026-12-02, merge commit 32fbd43)
- [ms-flaky-share-plate-test] status=closed@bc28620 grade=M kind=test owner=alpha-residue filed=2026-12-01 src=crates/ms-cli/tests/exit_codes_constellation.rs:409 repo=ms :: repair_of_a_share_plate_is_0_or_20 asserts !share.starts_with("ms12s") on a share whose id char is random, so it fails about 1 run in 32; it stopped the ms-r4c release (ci/staging run 46442586967, aarch64 musl); make the share deterministic or drop the prefix assertion. (reports: release-ms-r4c-1130.md) (2026-12-24: minor sweep, DONE: exit_codes_constellation.rs:418 asserts on byte 8 (the share index), not the random id)
- [ms-decode-combine-out] status=closed@76d9210 grade=M kind=secret owner=secmn-ms-batch8 filed=2026-12-01 repo=mnemonic-secret :: ms decode/combine gain --out FILE (0600, one secret line, in=out and stdout-alias refused exit 8); texts and RED rows in architect-ms46-1201 A2; lockstep tk 43-ms.md and mnemonic-gui src/schema/ms.rs (2026-12-24: minor sweep, DONE: ran decode --out; test tests/decode_combine_out.rs)
- [ms-test-share-plate-id-prefix-flake] status=closed@bc28620 grade=M kind=test owner=none filed=2026-12-04 src=coordinator/agent-reports/fix-nightly-mnemonic-secret-1204.md repo=mnemonic-secret :: crates/ms-cli/tests/exit_codes_constellation.rs:409 asserts !share.starts_with("ms12s") on encode_shares' random 4-char id (meant: the share index, byte 8), so ~1 run in 32 is a false red (gh run 47369692063 id "sm29"); fix: assert share.as_bytes()[8] != b's' (2026-12-24: minor sweep, DONE: exit_codes_constellation.rs:418 asserts on byte 8 (the share index), not the random id)
- [ms-unquoted-phrase-after-secret-flag-echo] status=closed@47d553e grade=M kind=secret owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-9-1206.md#m-1 repo=ms :: ms encode --allow-argv-secret --phrase w1..w12 exits 64 with clap echoing word 2: the run after a secret flag's value is not collapsed (substitute_with, argv_guard.rs:906-916); count the flag value as part of the run. (2026-12-24: minor sweep, DONE: ran unquoted phrase after --phrase: `unexpected argument (not echoed)`; test secmn_ms_stops_1206.rs e6_1_unquoted_phrase_refused_positions_only)
- [ms-share-plate-test-id-flake] status=closed@bc28620 grade=M kind=test owner=none filed=2026-12-08 src=coordinator/handoffs/coordinator-continuity.md repo=ms :: crates/ms-cli/tests/exit_codes_constellation.rs:409 asserts `!share.starts_with("ms12s")` to mean "not the secret share", but char 5 is the first char of the random 4-char id, so the test fails ~1 run in 32 (master run 48020490758, aarch64 musl, 2026-12-08); check the share index (char 9: `share.as_bytes()[8] != b's'`) or derive shares with a fixed id. (2026-12-24: minor sweep, DONE: exit_codes_constellation.rs:418 asserts on byte 8 (the share index), not the random id)
- [ms-stdio-hashlock-out-help-grammar] status=closed@76d9210 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m2 repo=mnemonic-secret :: FIX_stdio_contract §3.2 hashlock --out help says stdout must not be the --in file; it is --out that must not be. (2026-12-24: minor sweep, DONE: shipped help hashlock.rs:78 reads `a file that stdout is redirected to may not be FILE; nor may the --in file`)
- [ms-stdio-followups-order] status=wontfix@a620e156 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m5 repo=mnemonic-secret :: FIX_stdio_contract §8 closes and refs ids that are only architect §E proposals; push order can leave fixed items open. (2026-12-24: minor sweep, MOOT: every FIX_stdio section 8 id already has its closed@a620e156 line (FOLLOWUPS 1515-1518, 1534))
- [ms-stdio-bom-strip-copy] status=closed@a620e156 grade=M kind=secret owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#s1 repo=mnemonic-secret :: D8 must strip the BOM in place on the Zeroizing buffer, not through a new String. (2026-12-24: minor sweep, DONE: parse.rs strip_bom drains in place on the Zeroizing buffer)
- [ms05-consumer-unwiped-window] status=closed@e959a69 grade=M kind=secret owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/architect-ms77-r1-1213.md refs=tk-repair-ms1-out-stdout-secret repo=mnemonic-secret :: Until tk-R, me-R and mr-R repin to ms-codec 0.11.0, Payload values those consumers hold are not wiped on drop; only bytes taken into Zeroizing are. Closes at the last repin. (2026-12-24: minor sweep, DONE: toolkit (f422eb85), me (4c4f4040) and mr (42befa04) ms-codec pins all descend from e959a69 (merge-base --is-ancestor))
- [ms79-t59-libc-text-unpinned] status=closed@9b6a2e7 grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#m2 repo=ms :: The T59 test asserts the prefix and "(os error 40)" separately, so the text between them is not pinned to one of the two libc texts T59 names. (2026-12-24: minor sweep, DONE: daybreak.rs T59 asserts the whole text, `--out file: {loop_err}`, with loop_err asked of the OS)
- [ms-changelog-stdin-path-wording] status=wontfix@brian-2026-12-09 grade=N kind=docs owner=none filed=2026-11-21 src=coordinator/agent-reports/review-ms30-changelog.md#n1 repo=mnemonic-secret :: CHANGELOG names only `--in /dev/stdin`; path_is_stdin also matches /dev/fd/0, /proc/self/fd/0 and any path resolving to fd 0. Proposed text: "`--in /dev/stdin` (or any path naming stdin)". (2026-12-24: minor sweep, MOOT: same echo-off bullet, same ruling)
- [ms-hashlock-random-json-only-copy] status=closed@76d9210 grade=N kind=secret owner=none filed=2026-11-22 src=coordinator/agent-reports/architect-hashlock-stderr-preimage.md :: under --random --out F --json the notice says F is the only copy while the JSON on stdout also carries the preimage; proposed wording in the report. (2026-12-24: minor sweep, DONE: ran --random --out h.txt --json: JSON carries public fields only; test daybreak.rs:1678)
- [ms-repair-out-help-stdout-report] status=closed@4a16dd8 grade=N kind=secret owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B021.md repo=mnemonic-secret :: `ms repair --in F --out OUT` still prints the report with the corrected ms1 on stdout (ruled, repair.rs:159); the help example main.rs:154 says "the repaired ms1 alone, to an owner-only file", which reads as if stdout is quiet; say the report stays on stdout. (2026-12-24: minor sweep, DONE: ran repair --out: nothing on stdout; help says stdout carries no corrected string and no report; test out_flag_private_write.rs:162)
- [ms-repair-accepts-mixed-case-with-typo] status=closed@86229c0 grade=N kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R5 repo=mnemonic-secret :: decode_with_correction lowercases before the case check (decode.rs:173-174), so repair accepts mixed case when one typo is also present (2026-11-24: regraded N, converted) (2026-12-24: minor sweep, DONE: ran mixed case + typo: rc 2 `mixed case`; decode.rs refuse_mixed_case; test daybreak.rs:116)
- [ms-repair-exit4-unverified-line-for-hashlock-plate] status=closed@a4a1e78 grade=N kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R10 repo=mnemonic-secret :: repair's exit-4 line (repair.rs:197-200) asks for an address/xpub on a preimage plate; add a preimage-kind line pointing to ms hashlock --in (2026-11-24: regraded N, converted) (2026-12-24: minor sweep, DONE: ran preimage plate repair: names `ms hashlock --kind <TYPE> --in FILE`; test daybreak.rs:710 PLATE_LINE)
- [ms-verify-future-format-dead-ok0] status=closed@f51c8a6 grade=N kind=tooling owner=none filed=2026-11-29 src=rv-ms52-s1-1129#n1 :: verify.rs reserved-tag arm keeps an unreachable `return Ok(0)`; return Err(FutureFormat) directly and drop emit_future_format. (2026-12-24: minor sweep, DONE: no emit_future_format; verify.rs:158 Ok(0) is the phrase success path)
- [ms-readme-status-line-stale] status=closed@6dbda01 grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=README.md:5 repo=ms :: the Status line still reads "ms-codec 0.10.1 / ms-cli 0.21.0" though ms-codec 0.10.2 and ms-cli 0.22.0 are out (rv-prep-ms-r4 Minor); bump it in each release-prep PR. (reports: prep-ms-r4-1130.md, rv-prep-ms-r4-1130.md) (2026-12-24: minor sweep, DONE: README.md:7 `ms-codec 0.12.0 / ms-cli 0.26.1`)
- [ms-io-lib-pin-behind] status=closed@21d1f83 grade=N kind=supply owner=alpha-residue filed=2026-12-01 src=crates/ms-cli/Cargo.toml:29 repo=ms :: mnemonic-io-lib is pinned at "0.1.3" (comment :21-22: published from mnemonic-engrave 12adba30) while mnemonic-engrave has released 0.1.4 with stdio_alias_of still private; decide whether to move to 0.1.4 or record why 0.1.3 stays (sibling-ref scan of io-lib v0.1.3). (reports: release-ms-r4c-1130.md) (2026-12-24: minor sweep, DONE: crates/ms-cli/Cargo.toml:31 mnemonic-io-lib = 0.1.7)
- [ms-fuzz-lock-stale-under-fuzz-build] status=closed@be66acf grade=N kind=tooling owner=none filed=2026-12-07 src=coordinator/reports/serde-json-bumps-b-1207.md :: fuzz/Cargo.lock on origin/master (443a5a2) has ms-codec 0.10.2 while crates/ms-codec/Cargo.toml is 0.10.3, so the gate's fuzz-build edits the tracked lock (1 line) after the commit; regenerate and commit it (recon-mscodec-pin-bumps-1207.md leaves it alone per spec) (2026-12-24: minor sweep, DONE: fuzz/Cargo.lock ms-codec 0.12.0 equals the crate)
- [ms-kofn-spec-split-out-exit] status=closed@988ed0d grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: design/SPEC_ms_v0_2_kofn.md:85 says an existing `ms split --out FILE` is refused "with exit 64"; split_out_refuses_existing::json_mode_refusal_is_the_refused_envelope pins exit 8 (REFUSED); the spec sentence is stale. (2026-12-24: minor sweep, DONE: SPEC_ms_v0_2_kofn.md:90 says refused with exit 8; ran split --out existing: rc 8)
- [ms-split-spec-exit-stale] status=closed@988ed0d grade=N kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: design/SPEC_ms_v0_2_kofn.md:85 says an existing split --out is refused with exit 64; the code and SPEC_ms_cli_v0_1 §6 say 8. (2026-12-24: minor sweep, DONE: SPEC_ms_v0_2_kofn.md:90 says refused with exit 8; ran: rc 8)
- [ms-stdio-manual-line-ref] status=wontfix@toolkit-manual-landed grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n1 repo=mnemonic-secret :: FIX_stdio_contract §7 cites 43-ms.md line 40 for the echo paragraph; it is line 42 at ff9eda0f. (2026-12-24: minor sweep, MOOT: toolkit 43-ms.md carries the manual paragraph the item was about)
- [ms-seedvis-cfg-unix-wording] status=wontfix@seed-visible-built grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N1 repo=mnemonic-secret :: FIX_seed_visible section 6 asks for a file-level cfg(unix) with two exceptions; use per-test cfg (2026-12-24: minor sweep, MOOT: pre-build instruction to the builder; tests are built with per-test cfg(unix))
- [ms-seedvis-write-import] status=wontfix@seed-visible-built grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N2 repo=mnemonic-secret :: FIX_seed_visible section 3.1 record_hint needs Write imported in parse.rs (2026-12-24: minor sweep, MOOT: pre-build instruction; parse.rs compiles with Write imported)
- [ms77-r1-s1-n4-advisory-session-scope] status=closed@4a16dd8 grade=N kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-4 repo=mnemonic-secret :: DP1 advisory umask/noclobber persists in the interactive shell; a subshell form would scope it (WORDING_REVIEW W1). (2026-12-24: minor sweep, DONE: advisory.rs:65-71 texts no longer print umask or noclobber)
- [ms77-r1-s1-n6-fish-noclobber] status=closed@4a16dd8 grade=N kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/architect-ms77-r1-1213.md repo=mnemonic-secret :: DP1 advisory 'set -o noclobber' is a bash/sh/zsh form; fish has no noclobber (recorded Nit, brief settled). (2026-12-24: minor sweep, DONE: advisory.rs:65-71 texts no longer print `set -o noclobber`)
- [ms1-plan-p8-05-line-7] status=wontfix@e959a69 grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n1 repo=ms :: Plan P8-05 After-GREEN cell and GREEN sentence say README line 5; after MS-11 it is line 7 (`7:Status: ms-codec 0.11.0 / ms-cli 0.25.0.`). (2026-12-24: minor sweep, MOOT: plan P8-05 was executed by the release commit; nothing runs its line-5 cell again)
- [ms-replace-help-hardlink] status=wontfix@ms77-r1-s1-n1-hardlink-old-secret grade=N kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n3 repo=ms :: --replace help says "the old contents are gone"; a hard-linked FILE keeps the old secret under its other name, and rename never wipes blocks. (2026-12-24: minor sweep, DUP: same finding as ms77-r1-s1-n1-hardlink-old-secret)
- [ms1-ms-codec-changelog-frozen] status=wontfix@codec-changelog-header grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/build-ms1-1214.md repo=ms :: The plan's P8 GREEN says "both CHANGELOGs", but crates/ms-codec/CHANGELOG.md stops at 0.7.0 (its header); both release entries went into the root CHANGELOG.md. (2026-12-24: minor sweep, MOOT: crates/ms-codec/CHANGELOG.md header says it stops at 0.7.0 and the root CHANGELOG records later releases)
- [ms82-pr-body-fifo-text] status=wontfix@ms82-merged grade=N kind=docs owner=none filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#n1 :: The ms#82 body says a FIFO with group/other bits is refused "with Permission denied"; the printed text is "a FIFO other users could have opened (mode 644): use a new FIFO made with mkfifo -m 600". (2026-12-24: minor sweep, MOOT: body of a merged PR (ms#82, 2026-12-20); no code or doc carries it)
- [ms-bh1125-toolkit-parity] status=wontfix@dup-of-tk-bh1125-ms-parity-companion grade=M kind=ux owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#ms2,ms3 refs=tk-bh1125-ms-parity-companion repo=mnemonic-toolkit :: (2026-12-24: the open items are carried by the toolkit line; the false manual lines were fixed by toolkit 8859a10.)
- [ms-codec-correct-checksum-release] status=open grade=N kind=supply owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#ms1 repo=mnemonic-secret :: (2026-12-24: ms-cli now pins ms-codec =0.12.0 by path and the tag exists. Left: a crates.io publish of ms-codec, awaiting owner; the local index of 12-06 stops at 0.9.0.)
- [ms-bh1125-gui-split-hex-language] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m1 repo=mnemonic-gui :: ms split in mnemonic-gui still shows --language under --hex (src/schema/ms.rs:1097 has no conditional) and its help says "ignored under --hex" (:660), while ms refuses it with exit 64. (2026-12-24: still true at ms-cli-v0.26.0.)
- [ms-closed-stdout-windows-gap] status=open grade=M kind=ux owner=none filed=2026-11-26 src=exit-codes-impl-review-M4 repo=mnemonic-secret :: a closed stdout exits 0 with the output lost on Windows and on unix targets without the probe (sink.rs:104-110). (2026-12-24: still true.)
- [ms-bh1125-review-nits] status=open grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#nits repo=mnemonic-secret :: the --language/--hex refusal's printed remedy drops --json and --group-size; the other small points of this line were not each re-judged. (2026-12-24: the remedy point run with the installed ms.)
- [ms-codec-corrections-on-decode-failure] status=open grade=N kind=ux owner=none filed=2026-11-26 src=exit-codes-impl-review-N2 repo=mnemonic-secret :: next ms-codec minor: return the corrections with the post-correction decode error, then drop correct_only (cmd/repair.rs:346). (2026-12-24: still true.)
- [ms-hashlock-out-dev-stdout-card-claim] status=open grade=I kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#n-1 :: ms hashlock --out /dev/stdout into a pipe puts the preimage on stdout while the card says stdout carries only the public digest. Refuse an --out that names a standard stream, or print the true sentence. (2026-12-24: regraded N to I: run, exit 0, a false sentence about where a secret is.)
- [ms-hashlock-out-dev-stdout-card-claim] status=closed@8095588d grade=I kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/fix-ci2-ms-1224.md repo=mnemonic-secret :: the card names the stream that received the preimage (2026-12-24: fixed by mnemonic-secret#88).
- [ms-hashlock-optional-salt-decision] status=wontfix@brian-2026-12-24-no-salt grade=I kind=secret owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#15999 repo=mnemonic-secret :: F-469: fixed hardened salt allows one shared precomputation table (2026-12-24: ruled no salt and no --salt; warn about made-up phrases and offer a generated one instead, built in mnemonic-secret#88: warning plus --random-phrase).
- [ms-hashlock-random-phrase-card-only-copy] status=closed@8095588d grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: --random-phrase without --out could show the only copy on a discarded stderr (2026-12-24: fixed, --out FILE is required in text mode too; a failed card write still exits 0, the preimage then stays in FILE).
- [ms-hashlock-spec-no-random-phrase] status=open grade=M kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: design/SPEC_ms_hashlock.md is not amended for --random-phrase (sources, the --out gate, the typed-phrase warning, warnings in --json, the no-checksum line).
- [ms-hashlock-help-random-phrase-gaps] status=closed@8095588d grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: the --out help and the module doc of cmd/hashlock.rs named only --random for the never-overwrite and --replace rules (2026-12-24: fixed).
- [ms-hashlock-random-phrase-stream-refusal-text] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: --out /dev/stderr or /dev/tty under --random or --random-phrase is refused with "choose another file, or move the old one first", which does not fit a stream.
- [ms-hashlock-brainwallet-warning-names-random-phrase] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-ci2-ms-1224.md repo=mnemonic-secret :: the --method sha256 warning still says "use six diceware words or --random --out FILE" and could name --random-phrase.
- [ms-hashlock-json-secret-strings-unwiped] status=open grade=N kind=secret owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-ci2-ms-1224.md repo=mnemonic-secret :: the --json object holds unwiped copies of the preimage hex, ms1 and phrase record.
- [ms-verify-entr-card-other-language-ok] status=open grade=M kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/hunt-p4-tools-1224.md#f3 repo=mnemonic-secret :: ms verify passes a non-English phrase against an entr card that records no language, although the card decodes to the English wallet.
- [alpha-ci-m7-ms] status=closed@c2340e1 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m7 repo=ms :: fuzz-smoke smoke job has a redundant if (schedule || dispatch) && (schedule || (dispatch && full)), equivalent to the plain gate; simplify. (2026-12-24: fixed.)
- [ms-fuzz-lockfile-stale] status=closed@c2340e1 grade=M kind=tooling owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M2 repo=mnemonic-secret :: fuzz/Cargo.lock pins ms-codec 0.4.4 and registry codex32 0.1.0 (crate is 0.10.1); fuzz-smoke.yml:77 builds unlocked; refresh and add a --locked metadata check (2026-12-24: fixed.)
- [ms-fuzz-lock-codec-version-drift] status=closed@c2340e1 grade=N kind=tooling owner=alpha-residue filed=2026-12-01 src=fuzz/Cargo.lock:133 repo=ms :: the tracked fuzz/Cargo.lock keeps ms-codec at 0.10.1 and drifts on every release, and the gate's fuzz-build then dirties the tree; bump it in the prep PR or stop tracking the version. (reports: prep-ms-r4-1130.md, rv-prep-ms-r4-1130.md) (2026-12-24: fixed.)
- [ms-release-tag-version-unchecked] status=closed@c2340e1 grade=N kind=tooling owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms61-s1-1202.md#n1 repo=mnemonic-secret :: release.yml derives VER from the tag (`${TAG##*-v}`) and smoke-runs `ms --version` without comparing them, so an ms-cli-vX tag on a commit whose crates/ms-cli/Cargo.toml says another version ships archives named X holding a binary that prints the other; fix: in the smoke step, `[ "$("$BIN" --version)" = "ms ${GITHUB_REF_NAME##*-v}" ]` on tag runs (2026-12-24: fixed.)
- [ms-doclint-test-inherited-env-removed] status=closed@815c248 grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#m2 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh: an inherited t1/t2 env dir is removed if the script exits between trap cleanup EXIT and the t1= assignment; put t1= t2= on the line before the trap. (2026-12-24: fixed.)
- [ms-doclint-test-signal-leak] status=closed@815c248 grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#m1 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh: SIGTERM/SIGHUP mid-run leave the t1 dir (a bare EXIT trap does not fire on a fatal TERM/HUP); add trap 'exit 143' TERM HUP INT after trap cleanup EXIT. (2026-12-24: fixed.)
- [ms-doclint-test-cleanup-no-force] status=closed@815c248 grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md#n1 repo=mnemonic-secret :: ci/bh1119-doc-lint.test.sh cleanup removes the clone without a force flag, which could prompt on 0444 clone files with a tty stdin; unobserved on a pty. (2026-12-24: fixed.)
- [ms-printed-fix-gate-mktemp-leak] status=closed@815c248 grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms43.md repo=mnemonic-secret :: scripts/ms-printed-commands-fix-gate.sh:27 leaks a mktemp dir (no trap). (2026-12-24: fixed.)
- [ms-stdio-numeric-dash-tip] status=closed@587db4f grade=N kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n4 repo=mnemonic-secret :: the D11 tip on a numeric option (-k=VALUE) always leads to a range error. (2026-12-24: fixed.)
- [ms-stdio-leading-dash-value-required] status=closed@587db4f grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m1 repo=mnemonic-secret :: a leading-dash value whose next letter is a declared short flag (--in -h.txt, split --out -n.txt) gets "a value is required" with no J10 remedy. (2026-12-24: fixed.)
- [ms-clapecho-dash-verb-tip] status=closed@587db4f grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#M1 repo=ms :: `ms -` and an ms1 token typed as the verb (guard substitutes `-`) print clap's tip `a similar subcommand exists: 'gui-schema'`, a similarity artefact of `-`, pinned by ms_argv_accept_warn::argv_ms1_no_verb_not_taken; drop suggestions when the rejected subcommand is `-`. (2026-12-24: fixed.)
- [ms77-r1-s1-n1-hardlink-old-secret] status=closed@8fb1299 grade=N kind=secret owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-1 repo=mnemonic-secret :: --replace help "the old contents are gone" is false for a hard-linked FILE; the old secret survives, unwiped, under the other link. (2026-12-24: fixed.)
- [ms-stdio-exit-status-help-lines] status=closed@8fb1299 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m3 repo=mnemonic-secret :: encode/split/repair/hashlock Exit status help lines do not name the new exit-8 cause (--out is the --in file). (2026-12-24: fixed.)
- [ms-inspect-unread-version-prints-payload] status=closed@d0d45ff grade=M kind=ux owner=none filed=2026-12-22 src=agent-reports/fold-versioning-B-1222.md repo=ms :: ms inspect still prints the payload bytes of a card whose version or kind it does not read (2026-12-24: fixed.)
- [ms82-s1-m1-alias-regular-stdout] status=closed@f9a0bdc grade=M kind=secret owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m1 :: With stdout a regular file or socket, --out through /proc/thread-self/fd/1, /proc/self/../self/fd/1 or d/1 (d -> /dev/fd) writes the secret to stdout with no advisory and --replace prints a false "ms: replaced" (the /dev/fd/N dup case is closed in ms#82); classify should try stdio_alias_of first and fd_identity accept every file type. (2026-12-24: fixed.)
- [ms-out-devtty-adv-1220] status=closed@f9a0bdc grade=N kind=ux owner=none filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s2.md#n1 :: --out /dev/tty on a terminal gives no advisory (a different device from the pty, so no match) and the secret appears on the screen; unchanged from base. (2026-12-24: fixed.)
- [ms-verify-stdin-alias-slips-guard] status=closed@f9a0bdc grade=M kind=input owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M5 repo=mnemonic-secret :: ms verify --in /dev/stdin --phrase - passes the single-stdin guard (verify.rs:75-84) and misreports "word count 0"; add path_is_stdin as derive.rs:452 does (2026-12-24: fixed.)
- [ms-second-bom-message-names-length] status=closed@c1db540 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: with two leading BOMs, ms decode reports "string length 53 not in v0.1 set", which names a length, not the BOM (R36). (2026-12-24: fixed.)
- [ms-bh1125-review-fable-nits] status=closed@9f5ec9d grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-fable.md#nit repo=mnemonic-secret :: (N1) `ms combine`'s note (combine.rs:238) says "share I of N is not an ms1 share string" for a share with one character outside the codex32 alphabet (b, i, o, 1); for Error::Codex32(InvalidChar) say it holds a character not in the codex32 alphabet that `ms repair` cannot correct, keeping the current text for WrongHrp; (N2) no regression rows in tests/bh1125_share_repair.rs for header damage on a share (threshold 2 to 0, index to s), which work by probe through decode_with_correction and the `index != 's'` guard (repair.rs:162); add two rows. (2026-12-24: fixed.)
- [ms-hashlock-json-record-notice-antecedent] status=closed@c1db540 grade=M kind=ux owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r3.md#m-1 :: under ms hashlock --emit-record --json the card ends THIS RECORD CARRIES THE PHRASE although the record is only in the JSON (phrase_record); architect to word the --json variant. (2026-12-24: fixed.)
- [ms-verify-entr-card-other-language-ok] status=closed@c1db540 grade=M kind=input owner=none filed=2026-12-24 src=coordinator/agent-reports/hunt-p4-tools-1224.md#f3 repo=mnemonic-secret :: ms verify passes a non-English phrase against an entr card that records no language, although the card decodes to the English wallet. (2026-12-24: fixed.)
- [ms78-s2-secret-m1-preimage-out-temp] status=closed@f6a612d grade=M kind=secret owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#secret-m1 repo=mnemonic-secret :: emit_preimage writes the preimage hex through an unwiped format! temporary at decode.rs:282; wrap it in Zeroizing as the phrase path does. (2026-12-24: fixed.)
- [ms78-s2-secret-n1-out-body-no-lint] status=closed@f6a612d grade=N kind=secret owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#secret-n1 repo=mnemonic-secret :: Zeroizing wrap of the new --out bodies (decode.rs:162, combine artifact_body, split.rs:182) has no lint row; unwrapping passes the suite. (2026-12-24: fixed.)
- [ms-hashlock-json-secret-strings-unwiped] status=closed@f6a612d grade=N kind=secret owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-ci2-ms-1224.md repo=mnemonic-secret :: the --json object holds unwiped copies of the preimage hex, ms1 and phrase record. (2026-12-24: fixed.)
- [ms-bh1125-correct-checksum-length] status=closed@e7f00b7 grade=M kind=input owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m4 repo=mnemonic-secret :: ms_codec::correct_checksum (decode.rs:299-350) does not bound string length. Mechanism as corrected by review r2 (design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r2.md#minor, reproduced): an error at an aliased position is refused (chien_search finds two roots, so TooManyErrors), not mis-corrected; the exposure is that on a string of the wrong length correct_checksum can return Ok with genuine short-code corrections, or Ok "clean" when an equal-magnitude error pair 93 apart cancels, for a string that is no valid codex32/ms1. ms repair cannot use it (the share path needs decode's IsShareNotSingleString, which requires a valid length), but ms combine's new note can wrongly send the holder to ms repair, and a library caller that treats Ok as validity is misled. Proposed fix: refuse lengths outside the ms1 set inside correct_checksum. Note (r2): that also changes decode_with_correction, so an over-long string with an aliased error would get UnexpectedStringLength instead of TooManyErrors (ms repair exit 2 "more than 8 errors" today), an error kind the toolkit's RepairError mapping consumes; it needs a toolkit parity check and tests for r2's probes P2b, P2c and P2d. (r1 M3, the release of this API, is already ms-codec-correct-checksum-release.) (2026-12-24: fixed.)
- [ms-stdio-changelog-remedy-scope] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n2 repo=mnemonic-secret :: CHANGELOG says the leading-dash remedy follows --in/--out only; D11 gives it after any value option. (2026-12-24: fixed.)
- [ms-stdio-control-char-def] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n3 repo=mnemonic-secret :: D7 "control character" is undefined; me shell_word uses is_ascii_control. (2026-12-24: fixed.)
- [ms-stdio-coordinator-side-word] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md repo=mnemonic-secret :: design/FIX_stdio_contract.md §5 still says "coordinator-side"; drop the word (2026-12-24: fixed.)
- [ms-stdio-hashlock-module-comment] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#n5 repo=mnemonic-secret :: hashlock.rs:15 module comment keeps the pre-D3 "--json is stdout" wording. (2026-12-24: fixed.)
- [ms-clapecho-spec-no-error-overclaim] status=closed@25eb925 grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#M2 repo=ms :: SPEC_ms_cli_v0_1.md:588 (after FIX_ms_argv_echo_class) says no error prints a path or any argument's text, but the --in hex note's command keeps the --in and --out paths and parsed numbers are shown (`invalid share count n=77`); name both carve-outs. (2026-12-24: fixed.)
- [ms-clapecho-declared-flag-form-undocumented] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fixdoc-ms-clapecho-1208.md#N1 repo=ms :: FIX_ms_argv_echo_class §2 and MSE-W1 omit the kept form `error: unexpected argument '--out' found` (a flag declared by another verb; no position), printed by `ms derive --out=x`. (2026-12-24: fixed.)
- [ms-old-fix-docs-echo-off-stale] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-12-09 src=agent-reports/review-ms73-s2-1209.md repo=mnemonic-secret :: design/FIX_in_dash_stdin.md and FIX_ms_hashlock_phrase_dash.md describe echo-off for seed reads, superseded by FIX_seed_visible; add a one-line superseded note. (2026-12-24: fixed.)
- [sp-ms-fix-stale-proposed-and-q2-text] status=closed@25eb925 grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: ms FIX section 2b heading still says PROPOSED and section 10 Q2 still says the hex stays on stderr (before its Ruled sentence); header provenance omits the r2 folds. (2026-12-24: fixed.)
- [ms-stdio-split-in-dash-rows] status=closed@9f5ec9d grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-ms-stdio-1209.md#m4 repo=mnemonic-secret :: no row pins the J3 hint on split or the phrase label/thing for --in - on encode and split. (2026-12-24: fixed.)
- [ms-quoted-phrase-nfc-row-no-japanese] status=closed@9f5ec9d grade=M kind=test owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-10-1207.md#m1 repo=ms :: secmn_ms_unquoted_phrase_window_nfc_input covers Korean, Spanish and French but not Japanese (NFKD dakuten list, also affected before the fix); add bip39::Language::Japanese to the loop. (2026-12-24: fixed.)
- [ms-seedvis-repair-typed-row] status=closed@9f5ec9d grade=N kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#N3 repo=mnemonic-secret :: no typed-seed V row for repair --ms1 - (same read path as V1; H5 covers the hint) (2026-12-24: fixed.)
- [ms77-r1-s1-m6-file-safety-rows] status=closed@083ee32 grade=M kind=test owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#m-6 repo=mnemonic-secret :: SPEC_daybreak_ms1 TRACE lacks rows for the dangling-symlink refusal, --replace through a symlink on decode/combine/hashlock, hashlock --replace success and the decode/combine late create_new refusal. (2026-12-24: fixed.)
- [ms1-p6-22a-hashlock-order-leg] status=closed@083ee32 grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m1 repo=ms :: Plan P6-22 clause (a) cannot fail (no --out); replace it with `ms hashlock --hashlock-phrase-stdin --emit-record --no-engraving-card --kind sha256 --out f < pp.txt > f` exit 64 DP2 text (usage before alias, mutant gives 8). (2026-12-24: fixed.)
- [ms-both-source-unreachable] status=closed@c978181 grade=M kind=test owner=none filed=2026-12-08 src=agent-reports/review-build-ms70-s2.md#m1 repo=ms :: parse.rs:91 and combine.rs:85 flag_path sites are unreachable behind clap's conflict; no test can pin them. (2026-12-24: fixed.)
- [ms78-s2-m3-getrandom-wrapper-map] status=closed@c978181 grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m3 repo=mnemonic-secret :: encode_shares maps a getrandom error to RandomnessUnavailable in an untested wrapper (plant B24); factor and unit-test the map. (2026-12-24: fixed.)
- [ms-zf-musl-install-unchecked] status=closed@c978181 grade=M kind=test owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms60-1202.md#m1 repo=ms :: since ms#60 zf_main_installs_zero_free runs on glibc only, so on musl no test checks that ZeroFree is the installed #[global_allocator] (zero_free.rs tests check the wrapper, not main.rs:213); a musl-safe check would read a still-mapped freed block or assert the allocator type (2026-12-24: fixed.)
- [ms-clapecho-test-names-say-path] status=closed@abb8679 grade=N kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/author-fix-ms-clapecho-1208.md repo=ms :: after the argv echo fix (FIX_ms_argv_echo_class) three ms-cli test names still say a path is shown or a text is unchanged (in_flag_six_verbs::a_missing_in_file_names_the_path_and_does_not_fall_back_to_stdin, secmn_ms_stops_1206::r8_5_override_ordinary_in_path_shown, split_out_refuses_existing::hashlock_random_refusal_text_is_unchanged) while their bodies pin the flag name; rename when next touched. (2026-12-24: fixed.)
- [ms-seedvis-closure-src-carry] status=closed@feac7d6 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M2 repo=mnemonic-secret :: FIX_seed_visible section 8 closure lines rewrite src= instead of carrying the filing src over (2026-12-24: fixed.)
- [ms-seedvis-moot-records] status=closed@feac7d6 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M1 repo=mnemonic-secret :: FIX_seed_visible records omit hashlock-echo-bool-ignored, ms-changelog-restore-wording and the hashlock-phrase-stdin-echoes block (mooted or reversed by Q1); in-dev-tty-echoes old block is Nit but the new line says M (2026-12-24: fixed.)
- [in-dev-tty-echoes] status=wontfix@brian-2026-12-09-seed-visible grade=M kind=secret owner=none filed=2026-11-19 src=coordinator/agent-reports/review-directfix-ms-hashlock-echo.md repo=mnemonic-secret :: --in /dev/tty showing a typed seed is the wanted behaviour under Brian's 2026-12-09 ruling; FIX_seed_visible removes the echo-off added there (2026-12-09: withdrawn by ruling). (2026-12-24: filing src carried over.)
- [ms-in-console-nonunix-no-echo-notice] status=wontfix@brian-2026-12-09-seed-visible grade=N kind=secret owner=none filed=2026-12-02 src=coordinator/agent-reports/review-ms61-s1-1202.md#m2 repo=mnemonic-secret :: --in CONIN$ showing a typed seed with no notice is the wanted behaviour under the 2026-12-09 ruling (2026-12-09: withdrawn by ruling). (2026-12-24: filing src carried over.)
- [ms-echo-warn-nonunix-every-read] status=closed@6791128d grade=N kind=ux owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: no seed read turns echo off, so the non-unix build no longer warns before them; the passphrase prompt keeps its own (input will be visible) (2026-12-09: fixed by FIX_seed_visible D3). (2026-12-24: filing src carried over.)
- [ms-echo-warn-site-untested] status=closed@6791128d grade=M kind=test owner=none filed=2026-12-01 src=coordinator/agent-reports/review-ms46-1201.md repo=mnemonic-secret :: the read_in_file and read_phrase_stdin warn sites are removed by FIX_seed_visible; read_stdin's is tracked by ms-read-stdin-echo-guard-unreachable (2026-12-09: moot). (2026-12-24: filing src carried over.)
- [hashlock-echo-bool-ignored] status=wontfix@brian-2026-12-09-seed-visible grade=M kind=secret owner=none filed=2026-11-19 src=coordinator/agent-reports/review-directfix-ms-hashlock-echo.md repo=mnemonic-secret :: seed reads no longer turn echo off, so the ignored bool of the echo guard at those sites is moot (2026-12-24: recorded).
- [hashlock-phrase-stdin-echoes-the-phrase-at-a-terminal] status=wontfix@brian-2026-12-09-seed-visible grade=M kind=secret owner=none filed=2026-09-04 repo=mnemonic-secret :: the phrase is shown at a terminal on purpose (FIX_seed_visible ruling Q1) (2026-12-24: recorded).
- [ms90-m1-spec-inspect-payload-length] status=closed@af15833 grade=M kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-90-1224.md repo=mnemonic-secret :: SPEC_ms_cli_v0_1.md section 5.3 (lines 404 and 414) still shows payload_bytes_hex for an unread payload; 0.28.0 gives payload_length there. Fixed in the review patch. (2026-12-24: fixed before the merge.)
- [ms90-m2-inspect-unknown-id-unpinned] status=closed@af15833 grade=M kind=secret owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-90-1224.md repo=mnemonic-secret :: inspect.rs:113 (the id must be entr or hash) has no test: with it removed all 55 inspect and minors_1224 rows pass, and the payload under a foreign id is printed again. Row in the review patch, seen red. (2026-12-24: fixed before the merge.)
- [ms90-m3-second-bom-note-not-in-phrase] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-90-1224.md repo=mnemonic-secret :: CHANGELOG says a second byte-order mark "in an input" is named, but `ms encode --in FILE` and `--phrase -` with two marks say "word number 1 is not in the selected wordlist"; only read_input has the note, not parse.rs:321 read_phrase_input.
- [ms90-n1-out-alias-changelog-stdout-only] status=open grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-90-1224.md repo=mnemonic-secret :: The --out alias rule now covers every descriptor (`/proc/thread-self/fd/3` over an existing file is written without --replace, as /dev/fd/3 always was); CHANGELOG names standard output only.
- [ms90-n2-main-test-doc-moved] status=open grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-90-1224.md repo=mnemonic-secret :: main.rs:393-397: the doc comment of zero_free_main_tests now sits on the inserted zero_free_declared_tests module.
- [ms-out-append-partial-macos] status=open grade=M kind=secret owner=none filed=2026-12-24 src=coordinator/agent-reports/land-release-ms-0280-1224.md repo=mnemonic-secret :: on macOS a failed append through --out /dev/stdout >> FILE can leave the first bytes of the artifact in FILE, and ms then says nothing about FILE (seen: 8 bytes, run 51695785494; io-lib write_alias allows it); o8 is strict about an intact FILE on Linux only, so ms-out-o8-sentence-conditional holds there.
- [ms-bh1125-spec-hex-language] status=closed@af52300 grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m2 repo=mnemonic-secret :: design/SPEC_ms_cli_v0_1.md:57 still says --language is "ignored under --hex"; ms#2 now refuses a non-English --language with --hex. (2026-12-24: fixed.)
- [ms-claude-md-codex32-contact-surface-stale] status=closed@15a920a grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-ms-1201.md#m1 :: CLAUDE.md:60 still says the vendored codex32 contact surface "is concentrated in crates/ms-codec/src/envelope.rs", but crate::codex32:: is also used in decode.rs, error.rs, inspect.rs and shares.rs (e.g. shares.rs:233, error.rs:303); say "mostly envelope.rs (also decode.rs, error.rs, inspect.rs, shares.rs use crate::codex32::)" or drop "concentrated". (2026-12-24: fixed.)
- [ms-codec-0-11-changelog-gaps] status=closed@1629531 grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m2 repo=ms :: CHANGELOG ms-codec 0.11.0 omits NoCardLength (MS1-W4), the TooManyErrors Display change (MS-15), the codec mixed-case refusal (MS-14) and encode_shares RandomnessUnavailable (MS-18); ms-cli 0.25.0 omits the JSON error kind NoCardLength. (2026-12-24: fixed.)
- [ms-encode-shares-zero-validate-order] status=closed@084d854 grade=M kind=docs owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R12 repo=mnemonic-secret :: encode_shares rustdoc (shares.rs:88-90) promises encode's exact refusal, but :108 validates first; fix the doc and add a doctest (2026-11-24: regraded M, converted) (2026-12-24: fixed.)
- [ms-spec-daybreak-iolib-013-stale] status=closed@7bbbe0b grade=M kind=docs owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m3 :: SPEC_daybreak_ms1.md:209 and T61 (line 566) still give exit 32 for --out /dev/null from io-lib 0.1.3; with 0.1.7 it is exit 0. (2026-12-24: fixed.)
- [ms-hashlock-group-size-help-card] status=closed@641208e grade=M kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-single-print-r2.md :: ms hashlock --group-size help says the ms1 is grouped on the card, but under --out or --json the card prints no ms1; reword to say the flag applies in text mode without --out. (2026-12-24: fixed; review finding M-3 of it folded at 7a08f7a.)
- [ms-hashlock-spec-no-random-phrase] status=closed@24888d5 grade=M kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: design/SPEC_ms_hashlock.md is not amended for --random-phrase (sources, the --out gate, the typed-phrase warning, warnings in --json, the no-checksum line). (2026-12-24: fixed.)
- [ms-out-hard-link-split-undocumented] status=closed@7c045e1 grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s1.md#m1 repo=mnemonic-secret :: ms encode/repair/hashlock --out on a hard-linked FILE replaces that name only (io-lib 0.1.3 rename), so the other name keeps the old artifact; H1 and the CHANGELOG do not say so. (2026-12-24: fixed.)
- [ms-hashlock-write-failure-pin-root] status=closed@fd22415 grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-ms69-1208.md repo=ms :: argv_ms1_hashlock_out_value_named_write_failure relies on a 0500 directory refusing the write; as root the write succeeds and the test fails; skip when geteuid()==0 or note it in the test comment. (2026-12-24: fixed.)
- [ms-out-o8-sentence-conditional] status=closed@f04b588 grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m1 repo=mnemonic-secret :: bh1119_ms_out_writes.rs o8 asserts the "/dev/stdout is unchanged." sentence only if S2 is intact, so an io-lib regression to cutting S2 still passes; assert s2_intact and the sentence unconditionally now 0.1.3 is pinned. (2026-12-24: fixed.)
- [ms78-s2-m5-script-skip-passes] status=closed@e299ff6 grade=M kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#m5 repo=mnemonic-secret :: terminal_advisory_names_the_screen returns PASS without running when util-linux script is absent, so the DP1 pty row cannot fail there. (2026-12-24: fixed.)
- [ms-hint-in-file-with-dash-arg] status=closed@f8ea2bc grade=M kind=ux owner=none filed=2026-12-09 src=agent-reports/review-ms73-s2-1209.md repo=mnemonic-secret :: the stdin hint "(Or give it with --in FILE.)" for repair --ms1 - and encode --phrase - reads as "add --in FILE", but --in conflicts with --ms1/--phrase; the - argument must be dropped (ran: clap refuses). Hint text from ms#72, kept by FIX_seed_visible D2. (2026-12-24: fixed; review finding M-1 of it folded at 7a08f7a.)
- [ms-length-error-lists-entr-set-only] status=closed@fd6dd48 grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-R7 repo=mnemonic-secret :: decode length error lists only VALID_STR_LENGTHS (decode.rs:51, ms-cli error.rs:91,114), omitting mnem and preimage lengths; report the union (2026-11-24: regraded M, converted) (2026-12-24: fixed.)
- [ms-split-advisory-rerun-new-set] status=closed@bf505b5 grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#m3 repo=ms :: Split's <P>/<T> "rerun with --out FILE" draws a new share set; the text does not say to discard the first set, so mixed half-sets can strand a recovery (WORDING_REVIEW W1). (2026-12-24: fixed.)
- [ms-vectors-default-not-compact] status=closed@3220561 grade=M kind=ux owner=none filed=2026-11-24 src=bug-hunt-2026-11-19-M1 repo=mnemonic-secret :: ms vectors default prints the 38-line asset verbatim (vectors.rs:29-34) against SPEC_ms_cli_v0_1 §2.5 "compact by default"; serialize compact and assert one line (2026-12-24: the verbatim output is documented, not made compact; review N-4.)
- [ms77-r1-s1-m7-add-json-with-out-dash] status=closed@17c5ba0 grade=M kind=ux owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#m-7 repo=mnemonic-secret :: hashlock --emit-record --no-engraving-card refusal advises "Add --json"; with --out - on the line that gives J6's exit 64. (2026-12-24: fixed.)
- [ms-in-dash-long-help-private-channel-wording] status=closed@98a479b grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-ms-1208.md repo=ms :: The long help of decode, inspect, verify, derive and repair still says "The private channel that frees stdin ..." under a first line that now says `--in -` reads stdin (not wrong, the next sentence explains); word it in the later J2 pass. (2026-12-24: fixed.)
- [ms77-r1-s1-n5-out-help-drops-facts] status=closed@8fa3347 grade=N kind=docs owner=daybreak-ms1 filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s1-1213.md#n-5 repo=mnemonic-secret :: New encode and repair --out help drops the base --in same-file refusal and, for repair, the stdout refusal. (2026-12-24: fixed; review finding M-2 of it folded at 7a08f7a.)
- [ms78-s2-n4-repair-plate-kind-placeholder] status=closed@13b3b62 grade=N kind=docs owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#n4 repo=mnemonic-secret :: repair plate advice names --kind <TYPE>; hashlock help names the value <KIND>. (2026-12-24: fixed.)
- [ms-in-dash-source-both-arm-untested] status=closed@df210ff grade=N kind=test owner=none filed=2026-12-08 src=agent-reports/review-build-in-dash-stdin-ms-1208.md repo=ms :: Source::new's `(Some(arg), Some("-"))` arm and combine's `args.is_empty()` guard survive deletion (unreachable behind clap and hashlock's count); add a parse.rs unit test or accept as defensive. (2026-12-24: fixed.)
- [ms78-s2-n1-combine-reads-stdin-overbroad] status=closed@df210ff grade=N kind=test owner=none filed=2026-12-14 src=agent-reports/review-ms78-s2-1214.md#n1 repo=mnemonic-secret :: combine reads_stdin returning true for --in FILE (plant E6) only adds a fail-closed refusal; no test pins the narrower rule. (2026-12-24: fixed.)
- [ms-out-fifo-row-no-timeout] status=closed@7289257 grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#n1 repo=mnemonic-secret :: o20 (FIFO) has no timeout: if ms does not open the FIFO, the reader thread and test hang forever. (2026-12-24: fixed.)
- [ms79-t59-err-s-bind-once] status=closed@c120187 grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#n1 repo=ms :: The T59 test calls err_s(&o) in each of its three asserts; bind it once. (2026-12-24: fixed.)
- [ms-run-rows-fd0] status=closed@ae45a9d grade=N kind=tooling owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=mnemonic-secret :: ms design/FIX_stdio_contract.run-rows.sh reads its rows on fd 0; in one me run with pty rows two rows went missing; the me copy reads on fd 3 and gives every row stdin /dev/null. (2026-12-24: fixed.)
- [ms-hashlock-brainwallet-warning-names-random-phrase] status=closed@1cb067b grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-ci2-ms-1224.md repo=mnemonic-secret :: the --method sha256 warning still says "use six diceware words or --random --out FILE" and could name --random-phrase. (2026-12-24: fixed.)
- [ms-hashlock-random-phrase-stream-refusal-text] status=closed@0c6c375 grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-ms-88-1224.md repo=mnemonic-secret :: --out /dev/stderr or /dev/tty under --random or --random-phrase is refused with "choose another file, or move the old one first", which does not fit a stream. (2026-12-24: fixed.)
- [ms-spec-daybreak-stdout-file-stale] status=closed@7a08f7a grade=M kind=docs owner=u5 filed=2026-12-20 src=coordinator/agent-reports/review-ms82-1220-s1.md#m2 :: SPEC_daybreak_ms1.md:63-70 still defines the stdout stream by metadata identity and says a regular-file stdout never fires the advisory; since ms#82 --out /dev/stdout > f does fire it, and split --out /dev/stdout > f went from exit 8 to a write with exit 0 (line 211 says split refuses any entry). (2026-12-24: fixed, review I-1.)
- [ms79-spec-796-glibc-only] status=closed@7a08f7a grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms79-1214.md#m1 repo=ms :: SPEC_daybreak_ms1.md:796 still shows the glibc-only ELOOP text "Too many levels of symbolic links (os error 40)" with no musl note. (2026-12-24: fixed, review I-1.)
- [ms-advisory-t-on-out-dev-stdout] status=closed@7a08f7a grade=N kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-ms78-s1-1214.md#n2 repo=ms :: `<T>` says "rerun with --out FILE" to a holder who already passed --out /dev/stdout (spec-ruled; WORDING_REVIEW W1 candidate). (2026-12-24: fixed, review I-2.)
- [ms-out-o6-root-silent-pass] status=closed@7a08f7a grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m2 repo=mnemonic-secret :: o6 returns early (silent PASS) when run as root; print a skip line or report it as ignored so a root CI leg does not count it green. (2026-12-24: fixed, review M-4.)
- [ms-out-fix-o8-row-text-stale] status=closed@7a08f7a grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#n2 repo=mnemonic-secret :: The FIX o8 row text still describes "0.1.2 cuts it"; superseded by 0.1.3. (2026-12-24: fixed, review M-5.)
- [ms-exists-refusal-device-move-advice] status=open grade=N kind=ux owner=none filed=2026-12-24 repo=ms :: split and hashlock --random tell the holder of --out /dev/null or an existing FIFO to "move the old one first"; split_out_refuses_existing pins the /dev/null text.
- [ms-out-r4-same-inode-unplanted] status=closed@dbac4e2 grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m3 repo=mnemonic-secret :: R4 partial-file removal has no row that plants a different file at the path (same-inode check, mutant m06 survives); only a unit test could. Optional. (2026-12-25: fixed, PR 92, merge ec8fab27.)
- [ms-r11-text-wording-nits] status=closed@0404b78 grade=N kind=docs owner=none filed=2026-11-24 refs=bh-ms-r11 :: Index-s text: "of a K-of-N set" is not implied by BIP-93; "does not take it" vs inspect/manual "refuses it"; JSON row stream unnamed in FIX section 4. (2026-12-25: fixed, PR 92, merge ec8fab27.)
- [ms-stdin-same-file-out-asymmetry] status=closed@d220763 grade=N kind=input owner=none filed=2026-12-13 src=coordinator/agent-reports/architect-daybreak-ms1-stops-1213.md refs=ms-out-same-file-as-input repo=mnemonic-secret :: encode, split, repair and hashlock never compare stdin with --out (FIX_stdio_contract J8 D6, pin R16: `ms encode --in - --replace --out p.txt < p.txt` replaces p.txt) while decode and combine refuse it (A2, Daybreak DP5); give all six --out verbs one rule. (2026-12-25: fixed, PR 92, merge ec8fab27.)
- [ms-seedvis-d3-no-row] status=closed@1d3b55c grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M3 repo=mnemonic-secret :: FIX_seed_visible section 2 says every point is in a RED row; D3 (non-unix warning) has none (2026-12-25: closed by wording, the gap is now named; D3 still has no test. PR 92, merge ec8fab27.)
- [ms-invalidchar-debug-carries-char] status=closed@b3094e8 grade=N kind=secret owner=none filed=2026-12-07 src=agent-reports/review-build-secmn-ms-9-1206.md#n-1 repo=ms :: Debug of InvalidChar/InvalidCase still carries one input character (as the derive did; out of R1's string scope). (2026-12-25: fixed, PR 92, merge ec8fab27; ExtraChar in the review patch 42f3e61; CliError Debug remains, see ms-clierror-debug-one-char.)
- [ms-out-stream-alias-macos] status=closed@a40b531 grade=M kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=ms :: macOS: crates/ms-cli/src/out.rs:86 same_file(Endpoint::Path(path), [Stdout]) stats the --out path, so a stream-alias --out never matches stdout there; untested; fixed by io-lib-stdio-alias-identity. (2026-12-25: fixed, PR 92, merge ec8fab27; macOS job green in run 51816776183.)
- [ms-help-stdin-out-refusal] status=open grade=N kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-small-1225.md#n3 repo=mnemonic-secret :: --help of encode and repair names only the --in file, and the CHANGELOG does not record the stdin same-file refusal of encode, split, repair and hashlock.
- [ms-codec-display-comment-char] status=open grade=N kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-small-1225.md#n4 repo=mnemonic-secret :: ms-codec error.rs comment on the codex32 Display arm still says a char is echoed; it is now withheld.
- [ms-clierror-debug-one-char] status=open grade=N kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-small-1225.md#n2 repo=mnemonic-secret :: CliError Debug still carries the one invalid input character through friendly_codex32.
- [ms-printed-fix-gate-stale-rows] status=open grade=M kind=tooling owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-small-1225.md#n7 repo=mnemonic-secret :: ms-printed-commands-fix-gate.sh green mode has 11 failing rows at c1e8e057.
- [tk-repair-ms1-out-stdout-secret] status=closed@7575c31f grade=I kind=secret owner=daybreak-tk-r filed=2026-12-13 src=coordinator/agent-reports/review-daybreak-ms1-spec-r1-s2-1213.md#s2-i5 repo=mnemonic-toolkit :: mnemonic repair --ms1 --out FILE still prints the report and corrected ms1 on stdout (and corrected_chunks under --json); tk-R takes the ms-1 DP2/DP3 shapes and runs cli_repair_parity with ms-cli 0.25.0. (2026-12-25: mended by 7575c31f, released in mnemonic-toolkit 0.114.0: with --out, stdout holds no report and no ms1 and --json holds public fields only; the ms cells of cli_repair_parity match ms 0.28.0.)
- [ms-combine-note-two-strings-in-one] status=open grade=I kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-tk-importants-1225.md repo=mnemonic-secret :: ms combine with two sound shares in one argument or --in line joins them and says "share 1 of 1 holds a character that is not in the codex32 alphabet ... check that character against the share", which is false; mnemonic ms-shares combine now prints no note there.
- [ms-combine-note-two-strings-in-one] status=closed@cc6f7c88 grade=I kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/small-ms-combine-1225.md repo=mnemonic-secret :: two ms1 strings in one argument or line are refused as that, by combine and the six single-string verbs (2026-12-25: on branch fix/ms-combine-two-in-one, record after merge).
- [ms-two-strings-argv-unwarned] status=closed@def8e470 grade=I kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-combine-1225.md repo=mnemonic-secret :: an argument holding ms1 strings is warned about like a single string (2026-12-25: on branch fix/ms-combine-two-in-one, record after merge). (2026-12-25: closed at the merge commit def8e470 of pull request 93, which holds 9eb0074.)
- [ms-argv-linebreak-refusal-purge] status=open grade=M kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-combine-1225.md repo=mnemonic-secret :: a refused phrase typed with a line break gets sed recipes that leave the later history lines.
- [ms-argv-phrase-beside-ms1] status=open grade=M kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-combine-1225.md repo=mnemonic-secret :: a phrase and an ms1 string in one argument are warned, not refused.
- [ms-seedvis-d3-no-row] status=open grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-seed-visible-ms-1209.md#M3 repo=mnemonic-secret :: FIX_seed_visible section 2 says every point is in a RED row; D3 (non-unix warning) has none (2026-12-25: reopened; 1d3b55c only named the gap, D3 still has no test.)
- [ms-exit-codes-manual-lockstep] status=closed@a32c3bd2 grade=M kind=docs owner=toolkit filed=2026-11-26 src=exit-codes-final-review-M-6 repo=mnemonic-toolkit :: 43-ms.md and manual-gui 60-ms still state ms's old exit codes; line list in the full entry (2026-12-25: toolkit manuals state the new codes; also d17c7d84, b0f0e353.)
- [ms-out-writes-gate-catalog-row] status=closed@1bdce5653 grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s1.md#m2 repo=mnemonic-secret :: No coordinator scripts/catalog/mnemonic-secret.tsv row for scripts/ms-out-writes-fix-gate.sh; only the ms scripts/README.md row exists. Add the tsv row copied from that README row. (2026-12-25: coordinator catalog row is in scripts/catalog/mnemonic-secret.tsv:10.)
- [gui-ms-in-dash-help-mirror] status=closed@29e265e1 grade=M kind=docs owner=none filed=2026-12-08 src=agent-reports/review-build-in-dash-stdin-ms-1208.md repo=gui :: ms#71 makes `ms <verb> --in -` read stdin and adds "`-` reads stdin; a file named `-` is `./-`." to nine ms-cli `--in` helps; at the ms pin move that carries it, append "`-` reads stdin; a file named `-` is `./-`." to the `--in` help strings at src/schema/ms.rs:77, 187, 244, 305, 464, 519, 647, 707 (the combine one at 707 reads "Read the shares from FILE, one per line"); no test compares help text, so nothing fails if skipped. (2026-12-25: all nine --in helps in mnemonic-gui carry the sentence.)
- [tk-manual-ms1-x-is-a-character] status=closed@b0f0e353 grade=M kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/architect-ms1-walk-1214.md#ms1-w5 repo=mnemonic-toolkit :: docs/manual/src/30-workflows/31-singlesig-steel.md Step 5 gains, after "re-derive it from the seed and re-stamp.": "Never strike out a wrong character with an X: x is an ms1 character, so an X reads as an extra character. Stamp a new plate, or cover the wrong character with a mark that is no letter or digit and stamp the right one beside it; then type the plate into ms verify - to check it." (2026-12-25: toolkit 31-singlesig-steel.md Step 5 has the sentence.)
- [ms-bh1125-gui-split-hex-language] status=closed@0a9ebe44 grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r1.md#m1 repo=mnemonic-gui :: ms split in mnemonic-gui still shows --language under --hex (src/schema/ms.rs:1097 has no conditional) and its help says "ignored under --hex" (:660), while ms refuses it with exit 64. (2026-12-24: still true at ms-cli-v0.26.0.) (2026-12-25: mnemonic-gui hides --language under --hex; test ms_split_hides_language_only_for_hex.)
- [ms-codec-correct-checksum-release] status=open grade=N kind=supply owner=none filed=2026-11-25 src=BugHunt-2026-11-25-fable.md#ms1 refs=ms-bh1125-review-r2-nits repo=mnemonic-secret :: (2026-12-24: ms-cli now pins ms-codec =0.12.0 by path and the tag exists. Left: a crates.io publish of ms-codec, awaiting owner; the local index of 12-06 stops at 0.9.0.) (2026-12-25: one mend, also: add the review r1 src to this record (r1 M3 was folded into it).)
- [ms-bh1125-review-r2-nits] status=wontfix@merged-into-ms-codec-correct-checksum-release grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-mnemonic-secret-review-r2.md#nit repo=mnemonic-secret :: (1) `ms-codec-correct-checksum-release` carries grade=L (outside the I/M/N scale) and does not cite review r1, which folded r1 M3 into it; add the r1 src; (2) `ms-bh1125-gui-split-hex-language` has no companion line in mnemonic-gui's FOLLOWUPS.md (its `bh1125-gui-review-r1-residue` section), against the mirrored-companion convention; (3) the new share path in ms repair (repair.rs:161-175) inherits `ms-repair-accepts-mixed-case-with-typo`: a mixed-case damaged share is repaired (exit 4) while the same undamaged share is refused as mixed case; when that is fixed, put the case check in correct_checksum so the share path and the combine note are covered. [merged into ms-codec-correct-checksum-release]
- [ms-argv-refusal-says-proc-closed] status=closed@3aeed4df grade=I kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: the refusal for a secret on argv says /proc/$PID is closed to other UIDs; cmdline stays mode 0444 and any user can read the secret (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-inspect-share-ignores-hrp] status=closed@3aeed4df grade=M kind=input owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: `ms inspect` says "OK: K-of-N share (would combine: needs 2 shares)", exit 0, for a share with another prefix (`cl12testagys8lu7cdxlpcmqu3wx5pppqcdmpcc6498ur49l8l`); combine, decode and repair refuse it (wrong HRP, exit 2). `share_reasons` (cmd/inspect.rs:135) lacks the `wrong-hrp` check that `analyze` (:215) has. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-repair-long-gap-text-says-uncorrectable] status=closed@3aeed4df grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: 9 to 13 unreadable characters in a row: `ms repair` prints "uncorrectable: ... up to 8 characters marked '?'", exit 2, but BIP-93 says the code corrects up to 13 consecutive erasures. A person may throw away a plate that can be recovered; say that the plate is still good and that `ms` does not do this repair, or do it. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-combine-short-share-too-many-errors] status=closed@3aeed4df grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: A share with one character missing: `ms combine` notes "with more errors than `ms repair` can correct", though one character fixes it; `ms repair` names the length for the same share. The text is pinned by SPEC_daybreak_ms1 1.15 and T74, so changing it needs a ruling. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-combine-damaged-share-not-told-to-omit] status=closed@3aeed4df grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: Three shares of a 2-of-3 set, one damaged: `ms combine` exits 2 and offers only `ms repair`, which gives an unverified guess. The other two shares alone recover the secret; the note does not say to leave the damaged share out. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-env-name-echoed] status=closed@3aeed4df grade=N kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: `derive --passphrase @env:<text>` prints a rejected name back (passphrase_input.rs:485,499), so a passphrase typed there by mistake reaches the terminal or a log; the manual says an error never prints a rejected argument. The error also omits the rule (capitals, digits, `_`), so a valid lowercase variable is refused without a reason. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-encode-capital-word-language-hint] status=closed@3aeed4df grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/deep-read-ms-1225.md repo=mnemonic-secret :: A right phrase whose first word has a capital (phone keyboards add one) is refused with "did you pick the right --language?"; the error does not name the capital. The toolkit manual does. (2026-12-25: mended, mnemonic-secret pull request 94, merge 3aeed4df.)
- [ms-verify-derive-capital-word-language-hint] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-deep-read-1225.md repo=mnemonic-secret :: `ms verify --phrase` and `ms derive --phrase` still answer a capital in a phrase word with "did you pick the right --language?" (run at 6e098a5, exit 2); item 7 changed `encode` and `split` only.
- [ms-env-name-all-capitals-printed] status=open grade=N kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-deep-read-1225.md repo=mnemonic-secret :: A passphrase of capitals, digits and `_` typed after `@env:` passes the name rule and is printed by "env-var X referenced by sentinel is not set" (passphrase_input.rs:513, exit 32).
- [ms-spec-kofn-inspect-share-exceptions-stale] status=open grade=M kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-deep-read-1225.md repo=mnemonic-secret :: design/SPEC_ms_v0_2_kofn.md line 93 lists two cases where `inspect` fails a share and says "exit 0"; a wrong prefix is now a third, and the exit code is 2.
- [ms-combine-long-gap-share-not-told-to-keep] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-deep-read-1225.md repo=mnemonic-secret :: A share with 9 to 13 unreadable characters in a row: `ms combine` notes only "with more errors than `ms repair` can correct", while `ms repair` says that the plate may still be recoverable and to keep it. Print the sentence of `ms repair` after `note: share <i> of <n>: `, as is done for a wrong length.
- [ms-encode-in-capital-hex-note] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-deep-read-1225.md repo=mnemonic-secret :: `ms encode --in FILE` with a capital in a phrase word prints the note about hex entropy before the error that names the capital; the note does not apply there (cmd/encode.rs, phrase_parse_error is called first).
- [prerelease-ms-b-n2] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/prerelease-ms-B-1225.md repo=mnemonic-secret :: ms encode --out does not say that it wrote the file.
- [prerelease-ms-b-n5] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/prerelease-ms-B-1225.md repo=mnemonic-secret :: a bad command line under --json is answered in plain text.
- [prerelease-ms-b-n8] status=open grade=N kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/prerelease-ms-B-1225.md repo=mnemonic-secret :: a comment in release.yml near line 243 says the guard refuses ms1 on argv; it warns. For the CI batch.
- [prerelease-ms-b-n9] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/prerelease-ms-B-1225.md repo=mnemonic-secret :: a valid 12-word seed phrase is taken as a hashlock phrase without a question.
- [ms-leftover-bits-other-verbs] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-batch-1225.md repo=mnemonic-secret :: repair, derive and hashlock (from a card) do not say that the left-over bits of a card are not 0; the ruling names decode, inspect, verify and combine.
- [ms-codec-next-release-number] status=open grade=M kind=supply owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-batch-1225.md repo=mnemonic-secret :: ms-codec has new public items (leftover_bits, combine_shares_with_leftover_bits, a field of InspectReport) and other error texts, and WrongHrp.got is empty for a string without a 1; both crates need new numbers at the release (ms-cli pins =0.12.1).
- [ms-combine-bad-share-two-answers] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-batch-1225.md repo=mnemonic-secret :: for a share with too many errors ms combine notes "more errors than `ms repair` can correct" and then ends with "ms repair --ms1 - may fix it".
- [ms-leftover-bits-other-verbs] status=closed@eeffb873 grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-ms-batch-1225.md repo=mnemonic-secret :: repair, derive and hashlock (from a card) do not say that the left-over bits of a card are not 0; the ruling names decode, inspect, verify and combine. (2026-12-25: built in coordinator/agent-reports/review-ms-batch-1225.patch.)
- [ms-hashlock-slow-paste-reaches-shell] status=open grade=M kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: `ms hashlock` at a prompt waits 0.1 s for the rest of a paste. With a gap of 150 ms or more between two lines the first line alone is hashed (exit 0) and the second goes to the shell. As before pull request 95.
- [ms-derive-ways-out-two-passphrase-channels] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: The refusal of `ms derive --passphrase X` prints a line with `--passphrase-stdin` and then says to give `--passphrase @env:VAR` again; both together end with exit 64. Leave the passphrase out of the left-out line when a printed line carries it.
- [ms-derive-hex-passphrase-ways-out] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: The refusal of `ms derive --hex - --passphrase X` prints the lines for a phrase, not one for hex.
- [ms-hashlock-seed-phrase-not-warned] status=open grade=M kind=input owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: A BIP-39 seed phrase given to `ms hashlock --hashlock-phrase-stdin` is hashed with exit 0 and no word that it is the seed of a wallet; the refusal of the same words as an argument sends the holder there.
- [ms-left-out-line-missing-options] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: The line of left-out options does not name `--separator`, `--replace`, `--no-engraving-card` and `--phrase-looks-like-digest-ok`. Nothing wrong comes of it: a refusal or another layout.
- [ms-repair-ms1-words-called-a-card] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: Seed words or hex after `ms repair --ms1` are refused as "an ms1 string".
- [ms-format-text-writer-recipe] status=open grade=N kind=docs owner=none filed=2026-12-25 src=coordinator/agent-reports/review-ms-batch-1225.md repo=mnemonic-secret :: design/SPEC_ms1_format.md has a reader but no steps for a writer: how to make the 13 checksum characters and a share follows only from section 5 and BIP-93.
- [ms-vendor-freshness-git-branches-idle] status=wontfix@obsolete-note-only grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-ms42-s2.md#m4 repo=mnemonic-secret :: vendor-freshness.test.sh now reports 13 passed, 11 skipped (vendor-git-sources.txt is comment-only), so the git-source branches of vendor-freshness.sh are no longer exercised in ms CI. Note only. (2026-12-31: obsolete: a note only; no git source is pinned, so those branches have nothing to check)
- [ms-md-printed-comment-zsh] status=open grade=M kind=ux owner=none filed=2026-12-31 src=review-c16-md-mk-ms-1231 repo=mnemonic-secret :: ms prints remedy lines of the form `command   # comment`; pasted whole into an interactive zsh (macOS default) the comment is passed as arguments and the command fails. Put the comment on its own line.
- [ms-decode-question-mark-no-pointer] status=open grade=N kind=ux owner=none filed=2026-12-31 src=review-final-heir-1231 repo=mnemonic-secret :: `ms decode` of a plate with `?` says "invalid character '?'" and does not name `ms repair --ms1 -`, which fills up to eight such places.
- [ms-argv-linebreak-refusal-purge] status=closed@b1c049ef grade=M kind=secret owner=none filed=2026-12-25 repo=mnemonic-secret :: a refused phrase typed with a line break: the refusal says that bash and zsh keep the command on more than one line, and to delete every one of them. (2026-12-28: done.)
- [ms-combine-gap-note-wording] status=closed@f3d2621c45ba76f8c16e9343e16f8a389a24f354 grade=N kind=ux owner=none filed=2026-12-31 src=coordinator/agent-reports/review-c13-md-ms-1231.md repo=ms :: The long-gap note of ms combine says the same as the sentence of ms repair in other words. The row asked for repair's sentence. (2026-12-31: done; both print one shared sentence.)
- [ms-windows-out-two-permission-notes] status=open grade=M kind=ux owner=none filed=2026-12-31 src=coordinator/agent-reports/raise-io-lib-020-1231.md repo=ms :: On Windows a write with --out prints both the library's line "Warning: owner-only file permissions cannot be enforced here. Use a private destination." and ms's own note on the rights of the folder; kept on purpose for now.
- [ms-own-stream-alias-helpers] status=open grade=N kind=tooling owner=none filed=2026-12-31 src=coordinator/agent-reports/raise-io-lib-020-1231.md refs=io-lib-stdio-alias-identity repo=ms :: ms keeps its own copy of the stream-alias helpers, while mnemonic-io-lib 0.2.0 offers names_stdio_stream and also asks the kernel about symlinks.
