//! Daybreak ms-1 (design/SPEC_daybreak_ms1.md, test file K): owned secret buffers and codec errors.

use ms_codec::{encode, Payload};
use zeroize::Zeroizing;

/// T29 (spec 1.4), plan row P1-01. Mutants: `derive(Debug)` kept on `Payload`; only Entr redacted;
/// a length printed.
#[test]
fn private_types_have_structural_debug_only() {
    let entr = Payload::Entr(vec![170; 16]);
    assert_eq!(
        format!("{entr:?}"),
        r#"Payload { kind: Entr, bytes: "[REDACTED]" }"#
    );
    let mnem = Payload::Mnem {
        language: 1,
        entropy: vec![170; 16],
    };
    assert_eq!(
        format!("{mnem:?}"),
        r#"Payload { kind: Mnem, bytes: "[REDACTED]" }"#
    );
    let preimage = Payload::Preimage(Zeroizing::new([170; 32]));
    assert_eq!(
        format!("{preimage:?}"),
        r#"Payload { kind: Preimage, bytes: "[REDACTED]" }"#
    );
    for value in [entr, mnem, preimage] {
        for text in [
            format!("{value:?}"),
            format!("{value:#?}"),
            format!("{:?}", Ok::<_, ()>(value.clone())),
        ] {
            assert!(!text.contains("170"), "{text}");
            assert!(text.contains("REDACTED"), "{text}");
        }
        // The codex32 `Parts` view of the card the value encodes.
        let wire = encode(value.kind().single_tag(), &value).unwrap();
        let string = ms_codec::codex32::Codex32String::from_string(wire.clone()).unwrap();
        let parts = string.parts();
        for text in [format!("{parts:?}"), format!("{parts:#?}")] {
            assert!(text.contains(r#"data: "[REDACTED]""#), "{text}");
            assert!(!text.contains(&wire[9..17]), "{text}");
        }
    }
}

/// T30 (spec 1.5), plan row P1-02. Mutants: `into_entropy` returns the bytes only; copies the buffer
/// (the pointer changes); `Some((bytes, Some(0)))` for Entr.
#[test]
fn transferring_mnemonic_entropy_preserves_the_wiping_allocation() {
    fn wiping<T: zeroize::ZeroizeOnDrop>() {}
    wiping::<Payload>();

    let entr = Payload::Entr(vec![9; 16]);
    let ptr = entr.as_bytes().as_ptr();
    assert!(entr.clone().into_preimage().is_none());
    let (bytes, language) = entr.into_entropy().unwrap();
    assert_eq!(ptr, bytes.as_ptr());
    assert_eq!(bytes.as_slice(), &[9; 16]);
    assert_eq!(language, None);

    let mnem = Payload::Mnem {
        language: 1,
        entropy: vec![9; 16],
    };
    let ptr = mnem.as_bytes().as_ptr();
    assert!(mnem.clone().into_preimage().is_none());
    let (bytes, language) = mnem.into_entropy().unwrap();
    assert_eq!(ptr, bytes.as_ptr());
    assert_eq!(bytes.as_slice(), &[9; 16]);
    assert_eq!(language, Some(1));

    let preimage = Payload::Preimage(Zeroizing::new([1; 32]));
    assert!(preimage.clone().into_entropy().is_none());
    let owned = preimage.into_preimage().unwrap();
    assert_eq!(&owned[..], &[1u8; 32]);
}
