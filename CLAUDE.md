# CLAUDE.md — ms1 (`mnemonic-secret`) repo notes for Claude Code sessions

This file is auto-loaded by Claude Code when starting a session in this repository.

@AGENTS.md

## Known hazards

- **Dispatch by payload kind (ms-codec, ms-cli).** Entr, Mnem and Preimage are distinct payload kinds; recovery code must dispatch on the kind. A hashlock preimage is not mnemonic entropy.
- **Language and passphrase (ms-cli).** A Mnem card carries its BIP-39 wordlist language on the wire and that byte is authoritative (`--language` is advisory for it); an Entr card carries none. The same entropy under two wordlists is two different wallets. The BIP-39 passphrase is supplied separately and is never part of the card.
- **Corrected versus verified (ms-cli repair).** A BCH-corrected ms1 is an unverified candidate, not a recovered wallet: a substitution correction can alias to a different valid seed undetectably. Never report repair success as verification.
- **Secret buffers (ms-codec).** Payload redacts Debug and wipes on drop. Borrow its data or use `into_entropy()` or `into_preimage()` for a wiping owner. Keep the wire language when extracting seed bytes. Wipe independent copies and encoded strings separately.
- **Consumer pins (ms-codec).** The toolkit, mnemonic-engrave and mnemonic-refugium each pin ms-codec independently (by version or git rev). Audit their locks before promising consumer support for an API or wire change.
- **GUI mirror (ms-cli).** A flag change in ms-cli also updates mnemonic-gui's ms schema mirror (and its pinned-upstream tag), in addition to the toolkit manual chapter required below.

## Project at a glance

`ms1` is the third sibling in the m-format family — a Bitcoin BIP-style backup format for **secret material**. HRP `ms`. Unlike the sibling `md1` (HRP `md`, repo `bg002h/descriptor-mnemonic`) and `mk1` (HRP `mk`, repo `bg002h/mnemonic-key`) which fork BIP-93's BCH plumbing locally with HRP-mixed per-format target residues, ms1 adopts **BIP-93 codex32 directly** via a vendored copy of Andrew Poelstra's `rust-codex32` (CC0, vendored inline at `crates/ms-codec/src/codex32/`; not a crates.io dependency, see `Cargo.toml:12-14` and `crates/ms-codec/Cargo.toml:16-17`). The three formats engrave together as a coherent backup bundle: md1 = template/policy, mk1 = xpubs, ms1 = secret. v0.1 was single-string (BIP-93 threshold = 0); K-of-N share encoding shipped in v0.2 (`encode_shares` / `combine_shares`; `ms split` / `ms combine`).

**v0.1 payload scope** (narrowed by r6 BRAINSTORM amendment after pre-SPEC spike, 2026-05-03; later releases added `mnem` 0x02 and the hashlock `preimage` 0x03, see `MIGRATION.md`): v0.1 emitted **BIP-39 entropy only** (16/20/24/28/32 B). Direct `seed` (64-B BIP-32 master seed) and `xprv` (78 B) payloads are reserved-not-emitted in v0.1 because they overflow BIP-93 codex32's length brackets when prepended with the v0.2-migration prefix byte; they stay deferred (reserved-not-emitted); a later release must design BCH framing outside BIP-93's brackets. The BIP-32 master seed backup use case is preserved via the routing `BIP-39 seed phrase → entropy → ms1 entr → engrave → recover → BIP-39 mnemonic → PBKDF2 → master seed`. See `design/BRAINSTORM_ms_v0_1.md` §"Wire-format spike findings" and FOLLOWUPS handle `ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility` for the discovery record.

## Active work

- **Plan:** [`design/IMPLEMENTATION_PLAN_ms_v0_1.md`](design/IMPLEMENTATION_PLAN_ms_v0_1.md) (written)
- **SPEC:** [`design/SPEC_ms_v0_1.md`](design/SPEC_ms_v0_1.md) — wire-format spec, payload semantics, v0.1 → v0.2 migration contract
- **BRAINSTORM:** [`design/BRAINSTORM_ms_v0_1.md`](design/BRAINSTORM_ms_v0_1.md) — 5-question rationale chain anchoring the SPEC's design decisions
- **MIGRATION:** [`MIGRATION.md`](MIGRATION.md) — per-release wire and API migrations (v0.1 scope, v0.2 K-of-N shares, v0.8 hashlock preimage, v0.9, v0.10)
- **FOLLOWUPS:** [`design/FOLLOWUPS.md`](design/FOLLOWUPS.md) — deferred items + cross-repo coordination
- **Plan-mode meta-plan (out-of-tree):** `/home/bcg/.claude/plans/c-ultimately-what-we-quirky-avalanche.md` — converged at r5 after 5 reviewer rounds; treats this repo's SPEC + IMPLEMENTATION_PLAN as the canonical artifacts

## Workflow conventions

- **Default to ultracode (multi-agent orchestration) — refined policy** (2026-06-17, after an architect panel; verdict: keep default-ON, refine per-phase). Standing user directive, project-wide across the m-format constellation + seedhammer fork; does NOT require the per-turn `ultracode` keyword. **Default ON for every *substantial* task; token cost is not a constraint.** Trivial one-line/mechanical edits, version bumps, and plain Q&A run solo. **Per-phase pattern:** (1) **research/recon** — fan out parallel subagents; any agent handling **external protocol facts** (BIP-39, BCH/codec semantics, NDEF, RP2350 OTP, SDK behavior) MUST verify them against **authoritative source text**, not just the draft doc (guards against false-consensus on plausible-but-wrong facts — the "1 valid last word" class). (2) **design/spec/plan** — single author + the mandatory R0 loop. (3) **implementation** — a *single* subagent executes the GREEN plan in a worktree (NOT parallel re-implementations); TDD. (4) **post-implementation** — a **mandatory, non-deferrable** independent adversarial execution review over the whole diff (R0 = plan correctness; this catches implementation-introduced regressions TDD misses). (5) if Agent-API dispatch fails mid-session, **flag it explicitly** and defer the formal review to API recovery — never silently substitute inline self-review. Composes with — does not replace — the R0 gate; verbatim agent reports persist to `design/agent-reports/`.

The user established this workflow on md1 v0.6 / v0.7 and applied it consistently to mk1 v0.1 and now ms1. The full convention is recorded in the user's auto-memory; the load-bearing parts:

1. **Per-phase opus review.** After each phase commit, dispatch a `superpowers:code-reviewer` (or equivalent) subagent with `model: opus` to verify the work.
2. **Convergence loop.** Iterate brainstorm/spec/plan/per-phase reviews until a round returns no critical or important findings — only nits and affirmations terminate the loop. Single-pass reviews miss issues.
3. **Save per-implementation-phase reports to disk** at `design/agent-reports/<filename>.md`. **Brainstorm/spec/plan/final-completion reports stay in conversation transcript** — do *not* persist them to disk per the 2026-05-03 refinement.
4. **Apply critical / important findings inline.** Should-address items get fixed before moving to the next phase, in a follow-up commit.
5. **Collect deferred items in `design/FOLLOWUPS.md`** at the appropriate tier.
6. **TDD per phase.** Tests land before impl within each task; `#[ignore]`-marked scaffolds in earlier phases get un-ignored when their code path lands.
7. **Parallel tool calls** for independent operations.
8. **Per-phase commit cadence:** feature commit + fixup commit (after review). Sometimes a third nit-cleanup commit.
9. **Terse code and doc-comments.** Short doc-comments, no narrative module prose.

## Manual coverage

The end-user manual for the m-format constellation lives in the sibling `bg002h/mnemonic-toolkit` repo at `docs/manual/`. The manual mirrors all four CLIs (`mnemonic`, `md-cli`, `ms-cli`, `mk-cli`) verbatim — `ms-cli`'s mirror chapter is `docs/manual/src/40-cli-reference/43-ms.md`. **Any flag/API change to `ms-cli` in this repo must update that chapter in lockstep with the implementing PR.** The manual's `tests/lint.sh flag-coverage` step gates on missing flags. See `design/FOLLOWUPS.md` entry `manual-cli-surface-mirror` for the canonical record; primary entry lives in the toolkit repo.

## Cross-repo coordination

Four-way star: `descriptor-mnemonic` (md1) ↔ `mnemonic-key` (mk1) ↔ `mnemonic-secret` (ms1) ↔ `mnemonic-toolkit`.

- Follow-up items affecting another sibling are mirrored: a primary entry in this repo's `design/FOLLOWUPS.md` at tier `cross-repo`, a companion entry in the affected sibling's tracker. Both entries cite each other.
- The `mc-codex32` shared-crate extraction plan (originally gated on "md+mk both at v1.0 with cross-validated vectors") was **retired 2026-05-03**: ms1 uses `rust-codex32` directly, and md1↔mk1's HRP-mixed BCH isn't upstreamable to it. md1↔mk1 BCH stays forked; the *pattern* will be documented in a future cross-repo `PATTERNS.md`. See cross-repo `FOLLOWUPS.md` entry `mc-codex32-extraction-retired-2026-05-03` in either sibling repo.

## Dependencies

- `codex32` is **vendored**, not a crates.io dependency (CC0, Andrew Poelstra's `rust-codex32` v0.1.0, vendored inline in Cycle-B, shape A). Source: `crates/ms-codec/src/codex32/` (`mod.rs`, `field.rs`, `checksum.rs`, `LICENSE`); there is no `codex32` entry in any `Cargo.toml` (see the comment at `Cargo.toml:12-14` and `crates/ms-codec/Cargo.toml:16-17`). Consumers reach it as `ms_codec::codex32::`. The upstream README describes the crate as "pretty rough" and slated for a rewrite around `rust-bech32`. All payload semantics live in `ms-codec`, not in `codex32`. Direct uses of `crate::codex32` are in `envelope.rs`, `decode.rs`, `error.rs`, `inspect.rs` and `shares.rs` under `crates/ms-codec/src`.
- MSRV `1.85` — matches md-codec; do not lead, follow the family's MSRV pin.

## Practical tips

- `cargo nextest run --locked` runs the workspace tests; nextest does not run doc-tests, so run `cargo test -p ms-codec --doc` as well.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are CI gates.
- The v0.1.0 release entry (root `CHANGELOG.md`, "Wire-format SHA pin") records the SHA-256 of the `crates/ms-codec/tests/vectors/v0.1.json` corpus (`f8d671f5…`), per `design/RELEASE_PROCESS.md`. That digest describes the v0.1.0 corpus only: the corpus changed in ms-codec 0.1.1 (+4 vectors) and now hashes to `6348e00e…`.

## Pushing `master` — agents stage, the maintainer may not have to

**A required status check binds to a COMMIT SHA, not a branch.** So a commit
pushed straight to `master` carries no check when branch protection is evaluated:
it reports "expected", and the push is **bypassed** rather than satisfied. That
is a chicken-and-egg in the rule, not a lapse. `strict: false` is what makes it
fixable — GitHub asks only whether the commit carries a *passing context*, so let
the SHA earn one first:

```sh
git push origin master:refs/heads/ci/staging     # builds this exact SHA
gh run watch <id> --repo bg002h/mnemonic-secret  # wait for ALL FOUR contexts
git push origin master                           # no bypass message = satisfied
git push origin --delete ci/staging
```

**Four contexts are required here, and all four must pass**: `test
(ubuntu-latest)`, `clippy`, `test (ms-codec)`, `clippy (ms-codec)`. That is a
different set from sibling repos — `mnemonic-key` requires one context and
`mnemonic-engrave` requires `test (rust + go)`, so copying either block here
would wait on checks that never report.

**The push-side `paths:` filter was dropped on 2026-08-15**, making the push
trigger mirror the PR trigger. Its old rationale — *"docs-only direct pushes to
master are covered by admin bypass"* — is still true for the maintainer and false
for automation, which may not bypass: a path-filtered push wedges an agent
exactly as it wedged docs-only PRs, because the staged SHA never builds and never
earns its four contexts. Running the full matrix on a docs-only push is green
(unchanged code).

**The asymmetry is deliberate** (ruled 2026-08-15: *"You are not permitted to
bypass, but I am."*). `enforce_admins` is `false` here on purpose — it is the
maintainer's own escape hatch, and **it is not to be flipped**. The no-bypass
rule binds **automation**: an agent uses the staging path above every time, and
reports a "Bypassed rule violations" message as a failure rather than papering
over it.

## Parallel execution — this machine has 24 CPU cores

**Standing directive (2026-08-19): consider parallel execution for ALL tests,
cache generation and long calculations.** The defaults use almost none of the
box. Measured constellation-wide the same day: **824s → 204s (~4×)**.

- **Rust — `cargo nextest run --locked`**, not `cargo test`. `cargo test` runs
  each test *binary* serially; nextest spreads them over all cores. Per-repo
  measurements: mnemonic-toolkit 256s→49s, descriptor-mnemonic 40s→27s,
  mnemonic-engrave 33s→16s, mnemonic-secret 2s→0.3s. `cargo-nextest` 0.9.140 is
  installed.
- **Go — shard the package.** `-parallel` does NOTHING unless tests call
  `t.Parallel()`; the fork's `gui` package has 886 test funcs and zero of them.
  `mnemonic-engrave/scripts/gui-shard-test.sh <pkg> 24` took `./gui/` from 493s
  to 112s. It enumerates its partition from `go test -list` and **asserts the
  union is exhaustive before running**, so it cannot silently drop a test — any
  replacement must do the same.
- **Long independent work** — cache/corpus generation, fixture derivation, batch
  rendering — is a candidate too. Ask whether it is CPU-bound and independent
  before running it in a loop.

**Speed WITHOUT dropping debug_assertions.** Do NOT reach for `--release` to
speed tests up — it drops `debug_assertions` and overflow checks, so mutation
tests and invariant panics stop detecting things while still reporting green.
Raise the optimisation level instead and keep them:

```toml
[profile.test]
opt-level = 2

[profile.dev]
opt-level = 2
```

`debug-assertions` defaults to **true** on both profiles, so this is pure gain.
Measured on descriptor-mnemonic: execution **25.4s → 0.765s**, versus 0.775s for
`--release` — the same speed, with the checks intact. Verified empirically, not
inferred: at `opt-level = 2` both `cfg!(debug_assertions)` and an
`attempt to add with overflow` panic still fire. Cost is a slower first build of
dependencies, cached thereafter.

**Check what `/tmp` is before building there.** On this box it is a 32 GB tmpfs,
and a scratch worktree's `target/` filled it and killed a running test.

**Never run the same suite twice** to collect counts and failures separately.
Capture once to a file, then grep it — otherwise every measurement costs double.
