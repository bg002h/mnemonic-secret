//! The argv refusal prints command lines to use instead. Each is run here as printed, together with
//! the options the refusal says it leaves out, and must give the card, record or wallet that the
//! refused command asks for (what `--allow-argv-secret` gives). Published test data only.

use assert_cmd::Command;
use std::path::Path;
use std::process::Output;

const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const HEX: &str = "00000000000000000000000000000000";
const HEX64: &str = "0101010101010101010101010101010101010101010101010101010101010101";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const HASH_PHRASE: &str = "correct horse battery staple again";
const PASSPHRASE: &str = "TREZOR";
const LEAD: &str = "These lines leave out options of your command. Give them again: ";

fn run(dir: &Path, args: &[String], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .current_dir(dir)
        .env("MS_PW", PASSPHRASE)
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

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| a.to_string()).collect()
}

/// The value the command gives to `option`, as `--option value` or `--option=value`.
fn value_of(args: &[&str], option: &str) -> Option<String> {
    args.iter().enumerate().find_map(|(i, a)| {
        if let Some(v) = a.strip_prefix(&format!("{option}=")) {
            return Some(v.to_string());
        }
        let next = args.get(i + 1).filter(|v| !v.starts_with('-'));
        (*a == option).then(|| next.map_or(String::new(), |v| v.to_string()))
    })
}

/// What a result says, whatever share set was drawn.
fn meaning(dir: &Path, o: &Output) -> String {
    let text = out_s(o);
    if !text.starts_with("ms12") {
        return text;
    }
    let combined = run(dir, &strings(&["combine", "-", "--to", "ms1"]), &text);
    assert_eq!(combined.status.code(), Some(0), "{}", err_s(&combined));
    format!("{} shares of {}", text.lines().count(), out_s(&combined))
}

fn french_seed() -> String {
    bip39::Mnemonic::from_entropy_in(bip39::Language::French, &[0x5a; 16])
        .unwrap()
        .to_string()
}

#[test]
fn every_printed_way_out_gives_what_was_asked_for() {
    let french = french_seed();
    let french = french.as_str();
    let cases: Vec<Vec<&str>> = vec![
        vec!["derive", "--phrase", SEED],
        vec![
            "derive",
            "--origin-path",
            "bip84",
            "--account=3",
            "--network",
            "testnet",
            "--phrase",
            SEED,
        ],
        vec!["derive", "--language", "french", "--phrase", french],
        vec!["derive", "--passphrase", "@env:MS_PW", "--phrase", SEED],
        vec!["derive", "--phrase", SEED, "--passphrase", PASSPHRASE],
        vec!["derive", "--hex", HEX, "--passphrase", PASSPHRASE],
        vec!["derive", "--hex", HEX, "--passphrase=@env:MS_PW", "--json"],
        vec!["derive", "--hex", HEX, "--template", "bip48-p2tr"],
        vec!["encode", "--phrase", SEED],
        vec!["encode", "--language", "french", "--phrase", french],
        vec!["encode", "--phrase", SEED, "--group-size", "5", "--json"],
        vec!["encode", "--hex", HEX, "--group-size=4"],
        vec!["split", "-k", "2", "-n", "3", "--phrase", SEED],
        vec![
            "split",
            "-k",
            "2",
            "-n",
            "3",
            "--phrase",
            french,
            "--language=french",
        ],
        vec!["split", "-k", "2", "-n", "3", "--hex", HEX],
        vec!["verify", "--in", "card.ms1", "--phrase", SEED],
        vec!["verify", "--in", "card.ms1", "--phrase", SEED, "--json"],
        vec!["hashlock", "--hashlock-phrase", HASH_PHRASE],
        vec![
            "hashlock",
            "--kind",
            "hash256",
            "--method=sha256",
            "--hashlock-phrase",
            HASH_PHRASE,
        ],
        vec![
            "hashlock",
            "--kind=ripemd160",
            "--json",
            "--emit-record",
            "--hashlock-phrase",
            HASH_PHRASE,
        ],
        vec!["hashlock", "--kind", "hash160", "--hex", HEX64],
    ];
    let mut ran = 0;
    for case in &cases {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let has = |flag: &str| case.contains(&flag);
        let seed = if case.contains(&french) { french } else { SEED };
        for (name, text) in [
            ("seed.txt", seed),
            ("FILE", seed),
            ("card.ms1", CARD),
            ("entropy.hex", HEX),
            ("preimage.hex", HEX64),
            ("phrase.txt", HASH_PHRASE),
            ("pass.txt", PASSPHRASE),
        ] {
            std::fs::write(dir.join(name), format!("{text}\n")).unwrap();
        }
        let mut allowed = strings(case);
        allowed.push("--allow-argv-secret".into());
        let asked = run(dir, &allowed, "");
        assert_eq!(asked.status.code(), Some(0), "{case:?}: {}", err_s(&asked));
        let asked = meaning(dir, &asked);

        let refused = run(dir, &strings(case), "");
        assert_eq!(refused.status.code(), Some(8), "{case:?}");
        let err = err_s(&refused);
        let named: Vec<&str> = err
            .lines()
            .find_map(|l| l.trim().strip_prefix(LEAD))
            .map(|l| l.split(' ').filter(|w| w.starts_with("--")).collect())
            .unwrap_or_default();
        let lines = err
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with("ms ") && !l.contains("HISTFILE"))
            .map(|l| l.split('#').next().unwrap().trim());
        for line in lines {
            let (command, file) = match line.split_once(" < ") {
                Some((c, f)) => (c, Some(f)),
                None => (line, None),
            };
            let mut args: Vec<String> = command
                .split(' ')
                .skip(1)
                .map(|w| match w {
                    "K" => "2".into(),
                    "N" => "3".into(),
                    _ => w.to_string(),
                })
                .collect();
            let help = out_s(&run(dir, &strings(&[&args[0], "--help"]), ""));
            for name in &named {
                // The two-step way out: each option goes to the step that has it, once.
                if !help.contains(name) || (*name == "--json" && args[0] != case[0]) {
                    continue;
                }
                if *name == "--passphrase" {
                    if !args.iter().any(|a| a == "--passphrase-stdin") {
                        args.extend(["--passphrase".into(), "@env:MS_PW".into()]);
                    }
                    continue;
                }
                let value = value_of(case, name)
                    .or_else(|| value_of(case, "--template"))
                    .unwrap_or_else(|| panic!("{case:?} has no {name}"));
                args.push(name.to_string());
                if !value.is_empty() {
                    args.push(value);
                }
            }
            // A line that ends in `-` reads what the holder pipes in.
            let stdin = match file {
                Some(f) => std::fs::read_to_string(dir.join(f)).unwrap(),
                None if args.iter().any(|a| a == "-") => format!("{seed}\n"),
                None => String::new(),
            };
            if args[0] == "encode" && case[0] == "derive" {
                std::fs::remove_file(dir.join("card.ms1")).unwrap();
            }
            let o = run(dir, &args, &stdin);
            assert_eq!(
                o.status.code(),
                Some(0),
                "{case:?}: {args:?}: {}",
                err_s(&o)
            );
            if args[0] != case[0] {
                continue;
            }
            // The line for a passphrase is there for every phrase; it is a way out of a command
            // that has one.
            if args.iter().any(|a| a == "--passphrase-stdin") && !has("--passphrase") {
                continue;
            }
            // `--json` names where the phrase came from, which is not the result.
            let same = |s: String| s.replace("phrase (argv, admitted)", "phrase (stdin)");
            assert_eq!(meaning(dir, &o), same(asked.clone()), "{case:?}: {args:?}");
            ran += 1;
        }
    }
    // derive 13 (10 for a phrase, 3 for hex), encode 7, split 5, verify 2, hashlock 4.
    assert_eq!(ran, 13 + 7 + 5 + 2 + 4);
}

/// A refusal that names no command that works says nothing about options.
#[test]
fn no_options_are_named_where_no_way_out_is_printed() {
    let dir = tempfile::tempdir().unwrap();
    let o = run(dir.path(), &strings(&["decode", SEED, "--json"]), "");
    assert_eq!(o.status.code(), Some(8));
    let err = err_s(&o);
    assert!(err.contains("has no channel for"), "{err}");
    assert!(!err.contains(LEAD), "{err}");
}

/// Whatever channel the passphrase had, the option named works beside every printed line, and no
/// passphrase is printed.
#[test]
fn a_passphrase_option_is_named_without_its_value() {
    let dir = tempfile::tempdir().unwrap();
    for more in [
        &["--passphrase", "zqhunter"][..],
        &["--passphrase=zqhunter"],
        &["--passphrase", "@env:MS_PW"],
        &["--passphrase-stdin"],
        &["--passphrase", "-"],
    ] {
        let mut args = vec!["derive", "--hex", HEX];
        args.extend_from_slice(more);
        let err = err_s(&run(dir.path(), &strings(&args), ""));
        let named = err.lines().find_map(|l| l.trim().strip_prefix(LEAD));
        assert_eq!(named, Some("--passphrase @env:VAR"), "{more:?}: {err}");
        assert!(!err.contains("zqhunter") && !err.contains("MS_PW"), "{err}");
    }
}

/// Under the line that names `--passphrase @env:VAR`, and only there, stands how to fill VAR.
#[test]
fn the_refusal_says_how_to_fill_the_variable() {
    const FILL: &str = "VAR is an environment variable. Fill it like this, in the terminal where you run `ms`, and the passphrase does not get into the shell's history:";
    let dir = tempfile::tempdir().unwrap();
    for more in [
        &["--passphrase", "zqhunter"][..],
        &["--passphrase=zqhunter"],
        &["--passphrase", "@env:MS_PW"],
        &["--passphrase-stdin"],
        &["--passphrase", "-"],
    ] {
        let mut args = vec!["derive", "--hex", HEX];
        args.extend_from_slice(more);
        let err = err_s(&run(dir.path(), &strings(&args), ""));
        let lines: Vec<&str> = err.lines().map(str::trim).collect();
        assert_eq!(
            lines.iter().filter(|l| **l == FILL).count(),
            1,
            "{more:?}: {err}"
        );
        let lead = lines.iter().position(|l| l.starts_with(LEAD));
        assert_eq!(
            lead.and_then(|i| lines.get(i + 1)),
            Some(&FILL),
            "{more:?}: {err}"
        );
    }
    let args = strings(&["derive", "--hex", HEX, "--json"]);
    let err = err_s(&run(dir.path(), &args, ""));
    assert!(err.contains(LEAD), "{err}");
    assert!(!err.contains("environment variable"), "{err}");
}

/// The line for bash, run as printed, keeps spaces, quotes, `$` and backslash.
#[test]
#[cfg(unix)]
fn the_printed_bash_line_keeps_the_passphrase_as_typed() {
    const TYPED: &str = r#"  Tr'e\z "$x"  "#;
    let dir = tempfile::tempdir().unwrap();
    let args = strings(&["derive", "--hex", HEX, "--passphrase", "x"]);
    let err = err_s(&run(dir.path(), &args, ""));
    let line = err
        .lines()
        .filter_map(|l| l.trim().strip_prefix("bash or zsh:  "))
        .find(|l| l.contains("read"))
        .unwrap_or_else(|| panic!("no line for bash: {err}"));
    let o = Command::new("bash")
        .arg("-c")
        .arg(format!("{line}; printenv VAR"))
        .env_remove("VAR")
        .write_stdin(format!("{TYPED}\n"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{line}: {}", err_s(&o));
    assert_eq!(out_s(&o), format!("{TYPED}\n"), "{line}");
}

#[test]
fn card_in_the_same_argument_does_not_hide_a_phrase() {
    let dir = tempfile::tempdir().unwrap();
    let (start, end) = SEED.split_once(' ').unwrap();
    for value in [
        format!("{SEED} {CARD}"),
        format!("{CARD} {SEED}"),
        format!("{start} {CARD} {end}"),
    ] {
        let o = run(dir.path(), &strings(&["inspect", &value]), "");
        let e = err_s(&o);
        assert_eq!(o.status.code(), Some(8));
        assert!(e.contains("a BIP-39 mnemonic") && e.contains("history"));
        assert!(!e.contains(start) && !e.contains(CARD));
        let allowed = run(
            dir.path(),
            &strings(&["inspect", "--allow-argv-secret", &value]),
            "",
        );
        assert!(!err_s(&allowed).contains("Refused BEFORE"));
    }
    let grouped = CARD
        .as_bytes()
        .chunks(5)
        .map(|s| std::str::from_utf8(s).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    for value in [
        CARD.to_string(),
        grouped,
        CARD.to_uppercase(),
        format!("{CARD} {CARD}"),
        format!("label {CARD}"),
        "ms1-2026-08-23-backup.txt".into(),
        format!("{CARD} {}", "abandon ".repeat(11)),
        format!("{CARD} {}", "abandon ".repeat(13)),
    ] {
        let o = run(dir.path(), &strings(&["inspect", &value]), "");
        assert!(!err_s(&o).contains("Refused BEFORE"));
    }
}

#[test]
fn refused_passphrase_preserves_seed_channel_and_names_one_passphrase_source() {
    let dir = tempfile::tempdir().unwrap();
    for (flag, input) in [("--hex", "entropy.hex"), ("--phrase", "seed.txt")] {
        for inline in [true, false] {
            let option = format!("{flag}=-");
            let mut args = vec!["derive"];
            if inline {
                args.push(&option);
            } else {
                args.extend([flag, "-"]);
            }
            args.extend(["--passphrase", PASSPHRASE]);
            let e = err_s(&run(dir.path(), &strings(&args), ""));
            assert!(e.contains(&format!("ms derive {flag} - < {input}")), "{e}");
            assert!(e.contains("--passphrase @env:VAR"), "{e}");
            assert!(!e.contains("--passphrase-stdin"), "{e}");
            assert!(!e.contains(PASSPHRASE));
        }
    }
}
