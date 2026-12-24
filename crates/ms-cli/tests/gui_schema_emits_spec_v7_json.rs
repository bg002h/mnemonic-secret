//! `ms gui-schema` emits SPEC §7 JSON matching the `mnemonic-gui` schema-mirror contract.
//!
//! Tests the SPEC §7 invariants (Phase C.2 of `mnemonic-gui` v0.2):
//! - exits 0
//! - parseable JSON
//! - `version == 1`
//! - `cli == "ms"`
//! - `encode`, `decode`, `verify` subcommands present
//! - `encode --phrase` and `encode --hex` present as flags
//! - `encode --language` is `dropdown` with hyphenated `chinese-simplified` /
//!   `chinese-traditional` choices (not `simplifiedchinese` / `traditionalchinese`).

use assert_cmd::Command;
use serde_json::Value;

fn run_gui_schema() -> Value {
    let out = Command::cargo_bin("ms")
        .unwrap()
        .arg("gui-schema")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let s = String::from_utf8(out).expect("gui-schema stdout is utf-8");
    serde_json::from_str(&s).expect("gui-schema stdout parses as JSON")
}

fn find_subcommand<'a>(root: &'a Value, name: &str) -> &'a Value {
    let subs = root["subcommands"]
        .as_array()
        .expect("subcommands is array");
    subs.iter()
        .find(|s| s["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("subcommand '{}' not present", name))
}

fn find_flag<'a>(sub: &'a Value, name: &str) -> &'a Value {
    let flags = sub["flags"].as_array().expect("flags is array");
    flags
        .iter()
        .find(|f| f["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("flag '{}' not present on subcommand", name))
}

#[test]
fn gui_schema_exits_zero_and_emits_parseable_json() {
    // success() in run_gui_schema asserts exit 0; the helper also runs the
    // JSON parse — both invariants in one go.
    let v = run_gui_schema();
    assert!(v.is_object(), "root must be an object");
}

#[test]
fn gui_schema_version_is_1() {
    let v = run_gui_schema();
    assert_eq!(
        v["version"].as_u64(),
        Some(1),
        "SPEC §7: version field must be 1"
    );
}

#[test]
fn gui_schema_cli_is_ms() {
    let v = run_gui_schema();
    assert_eq!(
        v["cli"].as_str(),
        Some("ms"),
        "SPEC §7: cli field must be \"ms\""
    );
}

#[test]
fn gui_schema_contains_encode_decode_verify() {
    let v = run_gui_schema();
    for name in ["encode", "decode", "verify"] {
        find_subcommand(&v, name); // panics on missing
    }
}

#[test]
fn gui_schema_does_not_self_reference() {
    // The `gui-schema` subcommand itself MUST NOT appear in the JSON it
    // emits — GUI doesn't surface it, and including it would create a
    // recursive surface entry.
    let v = run_gui_schema();
    let subs = v["subcommands"].as_array().unwrap();
    assert!(
        !subs
            .iter()
            .any(|s| s["name"].as_str() == Some("gui-schema")),
        "gui-schema must not appear in its own subcommands list"
    );
}

#[test]
fn gui_schema_encode_has_phrase_and_hex_flags() {
    let v = run_gui_schema();
    let encode = find_subcommand(&v, "encode");
    find_flag(encode, "--phrase");
    find_flag(encode, "--hex");
}

#[test]
fn gui_schema_encode_language_is_dropdown_with_hyphenated_chinese() {
    let v = run_gui_schema();
    let encode = find_subcommand(&v, "encode");
    let language = find_flag(encode, "--language");
    assert_eq!(
        language["kind"].as_str(),
        Some("dropdown"),
        "--language must be a dropdown"
    );
    let choices: Vec<&str> = language["choices"]
        .as_array()
        .expect("dropdown choices must be an array")
        .iter()
        .map(|c| c.as_str().expect("choice must be a string"))
        .collect();
    // SPEC §7: hyphenated kebab-case matches the bip39-wordlist convention
    // used end-to-end through stdout / --json output. The bug case the
    // GUI would catch is the bip39::Language `SimplifiedChinese` debug name
    // leaking as `simplifiedchinese` — assert the kebab form is what we emit.
    assert!(
        choices.contains(&"chinese-simplified"),
        "expected \"chinese-simplified\" in dropdown choices; got {:?}",
        choices
    );
    assert!(
        choices.contains(&"chinese-traditional"),
        "expected \"chinese-traditional\" in dropdown choices; got {:?}",
        choices
    );
    assert!(
        !choices.iter().any(|c| c == &"simplifiedchinese"),
        "found bip39 debug name \"simplifiedchinese\" — should be \"chinese-simplified\""
    );
}

#[test]
fn gui_schema_decode_positional_ms1_is_optional() {
    // SPEC §2.2: `ms decode [MS1]` — positional is optional (stdin fallback).
    let v = run_gui_schema();
    let decode = find_subcommand(&v, "decode");
    let positionals = decode["positionals"].as_array().expect("positionals array");
    let ms1 = positionals
        .iter()
        .find(|p| p["name"].as_str() == Some("ms1"))
        .expect("ms1 positional present");
    assert_eq!(
        ms1["required"].as_bool(),
        Some(false),
        "ms decode ms1 positional must be optional"
    );
    assert_eq!(
        ms1["repeating"].as_bool(),
        Some(false),
        "ms decode ms1 positional must not be repeating"
    );
}

#[test]
fn gui_schema_json_flags_are_boolean_kind() {
    let v = run_gui_schema();
    for sub_name in ["encode", "decode", "inspect", "verify"] {
        let sub = find_subcommand(&v, sub_name);
        let json = find_flag(sub, "--json");
        assert_eq!(
            json["kind"].as_str(),
            Some("boolean"),
            "--json on {} must be kind=boolean",
            sub_name
        );
        assert!(
            json["choices"].is_null(),
            "--json on {} must have null choices (kind=boolean)",
            sub_name
        );
    }
}

#[test]
fn gui_schema_vectors_subcommand_present_with_pretty_flag() {
    // SPEC §2.5: `ms vectors --pretty` boolean flag.
    let v = run_gui_schema();
    let vectors = find_subcommand(&v, "vectors");
    let pretty = find_flag(vectors, "--pretty");
    assert_eq!(pretty["kind"].as_str(), Some("boolean"));
}

#[test]
fn gui_schema_inspect_subcommand_present() {
    let v = run_gui_schema();
    let inspect = find_subcommand(&v, "inspect");
    // inspect has only --json flag and one ms1 positional.
    find_flag(inspect, "--json");
    let positionals = inspect["positionals"]
        .as_array()
        .expect("positionals array");
    assert!(
        positionals
            .iter()
            .any(|p| p["name"].as_str() == Some("ms1")),
        "inspect must have an ms1 positional"
    );
}

// ---------------------------------------------------------------------------
// P2 row 13 — THE SCHEMA STILL DESCRIBES THE BINARY.
//
// `ms gui-schema` is clap-derived, so it follows the flag surface
// automatically. This entry asserts that it DID, and it asserts an ARITHMETIC
// rather than a presence, so a flag that failed to reach the schema goes RED on
// the count instead of on a reader's attention.
//
// Measured baseline before P2: 10 subcommands carrying 36 flags -- derive 9,
// encode 7, decode 2, inspect 1, verify 3, vectors 1, gen-man 1, repair 2,
// split 8, combine 2. P2 adds `--in` on the eight material verbs (+8),
// `--allow-argv-secret` on the same eight (+8), and `--out` on encode, split
// and repair (+3). 36 + 19 = 55.
//
// The `mnemonic-gui` schema mirror is NOT regenerated here -- §7 gives that to
// P3, and F-283 records that P2 is when it goes stale for `ms`.
// ---------------------------------------------------------------------------

const MATERIAL_VERBS: [&str; 8] = [
    "derive", "encode", "decode", "inspect", "verify", "repair", "split", "combine",
];

fn schema_json() -> serde_json::Value {
    let out = assert_cmd::Command::cargo_bin("ms")
        .unwrap()
        .arg("gui-schema")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "gui-schema must exit 0");
    serde_json::from_slice(&out.stdout).expect("gui-schema emits JSON")
}

fn flags_of<'a>(v: &'a serde_json::Value, verb: &str) -> Vec<&'a str> {
    v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == verb)
        .unwrap_or_else(|| panic!("no subcommand {verb}"))["flags"]
        .as_array()
        .map(|a| a.iter().map(|f| f["name"].as_str().unwrap()).collect())
        .unwrap_or_default()
}

#[test]
fn the_schema_names_every_flag_p2_added_and_the_total_is_79() {
    let v = schema_json();
    for verb in MATERIAL_VERBS {
        let flags = flags_of(&v, verb);
        assert!(
            flags.contains(&"--in"),
            "{verb} must carry --in in the schema; has {flags:?}"
        );
        assert!(
            flags.contains(&"--allow-argv-secret"),
            "{verb} must carry --allow-argv-secret in the schema; has {flags:?}"
        );
    }
    for verb in ["encode", "split", "repair", "decode", "combine"] {
        assert!(
            flags_of(&v, verb).contains(&"--out"),
            "{verb} must carry --out in the schema"
        );
    }
    // Daybreak BRIAN-1 and BRIAN-4: `--replace` is on encode, repair, hashlock, decode and combine
    // and on no other verb; there is no `--also-print-secret` anywhere.
    for verb in ["encode", "repair", "hashlock", "decode", "combine"] {
        assert!(
            flags_of(&v, verb).contains(&"--replace"),
            "{verb} must carry --replace in the schema"
        );
    }
    for sc in v["subcommands"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let flags = flags_of(&v, name);
        if !["encode", "repair", "hashlock", "decode", "combine"].contains(&name) {
            assert!(
                !flags.contains(&"--replace"),
                "{name} must not carry --replace"
            );
        }
        assert!(
            !flags.contains(&"--also-print-secret"),
            "{name} must not carry --also-print-secret"
        );
    }
    // ...and gen-man's --out, the OTHER meaning, is still described too.
    assert!(flags_of(&v, "gen-man").contains(&"--out"));

    let total: usize = v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["flags"].as_array().map(|a| a.len()).unwrap_or(0))
        .sum();
    assert_eq!(
        total, 79,
        "(Daybreak: 70 plus --out x2 (decode, combine) and --replace x5 (encode, repair, hashlock, \
         decode, combine).) \
         Then `ms hashlock --random-phrase` and `ms derive --passphrase-exact` (12-24). \
         36 before P2, plus --in x8, --allow-argv-secret x8 and --out x3 (55), \
         plus `ms hashlock`'s FIFTEEN (--hashlock-phrase, \
         --hashlock-phrase-stdin, --hex, --in, --random, --method, --out, \
         --json, --no-engraving-card, --emit-record, --group-size, --separator, \
         --allow-argv-secret, --kind, --phrase-looks-like-digest-ok; `<MS1>` is \
         a positional, not a flag). F-597 narrowed this from every flag to \
         every VISIBLE flag -- `hide = true` args are skipped, and \
         `the_hidden_trap_flag_is_on_the_binary_and_not_in_the_schema` is what \
         keeps that exclusion honest. A different total means a flag reached \
         the binary and not the schema, or the reverse -- either way the GUI's \
         mirror would be describing a different program.\n\
         \n\
         --phrase-looks-like-digest-ok is F-539: a phrase of exactly 40 or 64 \
         hex characters warns and stops, and this flag is the confirmation. It \
         is NOT a refusal -- an operator who really chose an all-hex phrase \
         passes it and proceeds (operator ruling 2026-09-16).\n\
         \n\
         NOTE the function name said `_is_67` while the assertion said 69: the \
         name is not the gate and had drifted two flags behind it."
    );
}

/// F-597: the hidden-arg exclusion, asserted from BOTH sides.
///
/// `derive --phrase-stdin` exists only to be refused (a name operators reach
/// for, which clap answered by suggesting `--passphrase-stdin` -- a different
/// secret). It is `hide = true`, and `reflect_subcommand` skips hidden args, so
/// the GUI never offers a control whose every outcome is an error.
///
/// One-sided assertions do not gate this. "Not in the schema" is equally true
/// of a flag that was deleted, and "on the binary" says nothing about the
/// mirror. Both halves together are what make the count above mean "every
/// VISIBLE flag" rather than "every flag we happened to reflect".
#[test]
fn the_hidden_trap_flag_is_on_the_binary_and_not_in_the_schema() {
    let v = schema_json();
    assert!(
        !flags_of(&v, "derive").contains(&"--phrase-stdin"),
        "the hidden trap flag reached the GUI schema: {:?}",
        flags_of(&v, "derive")
    );
    // ...and it IS on the binary, refusing. Without this half the test passes
    // just as well after someone deletes the flag entirely.
    let out = Command::cargo_bin("ms")
        .unwrap()
        .args(["derive", "--phrase-stdin"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("there is no --phrase-stdin"),
        "the flag is gone from the binary too, so nothing catches the \
         --passphrase-stdin suggestion any more:\n{err}"
    );
    // The visible sibling must still be visible -- the exclusion is about
    // hidden args, not about anything whose name looks similar.
    assert!(flags_of(&v, "derive").contains(&"--passphrase-stdin"));
}
