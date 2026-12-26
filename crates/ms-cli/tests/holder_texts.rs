//! Texts that a holder acts on: each names what is in front of them and a way that works.
//! Published test data only (BIP-39 and BIP-93 test vectors, all-zero entropy).

use assert_cmd::Command;
use std::process::Output;

const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const HASH_CARD: &str =
    "ms10hashsqw46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kzv2ncy60u7z9c";
const HEX64: &str = "0101010101010101010101010101010101010101010101010101010101010101";
const VERBS: [&str; 12] = [
    "derive",
    "encode",
    "decode",
    "hashlock",
    "inspect",
    "verify",
    "vectors",
    "gui-schema",
    "gen-man",
    "repair",
    "split",
    "combine",
];

fn ms(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .env("MS_TEST_EMPTY", "")
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap()
}

fn out_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn french_seed() -> String {
    bip39::Mnemonic::from_entropy_in(bip39::Language::French, &[0x5a; 16])
        .unwrap()
        .to_string()
}

fn shares(k: &str, n: &str) -> Vec<String> {
    let o = ms(
        &[
            "split",
            "--phrase",
            "-",
            "-k",
            k,
            "-n",
            n,
            "--group-size",
            "0",
        ],
        SEED,
    );
    out_s(&o).lines().map(str::to_string).collect()
}

/// M5: following a tip must not give a key of another network.
#[test]
fn a_network_ms_does_not_name_is_never_answered_with_mainnet() {
    for typed in ["signet", "regtest", "testnet4", "main", "mainet"] {
        let o = ms(&["derive", "-", "--network", typed], CARD);
        let err = err_s(&o);
        assert_eq!(o.status.code(), Some(64), "{err}");
        assert!(!err.contains("a similar value exists"), "{typed}: {err}");
        assert!(
            err.contains("[possible values: mainnet, testnet]"),
            "{typed}: {err}"
        );
        assert!(
            err.contains("tip: a signet or regtest wallet uses testnet"),
            "{typed}: {err}"
        );
    }
    let o = ms(
        &[
            "derive",
            "-",
            "--origin-path",
            "bip84",
            "--network",
            "testnet",
        ],
        CARD,
    );
    assert!(out_s(&o).contains("m/84'/1'/0'"), "{}", out_s(&o));
}

/// M4
#[test]
fn a_flag_without_effect_is_named() {
    const TAIL: &str = "has no effect without --origin-path: only the master fingerprint is printed, and it is the same for every account and network.";
    for (more, flag) in [
        (&["--account", "5"][..], "--account"),
        (&["--network", "testnet"][..], "--network"),
    ] {
        for json in [false, true] {
            let mut args = vec!["derive", "-"];
            args.extend_from_slice(more);
            if json {
                args.push("--json");
            }
            let o = ms(&args, CARD);
            assert_eq!(o.status.code(), Some(0));
            assert!(out_s(&o).contains("73c5da0a"));
            let want = format!("note: {flag} {TAIL}");
            assert_eq!(err_s(&o).lines().filter(|l| *l == want).count(), 1);
            args.extend(["--origin-path", "bip84"]);
            assert!(!err_s(&ms(&args, CARD)).contains("has no effect"));
        }
    }
    assert!(!err_s(&ms(&["derive", "-"], CARD)).contains("has no effect"));
}

/// M3
#[test]
fn split_says_how_many_shares_recover_and_prints_no_bare_labels() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("shares.txt");
    let file = file.to_str().unwrap();
    let to_file = format!(
        "3 shares are in {file}, one per line; any 2 of them recover the secret, fewer do not."
    );
    for (more, want) in [
        (
            &[][..],
            "3 shares on stdout, one per line; any 2 of them recover the secret, fewer do not.",
        ),
        (&["--out", file][..], to_file.as_str()),
    ] {
        let mut args = vec!["split", "--phrase", "-", "-k", "2", "-n", "3"];
        args.extend_from_slice(more);
        let o = ms(&args, SEED);
        assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
        assert!(err_s(&o).lines().any(|l| l == want), "{}", err_s(&o));
        assert!(!err_s(&o).contains("share 1 of 3"), "{}", err_s(&o));
    }
}

/// M1
#[test]
fn a_short_hashlock_phrase_is_not_told_that_it_lasts_72_days() {
    let o = ms(
        &["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"],
        "hunter22",
    );
    assert!(
        err_s(&o).contains("WARNING: this phrase is shorter than 20 characters. Even a 20-character phrase falls in about 72 days on one GPU, and a shorter one far sooner; choose it from a generator."),
        "{}",
        err_s(&o)
    );
}

/// M6: sound BIP-93 cards of a 128-bit, a 256-bit and a 512-bit master seed (test vectors 1, 4, 5).
#[test]
fn a_bip93_seed_of_another_program_is_not_called_damaged() {
    let cards = [
        "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
        "ms10leetsllhdmn9m42vcsamx24zrxgs3qrl7ahwvhw4fnzrhve25gvezzyqqtum9pgv99ycma",
        "MS100C8VSM32ZXFGUHPCHTLUPZRY9X8GF2TVDW0S3JN54KHCE6MUA7LQPZYGSFJD6AN074RXVCEMLH8WU3TK925ACDEFGHJKLMNPQRSTUVWXY06FHPV80UNDVARHRAK",
    ];
    for card in cards {
        for verb in ["decode", "verify", "derive", "hashlock", "repair"] {
            let args: &[&str] = if verb == "repair" {
                &["repair", "--ms1", "-"]
            } else {
                &[verb, "-"]
            };
            let o = ms(args, card);
            assert_eq!(o.status.code(), Some(2), "{verb} {card}");
            let want = format!(
                "error: this is a sound codex32 (BIP-93) string of {} characters, but not an ms1 card: ms1 cards have other lengths. It may be a BIP-32 master seed, written by another wallet program: ms does not read those, so use that program.",
                card.len()
            );
            assert!(
                err_s(&o).lines().any(|l| l == want),
                "{verb}: {}",
                err_s(&o)
            );
            assert!(out_s(&o).is_empty());
        }
    }
    // A string of such a length that is not sound keeps its text.
    let mut broken = cards[0].to_string();
    broken.replace_range(20..21, "q");
    let err = err_s(&ms(&["decode", "-"], &broken));
    assert!(err.contains("not in allowed lengths"), "{err}");
}

/// M7
#[test]
fn shares_of_two_sets_with_one_index_are_called_two_sets() {
    let (a, b) = (shares("2", "9"), shares("2", "9"));
    let index = |s: &String| s.as_bytes()[8];
    let twin = b.iter().find(|s| index(s) == index(&a[0])).unwrap();
    let o = ms(&["combine", "-"], &format!("{}\n{twin}\n", a[0]));
    assert_eq!(o.status.code(), Some(2));
    let err = err_s(&o);
    assert!(
        err.contains(&format!(
            "the shares are of two different sets (ids \"{}\" and \"{}\"): combine the shares of one set",
            &a[0][4..8],
            &twin[4..8]
        )),
        "{err}"
    );
    // The same share twice is still a repeated index.
    let o = ms(&["combine", "-"], &format!("{}\n{}\n", a[0], a[0]));
    assert!(err_s(&o).contains("repeated"), "{}", err_s(&o));
}

/// M8
#[test]
fn verify_names_the_language_of_the_card_when_a_word_is_not_in_it() {
    let french = french_seed();
    let card = out_s(&ms(
        &["encode", "--phrase", "-", "--language", "french"],
        &french,
    ));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.ms1");
    std::fs::write(&file, card).unwrap();
    let file = file.to_str().unwrap();
    for more in [&[][..], &["--language", "english"][..]] {
        let mut args = vec!["verify", "--in", file, "--phrase", "-"];
        args.extend_from_slice(more);
        let o = ms(&args, SEED);
        assert_eq!(o.status.code(), Some(2));
        let err = err_s(&o);
        assert!(
            err.contains("error: word number 12 is not in the french word list. This card names french, so --language does not change that; if the words are of another language, they are not this card's."),
            "{err}"
        );
        assert!(!err.contains("did you pick"), "{err}");
    }
    let o = ms(&["verify", "--in", file, "--phrase", "-"], &french);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
}

/// M9
#[test]
fn an_empty_passphrase_on_the_command_line_is_named() {
    let want = "is empty; proceeding with the EMPTY passphrase";
    for args in [
        &["derive", "-", "--allow-argv-secret", "--passphrase", ""][..],
        &["derive", "-", "--allow-argv-secret", "--passphrase="],
        &["derive", "-", "--passphrase", "@env:MS_TEST_EMPTY"],
    ] {
        let o = ms(args, CARD);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {}", err_s(&o));
        assert_eq!(
            err_s(&o).matches(want).count(),
            1,
            "{args:?}: {}",
            err_s(&o)
        );
        assert!(out_s(&o).contains("73c5da0a"));
    }
}

/// M10: the number leads to the letter on the plate.
#[test]
fn repair_counts_the_place_of_a_letter_from_1() {
    for place in [6usize, 20, 47] {
        let mut card = CARD.to_string();
        let was = CARD.as_bytes()[2 + place] as char;
        let bad = if was == 'q' { "p" } else { "q" };
        card.replace_range(2 + place..3 + place, bad);
        let o = ms(&["repair", "--ms1", "-"], &card);
        assert_eq!(o.status.code(), Some(20), "{}", err_s(&o));
        let out = out_s(&o);
        assert!(
            out.contains(&format!("at position {place}: '{bad}' -> '{was}'")),
            "{out}"
        );
        assert!(
            out.contains("#   Position 1 is the first character after \"ms1\"."),
            "{out}"
        );
        assert!(out.lines().any(|l| l == CARD));
        // The field of the shared JSON schema stays as it was, and the help says how it counts.
        let o = ms(&["repair", "--ms1", "-", "--json"], &card);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(
            v["repairs"][0]["corrected_positions"][0]["position"],
            place - 1
        );
    }
    let help = out_s(&ms(&["repair", "--help"], ""));
    assert!(help.contains("`position` counts from 0"), "{help}");
}

/// M11: no reference to a document that a holder does not have.
#[test]
fn no_text_for_a_holder_names_an_inner_document() {
    let inner = |text: &str| {
        let mut found = Vec::new();
        for w in text.split(|c: char| c.is_whitespace() || "(),;:.`".contains(c)) {
            let numbered = |head: &str| {
                w.strip_prefix(head)
                    .is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
            };
            if w.contains('\u{a7}')
                || ["F-", "P", "D", "I-", "N-", "C"]
                    .iter()
                    .any(|h| numbered(h))
                || [
                    "SPEC",
                    "RESERVED_TAG_TABLE",
                    "ruling",
                    "sniff",
                    "constellation's",
                    "composer's",
                    "doc",
                ]
                .contains(&w)
            {
                found.push(w.to_string());
            }
        }
        found
    };
    for verb in VERBS {
        let help = out_s(&ms(&[verb, "--help"], ""));
        assert!(inner(&help).is_empty(), "{verb}: {:?}", inner(&help));
    }
    let top = out_s(&ms(&["--help"], ""));
    assert!(inner(&top).is_empty(), "{:?}", inner(&top));
    let runs: [(&[&str], &str); 5] = [
        (&["hashlock", "--hex", "-"], HEX64),
        (&["hashlock", "--hex", "-"], "0101"),
        (&["hashlock", "--hex", "-"], "zz"),
        (
            &["hashlock", "--kind", "hash256", "--hashlock-phrase-stdin"],
            "correct horse battery staple again",
        ),
        (&["decode", "-"], HASH_CARD),
    ];
    for (args, stdin) in runs {
        let err = err_s(&ms(args, stdin));
        assert!(inner(&err).is_empty(), "{args:?}: {:?}", inner(&err));
    }
}

/// M12
#[test]
fn every_json_object_names_its_schema() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preimage.txt");
    let set = shares("2", "3").join("\n");
    let hash_set = {
        let x = ms_codec::Payload::Preimage(zeroize::Zeroizing::new([7u8; 32]));
        let k = ms_codec::Threshold::new(2).unwrap();
        ms_codec::encode_shares(ms_codec::Tag::HASH, k, 2, &x)
            .unwrap()
            .join("\n")
    };
    let phrase = "correct horse battery staple again";
    let rows: Vec<(Vec<&str>, &str)> = vec![
        (vec!["encode", "--phrase", "-"], SEED),
        (vec!["decode", "-"], CARD),
        (vec!["decode", "-"], HASH_CARD),
        (vec!["decode", "-"], "ms1nothing"),
        (vec!["inspect", "-"], CARD),
        (vec!["verify", "-"], CARD),
        (vec!["derive", "-"], CARD),
        (vec!["repair", "--ms1", "-"], CARD),
        (vec!["split", "--phrase", "-", "-k", "2", "-n", "3"], SEED),
        (vec!["combine", "-"], &set),
        (vec!["combine", "-"], &hash_set),
        (vec!["hashlock", "--hashlock-phrase-stdin"], phrase),
        (vec!["hashlock", "-"], HASH_CARD),
        (
            vec!["hashlock", "--random", "--out", file.to_str().unwrap()],
            "",
        ),
    ];
    for (mut args, stdin) in rows {
        args.push("--json");
        let o = ms(&args, stdin);
        let v: serde_json::Value = serde_json::from_slice(&o.stdout)
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", err_s(&o)));
        assert_eq!(v["schema_version"], "1", "{args:?}: {v}");
    }
}

/// M13
#[test]
fn the_md_compose_line_says_what_keyless_means() {
    let o = ms(
        &["hashlock", "--kind", "ripemd160", "--hashlock-phrase-stdin"],
        "correct horse battery staple again",
    );
    let err = err_s(&o);
    let digest = out_s(&o).trim().rsplit(':').next().unwrap().to_string();
    let line = format!("for md compose:  --wrapper wsh --spend-path <your other paths> --spend-path keyless,ripemd160={digest} --experimental --md-only");
    assert!(err.lines().any(|l| l == line), "{err}");
    assert!(
        err.contains("WARNING: `keyless` means that no signature is asked for: once that path is open, whoever sees the preimage can take the coins, and a spend shows it to everyone before it confirms. To ask for a key too, write <k>of<n>,ripemd160="),
        "{err}"
    );
    assert!(!err.contains("--path "), "{err}");
}

/// N7: the tools read all four kinds; an old copy is told apart by its answer.
#[test]
fn the_notes_on_hash_kinds_speak_of_old_tools_and_not_of_missing_ones() {
    for kind in ["hash256", "ripemd160", "hash160"] {
        let o = ms(
            &["hashlock", "--kind", kind, "--hashlock-phrase-stdin"],
            "correct horse battery staple again",
        );
        let err = err_s(&o);
        assert!(!err.contains("has not shipped"), "{err}");
        assert!(err.contains("needs md 0.23.0 or newer"), "{err}");
        assert!(
            err.contains(&format!("An old `me` does not know `{kind}` records and asks for \"exactly 64 hex characters\": update `me`, and do not reshape the record.")),
            "{err}"
        );
    }
}

/// M14: the last example prints the words of an English seed as well.
#[test]
fn the_json_example_of_combine_prints_the_phrase() {
    let help = out_s(&ms(&["combine", "--help"], ""));
    assert!(help.contains("ms combine --in shares.txt --json | jq -r .phrase"));
    assert!(!help.contains("language_defaulted == false"), "{help}");
    assert!(help.contains("\"language_defaulted\": true"), "{help}");
    let o = ms(&["combine", "-", "--json"], &shares("2", "3").join("\n"));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["phrase"], SEED);
    assert_eq!(v["language_defaulted"], true);
}

/// M26: `l` is a letter of the card alphabet; these four characters are not, and each is taken for one
/// that is.
#[test]
fn a_letter_no_card_has_is_answered_with_the_one_that_is_meant() {
    let mut lower = CARD.to_string();
    for (typed, meant) in [("o", "0"), ("b", "8"), ("i", "l"), ("O", "0"), ("B", "8")] {
        lower.replace_range(20..21, typed);
        for args in [&["decode", "-"][..], &["repair", "--ms1", "-"]] {
            let card = if typed.chars().all(char::is_uppercase) {
                lower.to_uppercase()
            } else {
                lower.clone()
            };
            let err = err_s(&ms(args, &card));
            assert!(
                err.contains(&format!("invalid character '{typed}' (not in codex32 alphabet). A card has no b, i or o, and no 1 after \"ms1\". Look at the plate again: this is probably {meant}")),
                "{args:?}: {err}"
            );
        }
    }
    lower.replace_range(20..21, "!");
    assert!(!err_s(&ms(&["decode", "-"], &lower)).contains("probably"));
}

/// N1
#[test]
fn combine_sends_a_single_card_to_decode() {
    let set = shares("2", "3");
    for stdin in [CARD.to_string(), format!("{}\n{CARD}\n{}", set[0], set[1])] {
        let o = ms(&["combine", "-"], &stdin);
        assert_eq!(o.status.code(), Some(2));
        assert!(
            err_s(&o).contains("is a single card, not a share: `ms decode` reads it"),
            "{}",
            err_s(&o)
        );
    }
    let o = ms(&["decode", "-"], CARD);
    assert!(out_s(&o).contains(SEED));
}

/// N3
#[test]
fn the_card_of_a_random_preimage_speaks_of_no_phrase() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preimage.txt");
    let o = ms(
        &["hashlock", "--random", "--out", file.to_str().unwrap()],
        "",
    );
    let err = err_s(&o);
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(
        !err.contains("this phrase") && !err.contains("One phrase"),
        "{err}"
    );
    assert!(err.contains("One preimage per policy. Spending any path of a wsh wallet publishes this digest, and spending the hash path publishes the preimage."), "{err}");
}

/// N4
#[test]
fn a_single_card_on_the_command_line_is_not_called_a_share() {
    let err = err_s(&ms(&["decode", CARD], ""));
    assert!(
        err.contains("looks like a secret (an ms1 card or share);"),
        "{err}"
    );
}

/// M2: what is pasted after the first line is read, not left for the shell, and nothing is derived.
#[cfg(unix)]
#[test]
fn a_second_line_pasted_at_the_phrase_prompt_is_refused_and_not_left_for_the_shell() {
    let (code, stdout, shown) = at_a_terminal("correct horse battery\nstaple again\n");
    assert!(
        shown.contains("the hashlock phrase is one line, and 1 more line(s) came after it (not run and not used). Nothing was derived: run this again and give the phrase as one line."),
        "{shown}"
    );
    assert_eq!(code, Some(2), "{shown}");
    assert!(!stdout.contains("staple"), "left for the shell: {stdout}");
    assert!(!stdout.contains("hash:"), "{stdout}");
    // One line is taken as before.
    let (code, stdout, shown) = at_a_terminal("correct horse battery staple again\n");
    assert_eq!(code, Some(0), "{shown}");
    assert!(stdout.starts_with("hash:"), "{stdout}");
}

/// `ms hashlock` on a terminal: its exit code, its stdout followed by what it left unread in the
/// terminal (the shell's next command), and what the terminal shows.
#[cfg(unix)]
fn at_a_terminal(typed: &str) -> (Option<i32>, String, String) {
    use std::io::{Read, Write};
    use std::os::fd::AsRawFd;
    use std::os::fd::FromRawFd;
    use std::process::Stdio;
    use std::time::Duration;
    // SAFETY: plain pty setup; every fd is checked and owned below.
    let (mut master, mut slave) = unsafe {
        let m = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(m >= 0 && libc::grantpt(m) == 0 && libc::unlockpt(m) == 0);
        let s = libc::open(libc::ptsname(m), libc::O_RDWR | libc::O_NOCTTY);
        assert!(s >= 0);
        (std::fs::File::from_raw_fd(m), std::fs::File::from_raw_fd(s))
    };
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("ms"))
        .args(["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"])
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    master.write_all(typed.as_bytes()).unwrap();
    let mut reader = master.try_clone().unwrap();
    let shown = std::thread::spawn(move || {
        let (mut all, mut buf) = (Vec::new(), [0u8; 4096]);
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            all.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&all).replace('\r', "")
    });
    let o = child.wait_with_output().unwrap();
    // SAFETY: fcntl on an fd this function owns.
    unsafe { libc::fcntl(slave.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) };
    let (mut left, mut buf) = (out_s(&o), [0u8; 4096]);
    while let Ok(n @ 1..) = slave.read(&mut buf) {
        left.push_str(&String::from_utf8_lossy(&buf[..n]));
    }
    drop(slave);
    (o.status.code(), left, shown.join().unwrap())
}
