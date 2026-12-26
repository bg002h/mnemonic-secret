//! The bits left over after the last whole byte of a card (design/SPEC_ms1_format.md, section 2):
//! `ms` writes 0; `decode`, `inspect`, `verify`, `repair`, `derive`, `hashlock` and `combine` read
//! every value and say on stderr when it is not 0. Test patterns only; cards go in on stdin.

use assert_cmd::Command;
use ms_codec::codex32::{Codex32String, Fe};
use ms_codec::{encode, Payload, Tag};
use std::process::Output;

const ALPHABET: &[u8; 32] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

const CARD_WARNING: &str = "WARNING: the left-over bits at the end of this card are not 0. ms writes 0 there, so another program made this card, or a correction went wrong. Before you use it, compare the wallet (for a preimage, the digest) with a record you trust.";
const SHARES_WARNING: &str = "WARNING: the left-over bits at the end of the recovered secret are not 0. ms writes 0 there, so another program made these shares, a correction went wrong, or shares of two sets were mixed and this secret belongs to neither. Before you use it, compare the wallet (for a preimage, the digest) with a record you trust.";

fn ms(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .args(args)
        .write_stdin(format!("{stdin}\n"))
        .output()
        .unwrap()
}

fn out_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn count(o: &Output, line: &str) -> usize {
    err_s(o).lines().filter(|l| *l == line).count()
}

/// Every kind and length, as `ms` writes it, with the number of its left-over bits.
fn every_card() -> Vec<(String, u32)> {
    let left = |bytes: usize| ((bytes * 8).div_ceil(5) * 5 - bytes * 8) as u32;
    let mut all = Vec::new();
    for len in [16usize, 20, 24, 28, 32] {
        let entropy: Vec<u8> = (0..len as u8).map(|i| i.wrapping_mul(29) ^ 0x3c).collect();
        let entr = encode(Tag::ENTR, &Payload::Entr(entropy.clone())).unwrap();
        all.push((entr, left(len + 1)));
        let language = 6; // french
        let mnem = Payload::Mnem { language, entropy };
        all.push((encode(Tag::ENTR, &mnem).unwrap(), left(len + 2)));
    }
    let x = ms_codec::hashlock::preimage_sha256(b"a test phrase");
    all.push((encode(Tag::HASH, &Payload::Preimage(x)).unwrap(), left(33)));
    all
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

/// Two shares of a 2-of-N set whose secret has the content of `card`.
fn two_shares(card: &str) -> String {
    let content = &card[9..card.len() - 13];
    let filler: String = (0..content.len())
        .map(|at| ALPHABET[(at * 7 + 11) % 32] as char)
        .collect();
    let one = |index: char, content: &str| {
        Codex32String::from_unchecksummed_string(format!("ms12wrlr{index}{content}")).unwrap()
    };
    let points = [one('s', content), one('p', &filler)];
    let q = Codex32String::interpolate_at(&points, Fe::from_char('q').unwrap()).unwrap();
    format!("{}\n{}", points[1], q)
}

/// Without the lines that hold the card itself.
fn without(text: &str, card: &str) -> String {
    text.replace(card, "<card>")
}

#[test]
fn every_value_of_the_left_over_bits_is_read_as_before_and_named() {
    let mut odd_cards = 0;
    for (card, left) in every_card() {
        let hash = card.starts_with("ms10hash");
        let mut verbs = vec![
            &["decode", "-"][..],
            &["decode", "-", "--json"],
            &["inspect", "-"],
            &["repair", "--ms1", "-"],
            &["repair", "--ms1", "-", "--json"],
        ];
        if hash {
            verbs.extend([
                &["hashlock", "-", "--kind", "hash160"][..],
                &["hashlock", "-", "--json"],
            ]);
        } else {
            verbs.extend([&["verify", "-"][..], &["verify", "-", "--json"]]);
            verbs.extend([
                &["derive", "-"][..],
                &["derive", "-", "--origin-path", "bip84", "--json"],
            ]);
        }
        let to = [&["combine", "-", "--to", "entropy"][..], &["combine", "-"]];
        let want: Vec<Output> = verbs.iter().map(|v| ms(v, &card)).collect();
        let want_set: Vec<Output> = to.iter().map(|v| ms(v, &two_shares(&card))).collect();
        for o in want.iter().chain(&want_set) {
            assert_eq!(o.status.code(), Some(0), "{card}: {}", err_s(o));
            assert!(!err_s(o).contains("left-over"), "{card}: {}", err_s(o));
        }
        for bits in 1..1u8 << left {
            let odd = with_bits(&card, bits);
            for (verb, want) in verbs.iter().zip(&want) {
                let o = ms(verb, &odd);
                assert_eq!(o.status.code(), Some(0), "{verb:?} {odd}: {}", err_s(&o));
                // `hashlock --json` names the card that `ms` writes for the preimage.
                let got = without(&without(&out_s(&o), &odd), &card);
                assert_eq!(got, without(&out_s(want), &card));
                assert_eq!(count(&o, CARD_WARNING), 1, "{verb:?} {odd}: {}", err_s(&o));
            }
            let shares = two_shares(&odd);
            for (verb, want) in to.iter().zip(&want_set) {
                let o = ms(verb, &shares);
                assert_eq!(o.status.code(), Some(0), "{verb:?} {odd}: {}", err_s(&o));
                assert_eq!(out_s(&o), out_s(want));
                assert_eq!(count(&o, SHARES_WARNING), 1, "{odd}: {}", err_s(&o));
            }
            odd_cards += 1;
        }
    }
    assert_eq!(odd_cards, 64 - 11);
}

#[test]
fn inspect_json_has_a_field_for_the_left_over_bits() {
    let (card, _) = every_card().remove(0);
    for (card, zero) in [(card.clone(), true), (with_bits(&card, 3), false)] {
        let o = ms(&["inspect", "-", "--json"], &card);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["report"]["leftover_bits_zero"], zero, "{v}");
        assert_eq!(count(&o, CARD_WARNING), usize::from(!zero));
    }
    // On a share these bits are random and say nothing; a card that would not decode is not judged.
    for text in [
        two_shares(&card).lines().next().unwrap().to_string(),
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw".to_string(),
    ] {
        let o = ms(&["inspect", "-", "--json"], &text);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert!(v["report"].is_object(), "{v}");
        assert!(v["report"].get("leftover_bits_zero").is_none(), "{v}");
        assert!(!err_s(&o).contains("left-over"), "{}", err_s(&o));
    }
}

/// What `ms` writes from an odd card or set is the card it always writes for that secret.
#[test]
fn combine_to_ms1_writes_0_in_the_left_over_bits() {
    for (card, left) in every_card() {
        let odd = with_bits(&card, (1u8 << left) - 1);
        let o = ms(&["combine", "-", "--to", "ms1"], &two_shares(&odd));
        assert_eq!(out_s(&o), format!("{card}\n"));
    }
}

/// `repair` says it for the card it gives, corrected or not; for a share, whose left-over bits are
/// random, it says nothing.
#[test]
fn repair_names_the_left_over_bits_of_the_card_it_gives() {
    let damaged = |card: &str| {
        let new = if &card[20..21] == "q" { "p" } else { "q" };
        format!("{}{new}{}", &card[..20], &card[21..])
    };
    for (card, left) in every_card() {
        for bits in 0..1u8 << left {
            let odd = with_bits(&card, bits);
            let o = ms(&["repair", "--ms1", "-"], &damaged(&odd));
            assert_eq!(o.status.code(), Some(20), "{odd}: {}", err_s(&o));
            assert_eq!(out_s(&o).lines().last(), Some(&*odd));
            let want = usize::from(bits != 0);
            assert_eq!(count(&o, CARD_WARNING), want, "{odd}: {}", err_s(&o));
        }
        for share in two_shares(&card).lines() {
            for text in [share.to_string(), damaged(share)] {
                let o = ms(&["repair", "--ms1", "-"], &text);
                assert!(matches!(o.status.code(), Some(0 | 20)), "{}", err_s(&o));
                assert!(!err_s(&o).contains("left-over"), "{}", err_s(&o));
            }
        }
    }
}
