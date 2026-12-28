//! **P2 row 4's gate (b) — the pinned rev carries every item `ms` adopts.**
//!
//! The retracted gate for this row was *"`git ls-tree -d origin/master crates/`
//! names `crates/mnemonic-io-lib` — it does not today"*. It did, and it did
//! before the plan was merged, so that assertion could never have failed
//! (R0 round 0's I-1). **This is the failure the retracted gate was reaching
//! for and could not express:** a rev that predates any adopted item does not
//! compile here.
//!
//! `ms` takes `write::write_private`, `write::same_file` and `write::Endpoint`;
//! its tests take `fd::mode_of` too. They are named below; the declines are
//! asserted by `tests/the_decline.rs`.
//!
//! The items are USED rather than merely imported. An `#[allow(unused_imports)]`
//! `use` line compiles against a crate whose function signatures have all
//! changed, so it would pin the module PATHS and nothing about their contracts.

use mnemonic_io_lib::{
    fd::mode_of,
    write::{same_file, write_private, Endpoint},
};

/// Every adopted item resolves, is callable, and behaves as the boundary
/// section says it does.
#[test]
fn the_four_adopted_items_are_present_and_callable_at_the_pinned_rev() {
    // `write_private` -- the whole of the 0600 `--out`.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("card.ms1");
    write_private(&p, b"ms10entrs\n").expect("write_private must write");
    assert_eq!(std::fs::read(&p).unwrap(), b"ms10entrs\n");

    // `fd::mode_of` -- the `--out` post-write assertion. Its contract is the
    // RAW mode, not a verdict, which is what makes it usable for a 0600 check.
    let md = std::fs::metadata(&p).unwrap();
    assert_eq!(
        mode_of(&md),
        Some(0o600),
        "write_private must create owner-only, and mode_of must report the raw mode"
    );

    // `same_file` and `Endpoint` -- the `--out` alias refusals. It answers with
    // the index of the input that is the output's file.
    let other = dir.path().join("other.ms1");
    assert_eq!(
        same_file(
            Endpoint::Path(&p),
            &[Endpoint::Path(&other), Endpoint::Path(&p)]
        ),
        Some(1)
    );
    assert_eq!(
        same_file(Endpoint::Path(&p), &[Endpoint::Path(&other)]),
        None
    );
}
