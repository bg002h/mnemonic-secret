//! The bits left over after the last whole byte (design/SPEC_ms1_format.md, section 2): a writer
//! writes 0, a reader reads every value and can say that it is not 0. Test patterns only.

use ms_codec::codex32::{Codex32String, Fe};
use ms_codec::{
    combine_shares, combine_shares_with_leftover_bits, decode, encode, encode_shares, inspect,
    leftover_bits, Payload, Tag, Threshold,
};

const ALPHABET: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// A secret of every kind and length, with the number of its left-over bits.
fn every_shape() -> Vec<(Tag, Payload, u32)> {
    let mut all = Vec::new();
    for len in [16usize, 20, 24, 28, 32] {
        let entropy: Vec<u8> = (0..len as u8).map(|i| i.wrapping_mul(37) ^ 0x5a).collect();
        for payload in [
            Payload::Entr(entropy.clone()),
            Payload::Mnem {
                language: 6,
                entropy: entropy.clone(),
            },
        ] {
            let prefix = if matches!(payload, Payload::Mnem { .. }) {
                2
            } else {
                1
            };
            all.push((Tag::ENTR, payload, left(len + prefix)));
        }
    }
    let x = ms_codec::hashlock::preimage_sha256(b"a test phrase");
    all.push((Tag::HASH, Payload::Preimage(x), left(33)));
    all
}

fn left(bytes: usize) -> u32 {
    ((bytes * 8).div_ceil(5) * 5 - bytes * 8) as u32
}

/// `card` with `bits` in its left-over bits and a right checksum.
fn with_bits(card: &str, bits: u8) -> String {
    let body = &card[..card.len() - 13];
    let (head, last) = body.split_at(body.len() - 1);
    let value = ALPHABET
        .iter()
        .position(|&c| c == last.as_bytes()[0])
        .unwrap();
    let new = ALPHABET[value | bits as usize] as char;
    Codex32String::from_unchecksummed_string(format!("{head}{new}"))
        .unwrap()
        .to_string()
}

/// A set of `k` of `n` shares whose recovered secret has `bits` in its left-over bits.
fn set_with_bits(card: &str, bits: u8, k: usize, n: usize) -> Vec<String> {
    let odd = with_bits(card, bits);
    let content = &odd[9..odd.len() - 13];
    let one = |index: char, content: &str| {
        Codex32String::from_unchecksummed_string(format!("ms1{k}wrlr{index}{content}")).unwrap()
    };
    let mut points = vec![one('s', content)];
    for i in 1..k {
        let filler: String = (0..content.len())
            .map(|at| ALPHABET[(at * 7 + i * 11) % 32] as char)
            .collect();
        points.push(one(ALPHABET[i] as char, &filler));
    }
    ALPHABET
        .iter()
        .filter(|&&c| c != b's')
        .take(n)
        .map(|&c| {
            Codex32String::interpolate_at(&points, Fe::from_char(c as char).unwrap())
                .unwrap()
                .to_string()
        })
        .collect()
}

#[test]
fn a_writer_writes_0_in_the_left_over_bits() {
    for (tag, payload, _) in every_shape() {
        let card = encode(tag, &payload).unwrap();
        assert_eq!(leftover_bits(&card).unwrap(), 0, "{card}");
        assert_eq!(inspect(&card).unwrap().leftover_bits, 0, "{card}");
        for k in [2u8, 3, 9] {
            let set = encode_shares(tag, Threshold::new(k).unwrap(), 9, &payload).unwrap();
            let (_, got, bits) = combine_shares_with_leftover_bits(&set).unwrap();
            assert_eq!((got, bits), (payload.clone(), 0));
        }
    }
}

#[test]
fn a_reader_reads_every_value_of_the_left_over_bits_and_tells_it() {
    let mut read = 0;
    for (tag, payload, left) in every_shape() {
        let card = encode(tag, &payload).unwrap();
        for bits in 0..1u8 << left {
            let odd = with_bits(&card, bits);
            assert_eq!(odd == card, bits == 0);
            assert_eq!(decode(&odd).unwrap(), (tag, payload.clone()));
            for spelled in [odd.clone(), odd.to_ascii_uppercase()] {
                assert_eq!(leftover_bits(&spelled).unwrap(), bits);
                assert_eq!(inspect(&spelled).unwrap().leftover_bits, bits);
            }
            let set = set_with_bits(&card, bits, 3, 5);
            assert_eq!(combine_shares(&set[1..4]).unwrap().1, payload);
            for shares in [&set[..3], &set[2..], &set[..]] {
                let (_, got, told) = combine_shares_with_leftover_bits(shares).unwrap();
                assert_eq!((got, told), (payload.clone(), bits));
            }
            read += 1;
        }
    }
    // entr: 4, 2, 0, 3, 1 bits; mnem: 1, 4, 2, 0, 3; preimage: 1.
    assert_eq!(read, (16 + 4 + 1 + 8 + 2) + (2 + 16 + 4 + 1 + 8) + 2);
}

#[test]
fn a_string_that_does_not_parse_has_no_left_over_bits() {
    assert!(leftover_bits("ms10entrsqqqq").is_err());
    assert!(combine_shares_with_leftover_bits(&[]).is_err());
}
