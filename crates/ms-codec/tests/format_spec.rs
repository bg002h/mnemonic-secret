//! The text of the format, `design/SPEC_ms1_format.md`, against the program: its tables,
//! its reader (run with python3) and its examples, and the texts that lead to it.

use ms_codec::codex32::{Codex32String, Fe};
use ms_codec::consts::{
    MNEM_LANGUAGE_NAMES, VALID_ENTR_LENGTHS, VALID_MNEM_STR_LENGTHS, VALID_PREIMAGE_STR_LENGTHS,
    VALID_STR_LENGTHS,
};
use ms_codec::{
    combine_shares, combine_shares_with_leftover_bits, decode, decode_with_correction,
    leftover_bits, Payload, Result, Tag,
};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NAME: &str = "design/SPEC_ms1_format.md";
/// What both READMEs say about a program made for BIP-93 master seeds.
const WARNING: &str = "A program made for BIP-93 master seeds before August 2026 reads an ms1 plate as another wallet, without an error.";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text(name: &str) -> String {
    std::fs::read_to_string(root().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The rows of the table whose head line starts with `head`, cells without backticks.
fn table(head: &str) -> Vec<Vec<String>> {
    let spec = text(NAME);
    let mut lines = spec.lines().skip_while(|l| !l.starts_with(head));
    assert!(lines.next().is_some(), "no table {head:?}");
    lines
        .skip(1)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().replace('`', ""))
                .collect()
        })
        .collect()
}

fn numbers(cell: &str) -> Vec<usize> {
    cell.split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

fn plates(cell: &str) -> Vec<String> {
    cell.split_whitespace().map(String::from).collect()
}

fn read(plates: &[String]) -> Result<(Tag, Payload)> {
    match plates {
        [one] => decode(one),
        many => combine_shares(many),
    }
}

/// The left-over bits of a single, or of the secret that shares give.
fn left_over(plates: &[String]) -> u8 {
    match plates {
        [one] => leftover_bits(one).unwrap(),
        many => combine_shares_with_leftover_bits(many).unwrap().2,
    }
}

/// Example rows whose left-over bits are 0, and whose are not.
const EXAMPLES: &str = "| plates | kind |";
const OTHER_BITS: &str = "| plates with other left-over bits | kind |";

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |s, x| s + &format!("{x:02x}"))
}

/// kind, language number or `-`, value
fn shown(p: &Payload) -> [String; 3] {
    match p {
        Payload::Entr(e) => ["entr".into(), "-".into(), hex(e)],
        Payload::Mnem { language, entropy } => ["mnem".into(), language.to_string(), hex(entropy)],
        Payload::Preimage(x) => ["preimage".into(), "-".into(), hex(&x[..])],
        _ => panic!("a kind the text does not have"),
    }
}

/// An example row as `shown` gives it: the language name becomes its number.
fn wanted(row: &[String]) -> [String; 3] {
    let language = MNEM_LANGUAGE_NAMES
        .iter()
        .position(|n| *n == row[2])
        .map_or("-".to_string(), |n| n.to_string());
    [row[1].clone(), language, row[3].clone()]
}

#[test]
fn every_entry_text_names_the_format() {
    for name in [
        "README.md",
        "crates/ms-codec/README.md",
        "crates/ms-codec/src/lib.rs",
        "design/SPEC_ms_v0_1.md",
        "design/SPEC_ms_v0_2_kofn.md",
        "design/SPEC_ms_mnem_wordlist_language.md",
        "design/SPEC_ms_hashlock.md",
    ] {
        assert!(
            text(name).contains("SPEC_ms1_format.md"),
            "{name} does not name {NAME}"
        );
    }
}

#[test]
fn the_tables_are_those_of_the_program() {
    let kinds = table("| first byte | kind |");
    let program: [([&str; 3], &[usize], &[usize]); 3] = [
        (
            ["0x00", "entr", "entr"],
            VALID_ENTR_LENGTHS,
            VALID_STR_LENGTHS,
        ),
        (
            ["0x02", "mnem", "entr"],
            VALID_ENTR_LENGTHS,
            VALID_MNEM_STR_LENGTHS,
        ),
        (
            ["0x03", "preimage", "hash"],
            &[32],
            VALID_PREIMAGE_STR_LENGTHS,
        ),
    ];
    assert_eq!(kinds.len(), program.len());
    for (row, (names, bytes, characters)) in kinds.iter().zip(program) {
        assert_eq!(row[..3], names);
        assert_eq!(numbers(row[3].split(" of ").next().unwrap()), bytes);
        assert_eq!(numbers(&row[4]), characters);
    }
    let languages = table("| number | language |");
    assert_eq!(languages.len(), MNEM_LANGUAGE_NAMES.len());
    for (i, row) in languages.iter().enumerate() {
        assert_eq!(row[0], i.to_string());
        assert_eq!(row[1], MNEM_LANGUAGE_NAMES[i]);
        assert_eq!(row[2], format!("{}.txt", row[1].replace('-', "_")));
    }
}

/// The numbers in the sentences: the alphabet of section 1, the constant and the bounds of section 3.
#[test]
fn the_sentences_name_the_numbers_of_the_program() {
    let spec = text(NAME);
    let row = spec
        .split("counted from 0:\n\n    ")
        .nth(1)
        .and_then(|s| s.lines().next())
        .expect("the alphabet");
    assert_eq!(row.len(), 32);
    for (value, c) in row.chars().enumerate() {
        assert_eq!(Fe::from_char(c).unwrap().to_u8() as usize, value, "{c}");
    }
    // The reader's own constant is held by `the_reader_in_the_text_reads_the_examples`.
    let target = spec
        .split("TARGET = ")
        .nth(1)
        .and_then(|s| s.lines().next())
        .expect("the constant");
    assert!(spec.contains(&format!("must give `{target}`")), "{target}");

    let bounds = "puts up to 4 wrong characters right, or fills up to 8 unreadable characters";
    assert!(spec.contains(bounds), "{NAME} does not say: {bounds}");
    let plate = &plates(&table(EXAMPLES)[0][0])[0];
    let damaged = |n: usize, mark: Option<char>| -> String {
        let at = |i: usize| i >= 10 && (i - 10) % 4 == 0 && (i - 10) / 4 < n;
        let other = |c: char| if c == 'q' { 'p' } else { 'q' };
        let put = |(i, c)| if at(i) { mark.unwrap_or(other(c)) } else { c };
        plate.chars().enumerate().map(put).collect()
    };
    let mended = |s: String| decode_with_correction(&s).map(|(_, p, _)| p).ok();
    let whole = decode(plate).map(|(_, p)| p).ok();
    assert_eq!(mended(damaged(4, None)), whole);
    assert_ne!(mended(damaged(5, None)), whole);
    assert_eq!(mended(damaged(8, Some('?'))), whole);
    assert_ne!(mended(damaged(9, Some('?'))), whole);
}

#[test]
fn the_examples_read_as_they_say() {
    let rows = table(EXAMPLES);
    let mut seen = std::collections::BTreeSet::new();
    for row in &rows {
        let p = plates(&row[0]);
        let (_, got) = read(&p).unwrap_or_else(|e| panic!("{}: {e}", row[0]));
        assert_eq!(shown(&got), wanted(row), "{}", row[0]);
        assert_eq!(left_over(&p), 0, "{}", row[0]);
        seen.insert((row[1].clone(), row[2].clone(), p.len() > 1));
    }
    // entr and preimage, as a single and as shares; mnem in ten languages; mnem as shares
    assert_eq!(seen.len(), 2 * 2 + MNEM_LANGUAGE_NAMES.len() + 1);
    let others = table(OTHER_BITS);
    assert_eq!(others.len(), 4);
    for row in &others {
        let p = plates(&row[0]);
        assert_eq!(shown(&read(&p).unwrap().1), wanted(row), "{}", row[0]);
        assert_ne!(left_over(&p), 0, "{}", row[0]);
    }
    let refused = table("| plates | refused");
    assert_eq!(refused.len(), 10);
    for row in &refused {
        assert!(read(&plates(&row[0])).is_err(), "read: {}", row[1]);
    }
}

#[test]
fn the_reader_in_the_text_reads_the_examples() {
    let spec = text(NAME);
    let program = spec
        .split("```python\n")
        .nth(1)
        .and_then(|s| s.split("```").next())
        .expect("the reader");
    let run = |cell: &str| {
        let mut child = Command::new("python3")
            .args(["-I", "-c", program])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("python3");
        let typed = plates(cell).join("\n") + "\n";
        let mut input = child.stdin.take().unwrap();
        input.write_all(typed.as_bytes()).unwrap();
        drop(input);
        let out = child.wait_with_output().unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap().trim().to_string(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    for (rows, note) in [
        (EXAMPLES, ""),
        (OTHER_BITS, "note: the left-over bits are not 0\n"),
    ] {
        for row in table(rows) {
            let (ok, said, stderr) = run(&row[0]);
            assert!(ok, "{}: {stderr}", row[0]);
            assert_eq!(said, wanted(&row).join(" "), "{}", row[0]);
            assert_eq!(stderr, note, "{}", row[0]);
        }
    }
    for row in table("| plates | refused") {
        let (ok, _, wrong) = run(&row[0]);
        assert!(!ok && wrong.starts_with("refused: "), "{}: {wrong}", row[1]);
    }
}

/// The rule for the left-over bits, for writers and for readers.
#[test]
fn the_text_binds_a_writer_and_a_reader_of_the_left_over_bits() {
    let spec = text(NAME);
    for rule in [
        "A writer MUST write the left-over bits as 0 in a single, and in the secret of a share set.",
        "A reader reads the plate whatever they are, and says so when they are not 0",
    ] {
        assert!(spec.contains(rule), "{NAME} does not say: {rule}");
    }
}

/// BIP-93 before August 2026 took any 16 to 64 bytes as a master seed. The vendored
/// codex32 module still reads by that text.
#[test]
fn an_earlier_bip93_reader_takes_every_example_as_a_master_seed_and_the_readmes_say_so() {
    for row in table(EXAMPLES) {
        let all: Vec<Codex32String> = plates(&row[0])
            .into_iter()
            .map(|p| Codex32String::from_string(p).unwrap())
            .collect();
        let secret = match &all[..] {
            [one] => one.clone(),
            many => Codex32String::interpolate_at(many, Fe::S).unwrap(),
        };
        let seed = secret.parts().data();
        assert!((16..=64).contains(&seed.len()), "{}", row[0]);
        assert_ne!(hex(&seed), row[3], "{}", row[0]);
    }
    for name in ["README.md", "crates/ms-codec/README.md"] {
        assert!(
            text(name).contains(WARNING),
            "{name} does not say: {WARNING}"
        );
    }
}
