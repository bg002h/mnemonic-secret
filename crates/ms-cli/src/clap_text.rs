//! clap's usage errors without the argument's text (architect
//! tools-clap-echo-1208; the wording is mnemonic-engrave's MBG-W7, itself
//! mr's errata E47). `ms` never prints the text of an argument in an error:
//! an unknown subcommand, an unknown argument or a rejected value is named by
//! its position on the command line, with "(not echoed)". A kind whose every
//! context is a declared name keeps clap's own text byte for byte; any other
//! context sends the error down the built path, so a kind clap adds later
//! fails closed.

use std::fmt::Write as _;

/// A value parser's reason built from fixed text only, never from the value
/// it rejects, so [`clap_error_text`] may print it after "(not echoed): ".
/// A parser that returns this keeps its own sentence; any other reason is
/// dropped, since it may quote the value.
#[derive(Debug)]
pub(crate) struct Reason(pub(crate) String);

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Reason {}

/// Every name `ms`'s grammar declares: each command's name, each argument as
/// clap renders it in an error (`--iterations <ITERATIONS>`, `[RECORDS]...`),
/// its `--long` and `-s` spellings, and each possible value. None of it can
/// carry material, so [`clap_error_text`] may print it.
fn grammar(cmd: &clap::Command) -> std::collections::BTreeSet<String> {
    fn walk(c: &clap::Command, names: &mut std::collections::BTreeSet<String>) {
        names.insert(c.get_name().to_string());
        for a in c.get_arguments() {
            names.insert(a.to_string());
            if let Some(l) = a.get_long() {
                names.insert(format!("--{l}"));
            }
            if let Some(s) = a.get_short() {
                names.insert(format!("-{s}"));
            }
            for v in a.get_possible_values() {
                names.insert(v.get_name().to_string());
            }
        }
        for s in c.get_subcommands() {
            walk(s, names);
        }
    }
    let mut cmd = cmd.clone();
    cmd.build();
    let mut names = std::collections::BTreeSet::new();
    walk(&cmd, &mut names);
    names
}

/// The position on the command line as typed (`ms` is 0) of the token clap
/// rejected: the shortest prefix of `argv` that `cmd` rejects with the same
/// kind and the same quoted texts ends at that token. clap parses left to
/// right, so a token that repeats an earlier one (`ms vectors vectors`,
/// `--shares 3 3`) is found at its own place, not at the first copy.
fn argv_position(cmd: &clap::Command, e: &clap::Error, argv: &[String]) -> Option<usize> {
    use clap::error::ContextKind as K;
    let key = |e: &clap::Error| {
        (
            e.kind(),
            [K::InvalidArg, K::InvalidValue, K::InvalidSubcommand]
                .map(|k| e.get(k).map(|v| v.to_string())),
        )
    };
    let want = key(e);
    (1..argv.len()).find(
        |&k| matches!(cmd.clone().try_get_matches_from(&argv[..=k]), Err(p) if key(&p) == want),
    )
}

/// §6j J10 (D11): the remedy for a value that begins with `-` after a value option (not a numeric
/// one). `pos` is the
/// rejected token's position; the token before it must be exactly the name (`--x` or `-x`, no `=`) of
/// an option of that subcommand that takes a value. Prints a declared flag name only. `or ./VALUE`
/// only where the option's value is a path (`FILE` or `DIR`): an ms positional is material, not a
/// path, so a positional gets no remedy.
fn leading_dash_tip(cmd: &clap::Command, argv: &[String], pos: Option<usize>) -> Option<String> {
    let n = pos?;
    if n < 3 || !argv.get(n)?.starts_with('-') {
        return None;
    }
    let flag = argv.get(n - 1)?;
    let sub = cmd.find_subcommand(argv.get(1)?)?;
    let opt = sub.get_arguments().find(|a| {
        a.get_action().takes_values()
            && (a
                .get_long()
                .is_some_and(|l| flag.strip_prefix("--") == Some(l))
                || a.get_short().is_some_and(|c| {
                    let mut it = flag.strip_prefix('-').unwrap_or("").chars();
                    !flag.starts_with("--") && it.next() == Some(c) && it.next().is_none()
                }))
    })?;
    // No tip on a numeric option: `-k=-5` could only end in a range error.
    let ty = opt.get_value_parser().type_id();
    let numeric = [
        std::any::TypeId::of::<u8>(),
        std::any::TypeId::of::<u16>(),
        std::any::TypeId::of::<u32>(),
        std::any::TypeId::of::<usize>(),
    ];
    if numeric.iter().any(|n| ty == *n) {
        return None;
    }
    let path = opt
        .get_value_names()
        .is_some_and(|v| v.iter().any(|n| matches!(n.as_str(), "FILE" | "DIR")));
    Some(format!(
        "a value that begins with '-' is read as a flag; write it as {flag}=VALUE{}",
        if path { " or ./VALUE" } else { "" }
    ))
}

/// `ms derive --network`, as clap renders it.
const NETWORK_ARG: &str = "--network <NETWORK>";

/// clap's usage error as `ms` prints it (MSE-W1; the wording is `me`'s
/// MBG-W7 and `mr`'s errata E47), built from the error's kind, the names
/// `ms`'s grammar declares ([`grammar`] of `cmd`), numbers, and clap's
/// usage line, which clap builds from the grammar too. `argv` is the command
/// line as typed (`ms` is 0). **An argument's text is never printed**: a
/// value, an unknown argument or an unknown subcommand is named by its
/// position, with "(not echoed)".
///
/// A kind whose every context is grammar keeps clap's own text byte for byte;
/// any other context (a typed value, a custom `tip:` that quotes one) sends the
/// error down the built path, so a kind clap adds later fails closed.
pub(crate) fn clap_error_text(cmd: &clap::Command, e: &clap::Error, argv: &[String]) -> String {
    use clap::error::{ContextKind as K, ContextValue as V, ErrorKind};
    let grammar = grammar(cmd);
    let declared = |s: &str| grammar.contains(s);
    let user_text = matches!(
        e.kind(),
        ErrorKind::InvalidValue
            | ErrorKind::ValueValidation
            | ErrorKind::UnknownArgument
            | ErrorKind::InvalidSubcommand
            | ErrorKind::TooManyValues
    );
    // A missing argument or a conflict names what the grammar declares
    // (arguments and groups as clap renders them), never a typed value.
    let grammar_only = matches!(
        e.kind(),
        ErrorKind::MissingRequiredArgument | ErrorKind::ArgumentConflict
    );
    let clap_safe = grammar_only
        || (!user_text
            && e.context().all(|(k, v)| match v {
                V::String(s) => declared(s),
                V::Strings(v) => v.iter().all(|s| declared(s)),
                V::Number(_) | V::Bool(_) | V::None => true,
                V::StyledStr(_) => k == K::Usage,
                V::StyledStrs(_) => false,
                _ => false,
            }));
    if clap_safe {
        return e.render().to_string();
    }
    let s = |k: K| match e.get(k) {
        Some(V::String(s)) => Some(s.as_str()),
        _ => None,
    };
    let list = |k: K| match e.get(k) {
        Some(V::Strings(v)) => v.iter().filter(|s| declared(s)).cloned().collect(),
        Some(V::String(s)) if declared(s) => vec![s.clone()],
        _ => Vec::new(),
    };
    let arg = s(K::InvalidArg).filter(|a| declared(a));
    let pos = argv_position(cmd, e, argv);
    let at = |text: Option<&str>, _flag: Option<&str>| -> String {
        match text.and(pos) {
            Some(n) => format!(" at position {n} (not echoed)"),
            None => " (not echoed)".to_owned(),
        }
    };
    let for_arg = arg.map(|a| format!(" for '{a}'")).unwrap_or_default();
    let mut m = match e.kind() {
        ErrorKind::InvalidValue if s(K::InvalidValue) == Some("") => match arg {
            Some(a) => format!("a value is required for '{a}' but none was supplied"),
            None => "a value is required but none was supplied".to_owned(),
        },
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            let mut m = format!("invalid value{for_arg}{}", at(s(K::InvalidValue), arg));
            // A number parser's reason is one of std's fixed sentences, a
            // `Reason` is `ms`'s own fixed text, and clap's "<value> is not
            // in <a>..=<b>" is said here without the value; any other reason
            // may quote the value, so it is not shown.
            if let Some(src) = std::error::Error::source(e) {
                if let Some(r) = src.downcast_ref::<std::num::ParseIntError>() {
                    let _ = write!(m, ": {r}");
                } else if let Some(r) = src.downcast_ref::<Reason>() {
                    let _ = write!(m, ": {r}");
                } else if let Some((head, range)) = src.to_string().split_once(" is not in ") {
                    let number = |s: &str| {
                        !s.is_empty() && s.chars().all(|c| matches!(c, '-' | '+' | '0'..='9'))
                    };
                    let bounds =
                        |s: &str| s.chars().all(|c| matches!(c, '-' | '.' | '=' | '0'..='9'));
                    if number(head) && bounds(range) {
                        let _ = write!(m, ": not in {range}");
                    }
                }
            }
            m
        }
        ErrorKind::UnknownArgument => match s(K::InvalidArg) {
            Some(a) if a.starts_with("--") && declared(a) => {
                format!("unexpected argument '{a}' found")
            }
            t => format!("unexpected argument{}", at(t, None)),
        },
        ErrorKind::InvalidSubcommand => {
            format!(
                "unrecognized subcommand{}",
                at(s(K::InvalidSubcommand), None)
            )
        }
        ErrorKind::TooManyValues => format!(
            "unexpected value{for_arg}{}; no more were expected",
            at(s(K::InvalidValue), arg)
        ),
        k => format!(
            "{} (not echoed)",
            k.as_str().unwrap_or("the command line is not valid")
        ),
    };
    if e.kind() == ErrorKind::UnknownArgument {
        if let Some(t) = leading_dash_tip(cmd, argv, pos) {
            let _ = write!(m, "\n\n  tip: {t}");
        } else if argv.get(1).is_some_and(|v| v == "hashlock")
            && s(K::InvalidArg).is_some_and(|a| !a.starts_with('-'))
        {
            let _ = write!(m, "\n\n  tip: {}", crate::cmd::hashlock::BARE_ARGUMENT);
        }
    }
    // The same remedy when clap read the dashed value as flags and so found no value
    // at all (`--in -h.txt`: `-h` is a flag of every verb).
    if e.kind() == ErrorKind::InvalidValue && s(K::InvalidValue) == Some("") {
        let flag = arg.and_then(|a| a.split([' ', '=']).next());
        let at = argv.windows(2).position(|w| {
            Some(w[0].as_str()) == flag
                && w[1].len() > 2
                && w[1].starts_with('-')
                && !w[1].starts_with("--")
        });
        if let Some(t) = leading_dash_tip(cmd, argv, at.map(|i| i + 1)) {
            let _ = write!(m, "\n\n  tip: {t}");
        }
    }
    let pv = list(K::ValidValue);
    if !pv.is_empty() {
        let _ = write!(m, "\n  [possible values: {}]", pv.join(", "));
    }
    for (k, what) in [
        (K::SuggestedSubcommand, "subcommand"),
        (K::SuggestedArg, "argument"),
        (K::SuggestedValue, "value"),
    ] {
        // clap answers `signet` with 'mainnet': a key of another network.
        if k == K::SuggestedValue && arg == Some(NETWORK_ARG) {
            continue;
        }
        let v = list(k);
        // `-` is no misspelling of any command: what clap finds "similar" to it is noise.
        if s(K::InvalidSubcommand) == Some("-") {
            continue;
        }
        if !v.is_empty() {
            let q: Vec<String> = v.iter().map(|x| format!("'{x}'")).collect();
            let (a, b, n) = if v.len() == 1 {
                ("a similar", "exists", "")
            } else {
                ("some similar", "exist", "s")
            };
            let _ = write!(m, "\n\n  tip: {a} {what}{n} {b}: {}", q.join(", "));
        }
    }
    if arg == Some(NETWORK_ARG) {
        m.push_str(
            "\n\n  tip: a signet or regtest wallet uses testnet: its keys have the same form and paths",
        );
    }
    let mut out = format!("error: {m}\n");
    if let Some(V::StyledStr(u)) = e.get(K::Usage) {
        let _ = write!(out, "\n{u}\n");
    }
    out.push_str("\nFor more information, try '--help'.\n");
    out
}

#[cfg(test)]
mod rv_tests {
    use super::*;
    use clap::error::{ContextKind as K, ContextValue as V, ErrorKind};

    /// A kind whose context carries a typed value in a tip (as a future clap
    /// might) never reaches the output: the tip lists only declared names.
    #[test]
    fn a_suggestion_that_is_not_a_declared_name_is_not_printed() {
        let cmd = <crate::Cli as clap::CommandFactory>::command();
        for kind in [K::SuggestedValue, K::SuggestedArg, K::SuggestedSubcommand] {
            let mut e = clap::Error::raw(ErrorKind::InvalidSubcommand, "x");
            e.insert(K::InvalidSubcommand, V::String("zqhunter2".into()));
            e.insert(kind, V::Strings(vec!["zqhunter2".into(), "encode".into()]));
            let t = clap_error_text(&cmd, &e, &["ms".into(), "zqhunter2".into()]);
            assert!(!t.contains("zqhunter2"), "{kind:?}: {t}");
            let mut e = clap::Error::raw(ErrorKind::InvalidSubcommand, "x");
            e.insert(K::InvalidSubcommand, V::String("zqhunter2".into()));
            e.insert(kind, V::String("zqhunter2".into()));
            let t = clap_error_text(&cmd, &e, &["ms".into(), "zqhunter2".into()]);
            assert!(!t.contains("zqhunter2"), "{kind:?}: {t}");
        }
    }

    /// D11: the leading-dash remedy follows a value option only.
    #[test]
    fn leading_dash_tip_only_after_a_value_option() {
        let cmd = <crate::Cli as clap::CommandFactory>::command();
        let text = |a: &[&str]| {
            let argv: Vec<String> = a.iter().map(|s| s.to_string()).collect();
            let e = cmd.clone().try_get_matches_from(&argv).unwrap_err();
            clap_error_text(&cmd, &e, &argv)
        };
        let tip = "tip: a value that begins with '-' is read as a flag; write it as";
        assert!(text(&["ms", "decode", "--in", "-lead.txt"])
            .contains(&format!("{tip} --in=VALUE or ./VALUE")));
        assert!(!text(&["ms", "split", "--in", "p", "-k", "-2", "-n", "3"]).contains("tip:"));
        assert!(!text(&["ms", "decode", "-lead"]).contains("tip:"));
        assert!(!text(&["ms", "decode", "--in=x.txt", "-z"]).contains("tip:"));
        assert!(!text(&["ms", "decode", "x", "-z"]).contains("tip:"));
    }

    /// An InvalidArg that is not a declared name is not put in "for '...'".
    #[test]
    fn an_invalid_arg_that_is_not_a_declared_name_is_not_printed() {
        let cmd = <crate::Cli as clap::CommandFactory>::command();
        let mut e = clap::Error::raw(ErrorKind::InvalidValue, "x");
        e.insert(K::InvalidArg, V::String("--zqhunter2 <X>".into()));
        e.insert(K::InvalidValue, V::String("zqhunter3".into()));
        let t = clap_error_text(&cmd, &e, &["ms".into()]);
        assert!(!t.contains("zqhunter"), "{t}");
    }
}
