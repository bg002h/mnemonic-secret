//! `ms` wipes its stack before it ends. Under a small stack limit (`ulimit -s`) the wipe must not
//! end the program itself: the exit code is the command's own. Test pattern only.
#![cfg(target_os = "linux")]

use std::io::Write;
use std::process::{Command, Stdio};

const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

fn under(limit_kib: u32, args: &[&str], stdin: &str) -> (Option<i32>, String) {
    let mut child = Command::new("sh")
        .args(["-c", r#"ulimit -s "$0" && exec "$@""#])
        .arg(limit_kib.to_string())
        .arg(assert_cmd::cargo::cargo_bin("ms"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{stdin}").unwrap();
    let o = child.wait_with_output().unwrap();
    (o.status.code(), String::from_utf8(o.stdout).unwrap())
}

#[test]
fn the_wipe_fits_the_stack_that_there_is() {
    let damaged = format!("{}p{}", &CARD[..20], &CARD[21..]);
    let entropy = "00".repeat(16);
    for limit in [8192, 1024, 512, 511, 256, 160] {
        for (args, stdin, code) in [
            (&["decode", "-"][..], CARD, 0),
            (&["repair", "--ms1", "-"], &damaged, 20),
            (&["encode", "--hex", "-"], &entropy, 0),
        ] {
            let (got, stdout) = under(limit, args, stdin);
            assert_eq!(got, Some(code), "{args:?} with {limit} KiB");
            assert!(!stdout.is_empty(), "{args:?} with {limit} KiB");
        }
    }
}
