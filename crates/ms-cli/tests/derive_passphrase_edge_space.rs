//! `ms derive` makes keys, as `mnemonic convert` does: a passphrase that
//! begins or ends with a space, a tab or a byte-order mark is refused (spec
//! §6j J4, exit 8); `--passphrase-exact` uses it as given. Test seed only.

use std::process::Output;

use assert_cmd::Command;

/// "abandon ×11 about" as an ms1 card.
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const EDGE: &str = "begins or ends with spaces, tabs or a byte-order mark, so it was not used. Remove them; or, if they are part of the passphrase, give --passphrase-exact, here and every time this passphrase is read.";
const ONLY: &str = "held only spaces, tabs or a byte-order mark. To use them as the passphrase, give --passphrase-exact; for no passphrase, leave out ";

/// Every character §6j J4 step (3) names, and U+FEFF of step (2).
const EDGES: [char; 18] = [
    '\t', ' ', '\u{a0}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}',
    '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{202f}', '\u{205f}', '\u{3000}',
    '\u{feff}',
];

fn derive(args: &[&str], stdin: &str, env: Option<&str>) -> Output {
    let mut card = tempfile::NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut card, format!("{CARD}\n").as_bytes()).unwrap();
    let mut c = Command::cargo_bin("ms").unwrap();
    c.arg("derive").arg("--in").arg(card.path()).args(args);
    if let Some(v) = env {
        c.env("PP", v);
    }
    c.write_stdin(stdin.as_bytes().to_vec()).output().unwrap()
}

fn refused(o: &Output, line: &str) {
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(8), "{err}");
    assert!(o.stdout.is_empty(), "{err}");
    assert!(err.lines().any(|l| l == line), "want {line:?} in:\n{err}");
    assert!(!err.contains("TREZOR"), "{err}");
}

fn fingerprint(o: &Output) -> String {
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("master_fingerprint:"))
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn every_edge_character_is_refused_at_either_end() {
    let line = format!("error: the passphrase from stdin {EDGE}");
    for c in EDGES {
        for pp in [format!("{c}TREZOR"), format!("TREZOR{c}")] {
            refused(&derive(&["--passphrase-stdin"], &pp, None), &line);
        }
    }
    // A second line end does not hide the space before it.
    for pp in ["TREZOR \n\n", "TREZOR \r\n"] {
        refused(&derive(&["--passphrase-stdin"], pp, None), &line);
    }
}

#[test]
fn every_way_in_is_refused_and_named() {
    refused(
        &derive(&["--passphrase", "-"], "TREZOR ", None),
        &format!("error: the passphrase from stdin {EDGE}"),
    );
    refused(
        &derive(&["--passphrase", "@env:PP"], "", Some("TREZOR ")),
        &format!("error: the passphrase from environment variable PP {EDGE}"),
    );
    refused(
        &derive(
            &["--allow-argv-secret", "--passphrase", "TREZOR "],
            "",
            None,
        ),
        &format!("error: the passphrase from the command line {EDGE}"),
    );
    // Under --json an error is the envelope on stdout.
    let o = derive(&["--passphrase-stdin", "--json"], "TREZOR ", None);
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(o.status.code(), Some(8), "{out}");
    assert!(
        out.contains(EDGE.split(',').next().unwrap()) && !out.contains("master_fingerprint"),
        "{out}"
    );
}

#[test]
fn only_edge_characters_say_how_to_give_none() {
    refused(
        &derive(&["--passphrase-stdin"], "   \n", None),
        &format!("error: the passphrase from stdin {ONLY}--passphrase-stdin."),
    );
    refused(
        &derive(&["--passphrase", "@env:PP"], "", Some("\t")),
        &format!("error: the passphrase from environment variable PP {ONLY}--passphrase."),
    );
}

#[test]
fn passphrase_exact_uses_the_characters_as_given() {
    for (pp, want) in [(" TREZOR", "ad5f94f4"), ("TREZOR ", "1727e924")] {
        let o = derive(&["--passphrase-stdin", "--passphrase-exact"], pp, None);
        assert_eq!(fingerprint(&o), want);
    }
}

#[test]
fn a_passphrase_with_no_edge_space_is_as_before() {
    for (pp, want) in [("TREZOR", "b4e3f5ed"), ("TREZOR\n", "b4e3f5ed")] {
        assert_eq!(
            fingerprint(&derive(&["--passphrase-stdin"], pp, None)),
            want
        );
    }
    // A leading spacing accent is not a space (judged before NFKD), and a
    // space inside is the passphrase's own.
    for pp in ["\u{b4}TREZOR", "TRE ZOR", ""] {
        fingerprint(&derive(&["--passphrase-stdin"], pp, None));
    }
    // The flag with no passphrase changes nothing.
    assert_eq!(
        fingerprint(&derive(&["--passphrase-exact"], "", None)),
        "73c5da0a"
    );
}
