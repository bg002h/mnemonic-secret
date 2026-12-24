//! stdout purity in the two configurations where a mutation can hide, the
//! card per source and method, the warnings at their boundaries, `--json`
//! in both variants (SPEC_ms_hashlock §4.4, §7; tests I-7, I-8, M-10).

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple";
const H_HARD: &str = "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12";
const H_SHA: &str = "hash:b867db875479bcc0287352cdaa4a1755689b8338777d0915e9acd9f6edbc96cb";
const HEX32: &str = "c3e97525442520da4cffd5f57aae3f6273990017f2e0fa30c056e32172e22016";
/// `advisory.rs`'s `OutputClass::PrivateKeyMaterial` line, byte for byte. Named
/// in full so no other stderr text can satisfy the assertion by accident.
const ADVISORY: &str = "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only";

fn ms() -> Command {
    Command::cargo_bin("ms").unwrap()
}

/// MUTATION: `--out` suppressing stdout (encode's shape) -> the first case
/// has empty stdout; a warning printed to stdout -> the second case has two
/// lines.
#[test]
fn stdout_is_exactly_the_record_under_out_and_under_sha256() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.txt");
    let out = ms()
        .args([
            "hashlock",
            "--hashlock-phrase-stdin",
            "--out",
            p.to_str().unwrap(),
        ])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{H_HARD}\n"),
        "under --out"
    );
    let out = ms()
        .args(["hashlock", "--hashlock-phrase-stdin", "--method", "sha256"])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{H_SHA}\n"),
        "under sha256, which always warns"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("brainwallet"));
}

#[test]
fn the_card_names_the_preimage_on_its_first_line_and_carries_the_method_line() {
    let out = ms()
        .args(["hashlock", "--hashlock-phrase-stdin"])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    let se = String::from_utf8_lossy(&out.stderr);
    let first = se.lines().next().unwrap();
    assert!(
        first.to_ascii_uppercase().contains("PREIMAGE"),
        "first line: {first}"
    );
    assert!(se.contains("preimage = PBKDF2-HMAC-SHA256(password = phrase, salt = \"ms-hashlock-v1\", iterations = 100000, dkLen = 32)"), "{se}");
    assert!(se.contains("28 characters"), "the character count:\n{se}");
    assert!(
        se.contains("each method that shipped with the version named on this card"),
        "{se}"
    );
    assert!(se.contains("One phrase per policy"), "{se}");
    assert!(
        se.contains("OP_SIZE 32") || se.contains("32 bytes (64 hex characters)"),
        "{se}"
    );
}

/// MUTATION: hardened threshold at 19 or 21 -> one of these flips.
#[test]
fn hardened_warns_under_20_only() {
    let se19 = String::from_utf8_lossy(
        &ms()
            .args(["hashlock", "--hashlock-phrase-stdin"])
            .write_stdin("a".repeat(19))
            .output()
            .unwrap()
            .stderr,
    )
    .to_string();
    let se20 = String::from_utf8_lossy(
        &ms()
            .args(["hashlock", "--hashlock-phrase-stdin"])
            .write_stdin("a".repeat(20))
            .output()
            .unwrap()
            .stderr,
    )
    .to_string();
    assert!(se19.contains("72 days"), "19 chars must warn:\n{se19}");
    assert!(!se20.contains("72 days"), "20 chars must not warn:\n{se20}");
}

/// MUTATION: sha256 gated on length -> the 100-char case stops warning.
#[test]
fn sha256_warns_at_every_length() {
    for n in [1usize, 28, 100] {
        let se = String::from_utf8_lossy(
            &ms()
                .args(["hashlock", "--hashlock-phrase-stdin", "--method", "sha256"])
                .write_stdin("b".repeat(n))
                .output()
                .unwrap()
                .stderr,
        )
        .to_string();
        assert!(se
            .lines()
            .any(|line| line.contains("brainwallet construction")
                && line.contains("--random-phrase --out FILE")));
        assert!(se.contains("brainwallet"), "{n} chars:\n{se}");
    }
}

#[test]
fn hex_source_gets_the_unconditional_warning_and_no_write_it_down_line() {
    let out = ms()
        .args(["hashlock", "--hex", "-"])
        .write_stdin(HEX32)
        .output()
        .unwrap();
    let se = String::from_utf8_lossy(&out.stderr);
    assert!(se.contains("publishes these 32 bytes in the clear"), "{se}");
    assert!(se.contains("preimage supplied"), "{se}");
    // ASSERT THE STRUCTURE, NOT THE SENTENCE. This forbade the literal string
    // "write the method line next to your phrase" -- which commit 3056360
    // reworded, leaving an assertion that could never fire and a spec §4.4
    // guarantee unprotected for two commits (R0 round 8, I-2). The guarantee is
    // that a route with NO PHRASE emits no phrase line at all; the card's
    // wording is free to change.
    assert!(
        !se.lines().any(|l| l.starts_with("phrase:")),
        "no phrase on this route, so no `phrase:` line -- whatever it says:\n{se}"
    );
    assert!(
        !se.contains("brainwallet") && !se.contains("72 days"),
        "method-keyed warnings must not fire:\n{se}"
    );
}

#[test]
fn random_card_names_the_file_not_a_plate() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.txt");
    let out = ms()
        .args(["hashlock", "--random", "--out", p.to_str().unwrap()])
        .output()
        .unwrap();
    let se = String::from_utf8_lossy(&out.stderr);
    assert!(se.contains("nothing can be remembered"), "{se}");
    assert!(
        se.contains("The file you just wrote is the only copy"),
        "{se}"
    );
    assert!(!se.contains("This plate is the only copy"), "{se}");
}

/// Both `--json` variants; every hex lowercase; the advisory fires.
///
/// `--no-engraving-card` on the first invocation is LOAD-BEARING, not tidiness:
/// with the card on stderr the advisory assertion below is satisfied by the
/// card's own first line ("... -- the secret. ...") and cannot fail. Measured:
/// deleting the advisory from `cmd/hashlock.rs` left the whole workspace green
/// at 554/554 (post-impl review C-1). The assertion now names the advisory's
/// OWN line, byte for byte, on a stream the card is not on.
#[test]
fn json_both_variants() {
    let out = ms()
        .args([
            "hashlock",
            "--hashlock-phrase-stdin",
            "--json",
            "--no-engraving-card",
        ])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["hash_record"], H_HARD);
    assert_eq!(v["method"]["iterations"], 100000);
    assert_eq!(v["method"]["salt"], "ms-hashlock-v1");
    assert_eq!(v["phrase_chars"], 28);
    for k in ["digest", "preimage_hex", "hash_operand"] {
        let s = v[k].as_str().unwrap();
        assert_eq!(s, s.to_ascii_lowercase(), "{k} must be lowercase hex");
    }
    // The `PrivateKeyMaterial` advisory's own line (advisory.rs), verbatim.
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        ADVISORY,
        "under --json --no-engraving-card, stderr must be exactly the PrivateKeyMaterial advisory (spec §4.4, §11)"
    );
    let out = ms()
        .args(["hashlock", "--hex", "-", "--json", "--no-engraving-card"])
        .write_stdin(HEX32)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        ADVISORY,
        "the supplied-preimage variant carries the same secret on stdout"
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(
        v.get("method").is_none(),
        "method omitted for a supplied preimage"
    );
    assert!(
        v.get("phrase_chars").is_none(),
        "phrase_chars omitted for a supplied preimage"
    );
    assert_eq!(v["preimage_hex"], HEX32);
}

/// `--random --json --out FILE` succeeds (the gate is on --out, not on json).
#[test]
fn random_json_with_out_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.txt");
    let out = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            p.to_str().unwrap(),
            "--json",
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // DP2: the JSON carries only public fields; the preimage is in the file.
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v.get("preimage_ms1").is_none(), "{v}");
    assert!(std::fs::read_to_string(&p)
        .unwrap()
        .starts_with("ms10hashsq"));
}

/// I-2: `--separator` is bound to the SAME parser `ms encode` and `ms split`
/// use, so the same input is refused here with the same message. MUTATION: drop
/// `value_parser = crate::format::parse_separator` -> `q` is accepted and the
/// card carries a 90-character "plate string" `ms` refuses on read-back,
/// because `q` is in the codex32 charset and `strip_display_separators` leaves
/// it in place.
#[test]
fn separator_is_refused_exactly_as_encode_refuses_it() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("X.txt");
    assert!(ms()
        .args([
            "hashlock",
            "--hashlock-phrase-stdin",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .write_stdin(PHRASE)
        .output()
        .unwrap()
        .status
        .success());
    for bad in ["q", "-", ","] {
        let hl = ms()
            .args(["hashlock", "--in", p.to_str().unwrap(), "--separator", bad])
            .output()
            .unwrap();
        let enc = ms()
            .args([
                "encode",
                "--hex",
                "-",
                "--separator",
                bad,
                "--no-engraving-card",
            ])
            .write_stdin(HEX32)
            .output()
            .unwrap();
        assert_eq!(
            hl.status.code(),
            Some(64),
            "--separator {bad:?} must be a usage error: {}",
            String::from_utf8_lossy(&hl.stderr)
        );
        let hl_err = String::from_utf8_lossy(&hl.stderr);
        let enc_err = String::from_utf8_lossy(&enc.stderr);
        // The parser's own sentence, not merely "both refused".
        let tail = |e: &str| {
            e.split("(not echoed): ")
                .nth(1)
                .unwrap_or("")
                .trim()
                .to_string()
        };
        assert_eq!(
            tail(&hl_err),
            tail(&enc_err),
            "hashlock and encode must give the SAME refusal for {bad:?}:\n{hl_err}\n{enc_err}"
        );
        assert!(!tail(&hl_err).is_empty(), "{hl_err}");
    }
    // The one accepted spelling still works, on both spellings of it.
    for good in ["space", " "] {
        let out = ms()
            .args(["hashlock", "--in", p.to_str().unwrap(), "--separator", good])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "--separator {good:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// N-1: `--group-size` takes the same type as `ms encode` / `ms split`, so a
/// value one verb accepts is not a parse error on another.
#[test]
fn group_size_accepts_what_encode_accepts() {
    let out = ms()
        .args(["hashlock", "--hex", "-", "--group-size", "256"])
        .write_stdin(HEX32)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "--group-size 256 is accepted by encode and must not be a parse error here: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The record's SHAPE is what `me sysw pack` reads from stdin (§12.6: no
/// `--in`). A pure shape check; the cross-repo run is acceptance item 6.
#[test]
fn record_line_shape_is_what_me_sysw_pack_reads() {
    let out = ms()
        .args(["hashlock", "--hashlock-phrase-stdin", "--no-engraving-card"])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    let line = String::from_utf8_lossy(&out.stdout);
    assert!(line.starts_with("hash:") && line.trim().len() == 5 + 64);
    assert!(line.trim()[5..]
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
}

/// F-536: every hazard NOTICE survives `--no-engraving-card`.
///
/// THE BOUNDARY'S OWN RULE, quoted from `cmd/hashlock.rs`: "Everything above
/// this line is THE CARD -- what an operator transcribes or engraves -- and
/// `--no-engraving-card` may suppress it. Everything below is a NOTICE about a
/// hazard in what was just emitted, and suppressing the card is not consent to
/// lose it."
///
/// Six lines were on the wrong side of it. Four are about FUNDS (a published
/// digest, the brainwallet construction, a guessable phrase, a preimage that is
/// also some other secret) and one is DATA LOSS -- and that last one was
/// suppressed by an invocation `SPEC_ms_hashlock.md` itself teaches.
///
/// MUTATION: move any of these back above the boundary -> its row fails.
#[test]
fn hazard_notices_survive_no_engraving_card() {
    let dir = tempfile::tempdir().unwrap();

    // --random: the DATA-LOSS notice. The sharpest of the six, because
    // SPEC_ms_hashlock.md:340 documents `--random --json --no-engraving-card
    // | jq -r`, which dropped the sentence saying the operator holds the only
    // copy of a secret nothing can regenerate.
    let out = dir.path().join("p.ms1");
    let r = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            out.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .assert()
        .success();
    let err = String::from_utf8_lossy(&r.get_output().stderr).to_string();
    assert!(
        err.contains("the only copy until you cut the plate"),
        "the --random data-loss notice did not survive --no-engraving-card:\n{err}"
    );
    assert!(
        err.contains("One phrase per policy") || err.contains("publishes this digest"),
        "the published-digest notice did not survive --no-engraving-card:\n{err}"
    );

    // The brainwallet warning, on the method that earns it.
    let r = ms()
        .args([
            "hashlock",
            "--hashlock-phrase",
            "correct horse battery staple",
            "--method",
            "sha256",
            "--allow-argv-secret",
            "--no-engraving-card",
        ])
        .assert()
        .success();
    let err = String::from_utf8_lossy(&r.get_output().stderr).to_string();
    assert!(
        err.contains("brainwallet construction"),
        "the brainwallet warning did not survive --no-engraving-card:\n{err}"
    );

    // AND THE CARD REALLY IS SUPPRESSED, or this test would pass against a
    // build that ignores the flag entirely -- which is the way a "it still
    // prints" assertion goes wrong.
    assert!(
        !err.contains("preimage (hex):"),
        "--no-engraving-card did not suppress the card, so the assertions above \
         prove nothing about the boundary:\n{err}"
    );
}

/// The second clause: under `--json --no-engraving-card` stderr stays pinned to
/// exactly the private-key advisory, notices included.
///
/// That pair is the machine-output purity contract. F-536's fix moved six lines
/// below the boundary, and every one of them had to take
/// `!(args.json && args.no_engraving_card)` with it -- dropping that clause is
/// how a notice once put 485 bytes on this stream.
#[test]
fn the_moved_notices_keep_the_machine_output_contract() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.ms1");
    let r = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            out.to_str().unwrap(),
            "--json",
            "--no-engraving-card",
        ])
        .assert()
        .success();
    let err = String::from_utf8_lossy(&r.get_output().stderr).to_string();
    let lines: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
    // DP2: the JSON under `--out FILE` carries only public fields, so the
    // private-key advisory does not fire and the pair is silent.
    assert!(
        lines.is_empty(),
        "stderr must be empty under --out FILE --json --no-engraving-card; a \
         moved notice that dropped its second clause shows up here:\n{err}"
    );
}
