//! cc1205 ms low-5 (cc1205-ms4-bip39-zeroize-feature): ms-cli builds bip39
//! with its `zeroize` feature, so a dropped `Mnemonic` scrubs its word indices.
//! Compile-time row: without the feature this file does not build.

fn needs_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}

#[test]
fn cc1205_ms4_bip39_zeroize_feature_mnemonic_is_zeroize_on_drop() {
    needs_zeroize_on_drop::<bip39::Mnemonic>();
}
