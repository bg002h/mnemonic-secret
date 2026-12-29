# Release process

This repository has two crates with tags of their own:

- **`ms-cli`** (the program `ms`), tag `ms-cli-vX.Y.Z`. The tag makes a GitHub release with signed downloads. It is **not** published to crates.io.
- **`ms-codec`** (the library), tag `ms-codec-vX.Y.Z`. The tag makes no downloads. It is published to crates.io only when a program needs it from there.

A pushed tag is not moved and not deleted. If a release is bad, mend it and release the next number.

## Before the tag

1. **Numbers.** Set the new version in `crates/ms-codec/Cargo.toml` and `crates/ms-cli/Cargo.toml` (see "Versioning policy"). `ms-cli` pins `ms-codec` by exact version: move that pin too. Run `cargo build`, and `cargo update --workspace --manifest-path fuzz/Cargo.toml`, so that `Cargo.lock` and `fuzz/Cargo.lock` follow. Put the new numbers in the status line of `README.md` and in the install lines of `crates/ms-cli/README.md`.
2. **CHANGELOG.** Give the `[Unreleased]` entries a header with the crate, the number and the date, such as `## ms-cli [0.28.0] — 2026-12-24`.
3. **MIGRATION.md.** Add a section when the format or the API changes for a user or a consumer.
4. **Test vectors.** When a file in `crates/ms-codec/tests/vectors/` changed, write its new SHA-256 in the CHANGELOG entry. Any change that alters the SHA-256 is a breaking change of `ms-codec` and asks for `0.X+1.0`. (This rule was item 1 until 2026-12-29.)
5. **Reviews.** No open critical or important finding on anything that goes into the release.
6. **Manual.** The `ms` chapter of the manual (`docs/manual/src/40-cli-reference/43-ms.md` in `mnemonic-toolkit`) and the `ms` schema in `mnemonic-gui` match the new flags and texts.
7. **CI.** Every required check is green on the exact commit that gets the tag, and that commit is on `master`.

## Tag and signatures (`ms-cli`)

8. **Tag.** Push `ms-cli-vX.Y.Z` on that commit. Two workflows start: `man-release` (Linux programs and man pages) and `release` (macOS and Windows programs). Both sign their checksum files with the release key, and upload no program without that signature. They upload in parts, so the release can be seen while it is incomplete.
9. **Wait** until both have ended green. When one fails, tell the maintainer: part of the release may already be there.
10. **Check the signatures yourself**, on a computer with `gh` and `minisign`, before anything points to the release. With the number of the release in `V`:

    ```sh
    V=X.Y.Z
    cd "$(mktemp -d)"
    gh release download "ms-cli-v$V" --repo bg002h/mnemonic-secret
    for s in x86_64 aarch64 portable; do
      minisign -Vm "SHA256SUMS.$s" -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5 \
        && sha256sum -c "SHA256SUMS.$s" || echo "STOP: SHA256SUMS.$s"
    done
    grep source_commit PROVENANCE.*.txt
    git ls-remote https://github.com/bg002h/mnemonic-secret "refs/tags/ms-cli-v$V" "refs/tags/ms-cli-v$V^{}"
    ls
    ```

    All of this must hold:
    - three times `Signature and comment signature verified`, and the trusted comment names `ms-cli-v` with this number;
    - `OK` for five archives: two for Linux, two for macOS, one for Windows. No line says `STOP`;
    - the two `source_commit` lines name the commit of the tag (the line that ends in `^{}`, or the only line when the tag has none);
    - 14 files: the five archives, `ms-man.tar.gz`, the three `SHA256SUMS` files, their three `.minisig` files and two `PROVENANCE` files. `ms-man.tar.gz` is in no checksum file;
    - `ms --version` from the archive for this computer prints the number.
11. **If one of them does not hold, stop.** Do not move an installer, a pin or a README to this release, and tell the maintainer.
12. **Consumers.** Then move the pins that name the release: the installer of `mnemonic-toolkit` and the pinned tag in `mnemonic-gui`. Note what a sibling repository has to do in `design/FOLLOWUPS.md`, here and there.

**Starting a workflow by hand can sign, and can publish.** Start one only with the maintainer's word.

| workflow | started on a branch | started on an `ms-cli-v` tag |
|---|---|---|
| `man-release` | signs with the real release key, uploads nothing | signs, and replaces the files of that release |
| `release`, no input | only builds | signs, and replaces the files of that release |
| `release` with `sign_dry_run` | signs, uploads nothing | signs, uploads nothing |
| `release` with `tag` | signs, and replaces the files of the release named | the same |

## crates.io

**`ms-cli` is not published there.** Versions 0.3.0 to 0.14.0 are from before this rule and are not maintained. They are to be yanked, and no newer one is added.

**`ms-codec`** is published only with the maintainer's word for that version, because a publish cannot be undone:

13. Push the tag `ms-codec-vX.Y.Z` first. Then, in a clean checkout of the tag (`git worktree add ../ms-codec-publish ms-codec-vX.Y.Z`):

    ```sh
    cargo publish -p ms-codec --locked --dry-run
    cargo publish -p ms-codec --locked
    ```

    Never use `--allow-dirty`. Then look at `https://crates.io/api/v1/crates/ms-codec` as in step 14, and write the version and the time into the CHANGELOG entry.

**Old versions, at every release of either crate:**

14. List what is there:

    ```sh
    for c in ms-cli ms-codec; do
      curl -sSf -A ms-release-check "https://crates.io/api/v1/crates/$c" \
        | jq -r '.versions[] | "\(.crate) \(.num) yanked=\(.yanked)"'
    done
    ```

    - There are 17 `ms-cli` lines or more, and every one says `yanked=true`. No lines means that the question failed.
    - For `ms-codec`: list the versions that nobody should start with any more.
    - Tell the maintainer which versions are left, and yank them with their word: `cargo yank --version X.Y.Z ms-cli` (or `ms-codec`). Yanking deletes nothing: a program whose `Cargo.lock` names the version still builds, and `cargo yank --undo` takes it back.

## Versioning policy

- `ms-codec` follows SemVer with the pre-1.0 breaking-change axis convention: `0.X+1.0` is breaking; `0.X.Y+1` is non-breaking.
- The `Tag` constant set (`Tag::SEED`, `Tag::ENTR`, `Tag::XPRV`, …) is SemVer-stable from v0.1.0. Adding tags is minor; removing or renaming is major.
- `Payload` and `InspectReport` are `#[non_exhaustive]` from v0.1.0 — adding variants/fields is minor; removing the attribute would be major.
- MSRV bumps follow md-codec's MSRV in lockstep, never lead.
