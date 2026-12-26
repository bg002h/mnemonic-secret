//! `PR_SET_DUMPABLE = 0` does not close `/proc/$PID/cmdline`: the file stays
//! mode 0444, so every user of the machine can read a running `ms`'s
//! arguments. The argv refusal must not say otherwise.

use std::process::{Command, Stdio};

/// The kernel fact the text rests on.
#[cfg(target_os = "linux")]
#[test]
fn cmdline_of_a_running_ms_is_readable_by_every_user() {
    use std::os::unix::fs::MetadataExt;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ms"))
        .args(["decode", "--in", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let proc_dir = format!("/proc/{}", child.id());
    // `environ` (mode 0400) turns root-owned once ms has set PR_SET_DUMPABLE.
    let me = std::fs::metadata("/proc/self/environ").unwrap().uid();
    for _ in 0..200 {
        if std::fs::metadata(format!("{proc_dir}/environ"))
            .unwrap()
            .uid()
            != me
            || me == 0
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mode = std::fs::metadata(format!("{proc_dir}/cmdline"))
        .unwrap()
        .mode();
    let line = std::fs::read(format!("{proc_dir}/cmdline")).unwrap();
    drop(child.stdin.take());
    let _ = child.wait();
    assert_eq!(mode & 0o004, 0o004, "mode {mode:o}");
    assert!(line.windows(6).any(|w| w == b"decode"));
}

/// A running `ms` has closed the other files of `/proc/$PID/` and its core dumps: goes red when
/// `main` does not call `process_hardening::set_non_dumpable`.
#[cfg(target_os = "linux")]
#[test]
fn a_running_ms_closes_its_environ() {
    use std::os::unix::fs::MetadataExt;
    let me = std::fs::metadata("/proc/self/environ").unwrap().uid();
    if me == 0 {
        return; // root owns the files either way
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_ms"))
        .args(["decode", "--in", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let environ = format!("/proc/{}/environ", child.id());
    let closed = (0..500).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::metadata(&environ).unwrap().uid() != me
    });
    let read = std::fs::read(&environ);
    drop(child.stdin.take());
    let _ = child.wait();
    assert!(closed, "{environ} still belongs to user {me}");
    assert!(read.is_err(), "{environ} can be read");
}

#[test]
fn refusal_says_every_user_can_read_the_arguments() {
    let o = Command::new(env!("CARGO_BIN_EXE_ms"))
        .args(["encode", "--hex", "00000000000000000000000000000000"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(8));
    let err = String::from_utf8(o.stderr).unwrap();
    assert!(!err.contains("closed to OTHER"), "{err}");
    assert!(
        err.contains("every user of this machine can read its arguments"),
        "{err}"
    );
}
