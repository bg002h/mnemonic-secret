//! Only `--passphrase` reads `@env:VAR`. On every other option that takes a secret the value is
//! refused with what is true: no variable was read, and no secret stood on the command line. It is
//! never taken as the secret itself. Published test data only.

use assert_cmd::Command;
use std::process::Output;

const SEED: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

fn ms(args: &[&str], stdin: &str) -> Output {
    Command::cargo_bin("ms")
        .unwrap()
        .env("P", SEED)
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap()
}

fn err_s(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn head(option: &str, at: usize) -> String {
    format!("error: {option} reads no environment variable; only --passphrase does. Argument {at} on ARGV (arguments count from 0, and 0 is `ms` itself) begins with `@env:`, and it was not used. Nothing was read and nothing was written.")
}

#[test]
fn a_variable_on_an_option_that_reads_none_is_a_usage_error() {
    for (args, option, way_out) in [
        (
            &["derive", "--phrase", "@env:P"][..],
            "--phrase",
            "ms derive --phrase - < seed.txt",
        ),
        (
            &["derive", "--hex", "@env:P"],
            "--hex",
            "ms derive --hex - < entropy.hex",
        ),
        (
            &["encode", "--phrase", "@env:P", "--json"],
            "--phrase",
            "ms encode --phrase -",
        ),
        (
            &["split", "--phrase", "@env:p_1", "-k", "2", "-n", "3"],
            "--phrase",
            "ms split -k K -n N --phrase -",
        ),
        (
            &["verify", "--phrase", "@env:P", "--in", "card.ms1"],
            "--phrase",
            "ms verify --in card.ms1 --phrase - < seed.txt",
        ),
        (&["repair", "--ms1", "@env:P"], "--ms1", "ms repair --ms1 -"),
        (
            &["hashlock", "--hex", "@env:P"],
            "--hex",
            "ms hashlock --hex - < preimage.hex",
        ),
        (
            &["hashlock", "--hashlock-phrase", "@env:P"],
            "--hashlock-phrase",
            "ms hashlock --hashlock-phrase-stdin < phrase.txt",
        ),
    ] {
        let joined = format!("{}={}", args[1], args[2]);
        let mut with_equals = vec![args[0], &joined];
        with_equals.extend(&args[3..]);
        for (argv, at) in [(args.to_vec(), 3), (with_equals, 2)] {
            for allow in [false, true] {
                let mut argv = argv.clone();
                if allow {
                    argv.push("--allow-argv-secret");
                }
                let o = ms(&argv, "");
                let err = err_s(&o);
                assert_eq!(o.status.code(), Some(64), "{argv:?}: {err}");
                assert!(o.stdout.is_empty(), "{argv:?}");
                assert_eq!(err.lines().next(), Some(&*head(option, at)), "{argv:?}");
                assert!(err.contains(way_out), "{argv:?}: {err}");
                assert!(
                    !err.contains("history") && !err.contains("as seen"),
                    "{err}"
                );
            }
        }
    }
}

/// `ms hashlock --allow-argv-secret --hashlock-phrase @env:P` hashed the six characters `@env:P`.
#[test]
fn the_text_after_env_is_never_hashed_as_the_phrase() {
    for value in ["@env:P", "@env:MY-VAR", "@env:"] {
        let o = ms(
            &[
                "hashlock",
                "--allow-argv-secret",
                "--hashlock-phrase",
                value,
            ],
            "",
        );
        assert_eq!(o.status.code(), Some(64), "{value}: {}", err_s(&o));
        assert!(o.stdout.is_empty());
    }
    // A phrase that really begins so goes in on stdin.
    let o = ms(&["hashlock", "--hashlock-phrase-stdin"], "@env:P");
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
}

/// What cannot be a variable's name may be the secret itself: refused as every secret on argv.
#[test]
fn other_text_after_env_and_a_real_secret_beside_it_are_refused_as_before() {
    let with_words = format!("@env:{SEED}");
    for argv in [
        &["derive", "--phrase", &with_words][..],
        &["derive", "--phrase", "@env:P", "--passphrase", "TREZOR"],
        &["derive", "--passphrase", "TREZOR", "--phrase", "@env:P"],
    ] {
        let o = ms(argv, "");
        let err = err_s(&o);
        assert_eq!(o.status.code(), Some(8), "{argv:?}: {err}");
        assert!(err.contains("If other people have accounts here, treat the secret as seen."));
        assert!(!err.contains("abandon"), "{err}");
    }
    // The passphrase's own variable is read as before.
    let o = ms(&["derive", "-", "--passphrase", "@env:P"], CARD);
    assert_eq!(o.status.code(), Some(0), "{}", err_s(&o));
}
