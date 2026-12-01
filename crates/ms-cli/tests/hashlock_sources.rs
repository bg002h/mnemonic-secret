//! Source arithmetic and the argv guard on `ms hashlock` (SPEC_ms_hashlock
//! §4.1, §6). Each test names the mutation it fails under.

use assert_cmd::Command;

const PHRASE: &str = "correct horse battery staple";
const HEX32: &str = "c3e97525442520da4cffd5f57aae3f6273990017f2e0fa30c056e32172e22016";

fn ms() -> Command {
    Command::cargo_bin("ms").unwrap()
}

/// MUTATION: drop `--hashlock-phrase` from SECRET_FLAGS -> the value is
/// accepted on argv and this fails.
#[test]
fn hashlock_phrase_on_argv_is_refused_without_the_allow_flag_and_never_echoed() {
    let out = ms()
        .args(["hashlock", "--hashlock-phrase", PHRASE])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(8),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("a hashlock phrase"),
        "flag_class must name the class:\n{err}"
    );
    assert!(
        !err.contains(PHRASE),
        "the refusal echoed the phrase:\n{err}"
    );
    assert!(!err.contains("BIP-39 passphrase"), "wrong class:\n{err}");
}

/// MUTATION: leave `hashlock` out of `override_applies` -> the allow flag
/// does nothing and this exits 1.
#[test]
fn allow_argv_secret_admits_the_phrase_through_the_side_channel() {
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hashlock-phrase",
            PHRASE,
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let so = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        so.trim(),
        "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12"
    );
}

/// The §6 gate for part 4: the same invocation with stdin at /dev/null (an
/// EMPTY stdin here) still derives from the FLAG's value. MUTATION: build the
/// Source without `.on("--hashlock-phrase")` -> it reads stdin, gets nothing,
/// and refuses `empty`.
#[test]
fn admitted_phrase_does_not_read_stdin() {
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hashlock-phrase",
            PHRASE,
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Same gate for the `--hex` channel (part 5). An empty pipe and /dev/null
/// both yield zero bytes, which is what the gate needs.
#[test]
fn admitted_hex_does_not_read_stdin() {
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hex",
            HEX32,
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "hex: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Same gate for the positional (part 6).
#[test]
fn admitted_positional_does_not_read_stdin() {
    // Get a real plate string to pass positionally.
    let s = String::from_utf8(
        ms().args(["hashlock", "--hex", "-", "--json"])
            .write_stdin(HEX32)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    let plate = v["preimage_ms1"].as_str().unwrap().to_string();
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            &plate,
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "positional: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// MUTATION: zero sources defaulting to stdin -> this hangs or parses stdin
/// as an ms1; expected is exit 64 listing five sources.
#[test]
fn zero_sources_exits_64_listing_five() {
    let out = ms().args(["hashlock"]).write_stdin("").output().unwrap();
    assert_eq!(out.status.code(), Some(64));
    let err = String::from_utf8_lossy(&out.stderr);
    for s in [
        "--hashlock-phrase",
        "--hashlock-phrase-stdin",
        "--hex",
        "--in",
        "--random",
    ] {
        assert!(err.contains(s), "usage must list {s}:\n{err}");
    }
}

/// Every one of the ten two-source pairs exits 64. MUTATION: check only a
/// subset of pairs -> the stdin-contention pair passes silently.
#[test]
fn every_two_source_pair_exits_64() {
    // A PER-TEST temp dir, not a fixed path in the shared /tmp: nextest runs
    // test binaries concurrently, so a fixed name is a collision waiting for
    // the day one of these invocations starts reaching the write (post-impl
    // review M-6). The dir is removed when it drops.
    let dir = tempfile::tempdir().unwrap();
    let rnd_out = dir.path().join("pair.txt");
    let rnd_out = rnd_out.to_str().unwrap();
    let sources: &[&[&str]] = &[
        &["--allow-argv-secret", "--hashlock-phrase", PHRASE],
        &["--hashlock-phrase-stdin"],
        &["--hex", "-"],
        &["-"],
        &["--random", "--out", rnd_out],
    ];
    for i in 0..sources.len() {
        for j in (i + 1)..sources.len() {
            let mut args = vec!["hashlock"];
            args.extend_from_slice(sources[i]);
            args.extend_from_slice(sources[j]);
            // Two sources are refused BEFORE anything is read, so the stdin
            // contention pair (--hashlock-phrase-stdin with `-`) exits 64 too.
            let out = ms().args(&args).write_stdin(PHRASE).output().unwrap();
            assert_eq!(
                out.status.code(),
                Some(64),
                "pair {i},{j}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("were both given"),
                "pair {i},{j}: the message, not just the code"
            );
        }
    }
}

/// MUTATION: `--method` silently ignored with a supplied X.
#[test]
fn method_with_a_supplied_preimage_exits_64_for_all_three_sources() {
    // Per-test temp dir, not a fixed /tmp name -- see the note in
    // `every_two_source_pair_exits_64` (post-impl review M-6).
    let dir = tempfile::tempdir().unwrap();
    let rnd_out = dir.path().join("method.txt");
    let rnd_out = rnd_out.to_str().unwrap();
    for args in [
        vec!["hashlock", "--hex", "-", "--method", "sha256"],
        vec![
            "hashlock", "--random", "--out", rnd_out, "--method", "hardened",
        ],
        vec!["hashlock", "-", "--method", "sha256"],
    ] {
        // `--method` is refused BEFORE any source is read, so stdin's content
        // is irrelevant here; a raw hex value on argv would be refused by the
        // guard first (exit 1), which is why --hex reads stdin.
        let out = ms().args(&args).write_stdin(HEX32).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(64),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        // The MESSAGE too, because clap's unknown-subcommand error is also 64.
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("--method applies to the phrase sources only"),
            "{args:?}"
        );
    }
}

/// L21 as narrowed: `--random` needs `--out FILE`; `--json` alone does not
/// satisfy it. MUTATION: gate on `--out || --json` -> the second case exits 0.
#[test]
fn random_requires_out_file_and_json_alone_does_not_satisfy_it() {
    let out = ms()
        .args(["hashlock", "--random", "--no-engraving-card"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(64));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--out"));
    let out = ms()
        .args(["hashlock", "--random", "--json", "--no-engraving-card"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(64),
        "--json alone must not satisfy the gate"
    );
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("x.txt");
    let out = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(p.exists());
}

/// `--random` twice gives two different records. MUTATION: a fixed buffer.
#[test]
fn random_twice_differs() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.txt");
    let b = dir.path().join("b.txt");
    let ra = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            a.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    let rb = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            b.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    assert_ne!(ra.stdout, rb.stdout);
    assert_ne!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
}

/// C-2 as folded: under `--random`, `--out` refuses to overwrite and leaves
/// the file's bytes unchanged; the other sources overwrite. MUTATION: use
/// the replacing writer (`write_artifact`) for `--random` -> Monday's preimage is gone.
#[test]
fn random_out_refuses_to_overwrite_but_other_sources_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("preimage.txt");
    assert!(ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card"
        ])
        .output()
        .unwrap()
        .status
        .success());
    let monday = std::fs::read(&p).unwrap();
    let out = ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(8),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains(p.to_str().unwrap()));
    assert_eq!(
        std::fs::read(&p).unwrap(),
        monday,
        "the existing preimage must be untouched"
    );
    // A phrase source overwrites (its artifact is a function of its input).
    let out = ms()
        .args([
            "hashlock",
            "--hashlock-phrase-stdin",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card",
        ])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_ne!(std::fs::read(&p).unwrap(), monday);
}

/// §11: `--hex` at 63, 64 and 65 characters, upper and lower case. MUTATION:
/// parse with encode's helper -> the 63-char refusal names entropy lengths,
/// not "32 bytes (64 hex characters)" and §8i (R0 r0 fidelity I-6, I-9).
#[test]
fn hex_at_63_64_65_chars_both_cases() {
    for (n, ok) in [(63usize, false), (64, true), (65, false)] {
        for upper in [false, true] {
            let s: String = (0..n)
                .map(|i| "0123456789abcdef".as_bytes()[i % 16] as char)
                .collect();
            let s = if upper { s.to_ascii_uppercase() } else { s };
            let out = ms()
                .args(["hashlock", "--hex", "-", "--no-engraving-card"])
                .write_stdin(s.clone())
                .output()
                .unwrap();
            if ok {
                assert!(
                    out.status.success(),
                    "{n} {upper}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
            } else {
                assert_eq!(out.status.code(), Some(2), "{n} {upper}");
                let err = String::from_utf8_lossy(&out.stderr);
                assert!(
                    err.contains("32 bytes (64 hex characters)") && err.contains("§8i"),
                    "{n} {upper}:\n{err}"
                );
                assert!(!err.contains(&s), "echoed the value:\n{err}");
            }
        }
    }
}

/// §11: the entr-32 pair string -- the COLLIDING length -- and a mnem string
/// are refused as seed backups, with the spec's wording (R0 r0 fidelity I-7).
/// MUTATION: dispatch on string length -> the 75-char entr-32 is accepted.
#[test]
fn entr32_and_mnem_strings_are_refused_as_seed_backups() {
    let entr32 = "ms10entrsqz46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46kdv3c0wn2hx0lq";
    assert_eq!(entr32.len(), 75);
    let mnem = ms_codec::encode(
        ms_codec::Tag::ENTR,
        &ms_codec::Payload::Mnem {
            language: 6,
            entropy: vec![0xab; 32],
        },
    )
    .unwrap();
    for s in [entr32.to_string(), mnem] {
        let out = ms()
            .args(["hashlock", "-", "--no-engraving-card"])
            .write_stdin(s.clone())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{s}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("that is a seed backup, not a hashlock preimage"),
            "{err}"
        );
    }
}

/// `--hashlock-phrase -` is refused naming the stdin flag, never derived from
/// the one-byte phrase "-" (controller default, R0 r0 fidelity I-10).
#[test]
fn hashlock_phrase_dash_is_refused_naming_the_stdin_flag() {
    let out = ms()
        .args(["hashlock", "--hashlock-phrase", "-", "--no-engraving-card"])
        .write_stdin(PHRASE)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(64),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("--hashlock-phrase-stdin"));
}

/// I-3: with the value omitted, the guard used to SWALLOW the next flag and
/// admit its NAME as the phrase -- and `ms hashlock` is the first verb where
/// that produced a SUCCESS, because §4.3 admits every printable-ASCII string
/// so nothing downstream could reject `--json`. The reviewer's exact
/// counterexample, which derived
/// `hash:329367945b164ccb91c6b124ab903227e34f468e9f82c5806b1ca4a194d4c613` --
/// PBKDF2 of the six bytes `--json` -- at exit 0.
///
/// MUTATION: drop the `v.starts_with('-')` guard in `argv_guard::substitute`
/// -> exit 0 with that record on stdout.
#[test]
fn an_omitted_phrase_value_does_not_swallow_the_next_flag() {
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hashlock-phrase",
            "--json",
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(64),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let so = String::from_utf8_lossy(&out.stdout);
    assert!(!so.contains("hash:"), "a record was emitted anyway:\n{so}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("--hashlock-phrase") && err.contains("flag and not a value"),
        "the refusal must name the flag:\n{err}"
    );

    // The same shape on a flag that already lived in SECRET_FLAGS.
    let out = ms()
        .args([
            "encode",
            "--allow-argv-secret",
            "--hex",
            "--json",
            "--no-engraving-card",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(64));

    // The two spellings that must still work: `-` is the stdin sentinel (this
    // verb then names --hashlock-phrase-stdin, its own controller default), and
    // `--flag=<value>` is the escape hatch for a value that begins with `-`.
    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hashlock-phrase",
            "-",
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(64));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--hashlock-phrase-stdin"));

    let out = ms()
        .args([
            "hashlock",
            "--allow-argv-secret",
            "--hashlock-phrase=--json",
            "--no-engraving-card",
        ])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "the `=` spelling is deliberate and must still admit it: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "hash:329367945b164ccb91c6b124ab903227e34f468e9f82c5806b1ca4a194d4c613"
    );
}

/// `--out` is 0600 (owner-only) on every source -- and "every source" is TWO
/// code paths, not one: the four re-derivable sources go through
/// `out::write_artifact` and `--random` through `out::write_artifact_create_new`,
/// whose `OpenOptions::mode(0o600)` is its own line of code. The first draft of
/// this test claimed the general case and exercised the phrase source only, so
/// the `--random` writer's mode was untested (post-impl review M-3).
#[cfg(unix)]
#[test]
fn out_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let mode_of = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;

    // write_artifact: the phrase source, and an ms1 source for a second row.
    let p = dir.path().join("phrase.txt");
    assert!(ms()
        .args([
            "hashlock",
            "--hashlock-phrase-stdin",
            "--out",
            p.to_str().unwrap(),
            "--no-engraving-card"
        ])
        .write_stdin(PHRASE)
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(mode_of(&p), 0o600, "phrase source");

    let h = dir.path().join("hex.txt");
    assert!(ms()
        .args([
            "hashlock",
            "--hex",
            "-",
            "--out",
            h.to_str().unwrap(),
            "--no-engraving-card"
        ])
        .write_stdin(HEX32)
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(mode_of(&h), 0o600, "--hex source");

    // write_artifact_create_new: the OTHER writer, and the one holding the only
    // copy of a value that exists nowhere else.
    let r = dir.path().join("random.txt");
    assert!(ms()
        .args([
            "hashlock",
            "--random",
            "--out",
            r.to_str().unwrap(),
            "--no-engraving-card"
        ])
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(
        mode_of(&r),
        0o600,
        "--random source (write_artifact_create_new)"
    );
}

// ---------------------------------------------------------------------------
// ms-3 rows HD-* (design/FIX_ms_hashlock_phrase_dash.md section 7):
// `--hashlock-phrase -` reads stdin, byte-identical to `--hashlock-phrase-stdin`.
// ---------------------------------------------------------------------------

const HASH_PH_SHA256: &str =
    "hash:3cf5d421caf2a9c8eb9de1d400866ea7d475e6ba978861bb0167a37cb70a4c12";
const HASH_SPACE_DASH_SHA256: &str =
    "hash:d8cf8c3c1b49a0067f5621d2ba8e214326be047d7ac69d6425ce1d2578e7bdd3";

fn run_hl(args: &[&str], stdin: &[u8]) -> (String, String, Option<i32>) {
    let out = ms()
        .args(args)
        .write_stdin(stdin.to_vec())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// HD-A. MUTATION: keep the refusal arm; derive `-` from the literal byte;
/// leave the label `phrase (argv, admitted)`; strip differently from
/// `read_phrase_stdin`; decode the stream as UTF-8 first.
#[test]
fn hd_a_dash_reads_stdin_byte_identical() {
    let inputs: [Vec<u8>; 7] = [
        format!("{PHRASE}\n").into_bytes(),
        format!("{PHRASE}\r\n").into_bytes(),
        PHRASE.as_bytes().to_vec(),
        format!("{PHRASE}\n\n").into_bytes(),
        format!(" {PHRASE} \n").into_bytes(),
        Vec::new(),
        [PHRASE.as_bytes(), b"\xff\n"].concat(),
    ];
    let extras: [&[&str]; 3] = [&[], &["--json", "--emit-record"], &["--method", "sha256"]];
    let mut n = 0;
    for input in &inputs {
        for extra in extras {
            let mut a = vec!["hashlock", "--kind", "sha256", "--hashlock-phrase", "-"];
            a.extend_from_slice(extra);
            let mut b = vec!["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"];
            b.extend_from_slice(extra);
            let ra = run_hl(&a, input);
            let rb = run_hl(&b, input);
            assert_eq!(ra, rb, "input {input:?} extra {extra:?}");
            n += 1;
        }
    }
    assert_eq!(n, 21);
}

/// HD-A2. MUTATION: empty stdin taken as the passphrase-style empty default.
#[test]
fn hd_a2_dash_empty_stdin_is_the_empty_refusal() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            "-",
            "--no-engraving-card",
        ],
        b"",
    );
    assert_eq!(code, Some(2), "{se}");
    assert!(so.is_empty(), "{so}");
    assert!(se.contains("the hashlock phrase is empty"), "{se}");
}

/// HD-A3. MUTATION: D1 applied to the space spelling only.
#[test]
fn hd_a3_equals_dash_reads_stdin() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase=-",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(0), "{se}");
    assert!(so.contains(HASH_PH_SHA256), "{so}");
}

/// HD-A4. MUTATION: `-` under the allow flag treated as admitted material.
#[test]
fn hd_a4_allow_flag_dash_still_reads_stdin() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--allow-argv-secret",
            "--hashlock-phrase",
            "-",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(0), "{se}");
    assert!(so.contains(HASH_PH_SHA256), "{so}");
}

/// HD-B1. MUTATION: rewrite `-` to the stdin flag before `pick_source`.
#[test]
fn hd_b1_dash_with_stdin_flag_is_two_sources() {
    let want = "--hashlock-phrase and --hashlock-phrase-stdin were both given; exactly one source";
    for args in [
        [
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            "-",
            "--hashlock-phrase-stdin",
            "--no-engraving-card",
        ],
        [
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase-stdin",
            "--hashlock-phrase",
            "-",
            "--no-engraving-card",
        ],
    ] {
        let (so, se, code) = run_hl(&args, format!("{PHRASE}\n").as_bytes());
        assert_eq!(code, Some(64), "{se}");
        assert!(so.is_empty(), "{so}");
        assert!(se.contains(want), "{se}");
    }
}

/// HD-B2. MUTATION: as HD-B1.
#[test]
fn hd_b2_dash_with_hex_dash_is_two_sources() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            "-",
            "--hex",
            "-",
            "--no-engraving-card",
        ],
        b"",
    );
    assert_eq!(code, Some(64), "{se}");
    assert!(so.is_empty(), "{so}");
    assert!(
        se.contains("--hashlock-phrase and --hex were both given; exactly one source"),
        "{se}"
    );
}

/// HD-B3. MUTATION: as HD-B1.
#[test]
fn hd_b3_dash_with_positional_dash_is_two_sources() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            "-",
            "-",
            "--no-engraving-card",
        ],
        b"",
    );
    assert_eq!(code, Some(64), "{se}");
    assert!(so.is_empty(), "{so}");
    assert!(
        se.contains("--hashlock-phrase and an ms1 string (argument, `-`, or --in FILE) were both given; exactly one source"),
        "{se}"
    );
}

/// HD-C. MUTATION: the old refusal text kept on any path.
#[test]
fn hd_c_old_refusal_text_gone() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            "-",
            "--json",
            "--emit-record",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert!(!so.contains("is not a channel"), "{so}");
    assert!(!se.contains("is not a channel"), "{se}");
    assert_eq!(code, Some(0), "{se}");
    assert!(so.contains("\"source\":\"phrase (stdin)\""), "{so}");
}

/// HD-D1. MUTATION: the guard still trims, so ` -` is the stdin channel.
#[test]
fn hd_d1_space_dash_is_material_refused() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--hashlock-phrase",
            " -",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(8), "{se}");
    assert!(so.is_empty(), "{so}");
    assert!(se.contains("is a hashlock phrase"), "{se}");
}

/// HD-D2 (guard row). MUTATION: D4 overreaching, ` -` read as stdin under
/// the allow flag (gives `hash:3cf5d421...`).
#[test]
fn hd_d2_space_dash_admitted_is_literal() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--allow-argv-secret",
            "--hashlock-phrase",
            " -",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(0), "{se}");
    assert!(so.contains(HASH_SPACE_DASH_SHA256), "{so}");
}

/// HD-D3. MUTATION: D4 applied to `is_channel` only (exit 0, `hash:56889094...`).
#[test]
fn hd_d3_dash_space_admitted_is_flag_shaped() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--allow-argv-secret",
            "--hashlock-phrase",
            "- ",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(64), "{se}");
    assert!(so.is_empty(), "{so}");
    assert!(
        se.contains("--hashlock-phrase was given \"- \", which is a flag and not a value"),
        "{se}"
    );
}

/// HD-D4. MUTATION: the flag-shape test trimmed at the end only, or `shown`
/// printing the trimmed value (`"-"`); D4 applied to `is_channel` only.
#[test]
fn hd_d4_dash_newline_admitted_is_flag_shaped() {
    let (so, se, code) = run_hl(
        &[
            "hashlock",
            "--kind",
            "sha256",
            "--allow-argv-secret",
            "--hashlock-phrase",
            "-\n",
            "--no-engraving-card",
        ],
        format!("{PHRASE}\n").as_bytes(),
    );
    assert_eq!(code, Some(64), "{se}");
    assert!(so.is_empty(), "{so}");
    // The Debug form: backslash and n as two characters.
    assert!(
        se.contains("--hashlock-phrase was given \"-\\n\", which is a flag and not a value"),
        "{se}"
    );
}
