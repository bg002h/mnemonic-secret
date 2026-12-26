//! The test vectors of BIP-93 as it stands since 2026-08-26 (bitcoin/bips commit 5117f583, sha256 of
//! the text c847c6e513b64ee6ab10975690757d64a875f77c0e75866a86b733f3985784ec). `tests/bip93_inline_vectors.rs` holds those of the text before it.
//!
//! The strings with the prefix `ms` in `<code>` marks, in the order of the text. BIP-93 now gives `ms`
//! to BIP-32 master seeds alone; ms1 keeps the prefix with other contents, so what matters here is that
//! no string of that format, sound or not, is read as an ms1 card.

use ms_codec::codex32::Codex32String;
use ms_codec::{combine_shares, decode, decode_with_correction, inspect};

const VALID: &str = include_str!("data/bip93-2026-08-26.valid");
const INVALID: &str = include_str!("data/bip93-2026-08-26.invalid");

#[test]
fn no_vector_of_the_present_bip93_is_read_as_an_ms1_card() {
    assert_eq!((VALID.lines().count(), INVALID.lines().count()), (36, 55));
    for s in VALID.lines().chain(INVALID.lines()) {
        assert!(decode(s).is_err(), "{s}");
        // Repair changes at most four characters, so it could reach a card from a damaged string.
        assert!(decode_with_correction(s).is_err(), "{s}");
    }
}

#[test]
fn the_vendored_codex32_takes_every_valid_vector() {
    for s in VALID.lines() {
        let c = Codex32String::from_string(s.to_string()).unwrap_or_else(|e| panic!("{s}: {e:?}"));
        assert_eq!(c.to_string(), s);
        assert!(inspect(s).is_ok(), "{s}");
    }
}

/// The shares of vectors 2 and 3 are of master seeds; combining them gives no ms1 secret.
#[test]
fn the_share_sets_of_the_present_bip93_are_refused() {
    for (id, k) in [("NAME", 2), ("cash", 3)] {
        let shares: Vec<String> = VALID
            .lines()
            .filter(|s| &s[4..8] == id && !s[8..9].eq_ignore_ascii_case("s"))
            .map(str::to_string)
            .collect();
        assert!(shares.len() >= k, "{id}");
        assert!(combine_shares(&shares[..k]).is_err(), "{id}");
        assert!(combine_shares(&shares).is_err(), "{id}");
    }
}
