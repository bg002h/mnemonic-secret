//! `ms hashlock --hashlock-phrase-stdin` at a terminal: after the phrase `ms` reads what a paste
//! left behind. That must not refuse a right phrase, and Ctrl-C meanwhile must leave the terminal
//! as it was. Test phrase only.
#![cfg(unix)]

use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const PHRASE: &str = "correct horse battery staple again";

fn terminal() -> (File, File) {
    // SAFETY: plain pty setup; every fd is checked and owned below.
    unsafe {
        let m = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(m >= 0 && libc::grantpt(m) == 0 && libc::unlockpt(m) == 0);
        let s = libc::open(libc::ptsname(m), libc::O_RDWR | libc::O_NOCTTY);
        assert!(s >= 0);
        // `ms` must not hold copies: one left behind would keep its own terminal open.
        for fd in [m, s] {
            assert_eq!(libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC), 0);
        }
        (File::from_raw_fd(m), File::from_raw_fd(s))
    }
}

/// Start `ms` on the terminal and wait for its prompt.
fn at_the_prompt(master: &mut File, slave: &File) -> Child {
    let child = Command::new(assert_cmd::cargo::cargo_bin("ms"))
        .args(["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"])
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut shown = Vec::new();
    let mut part = [0u8; 256];
    while !String::from_utf8_lossy(&shown).contains("Enter") {
        let n = master.read(&mut part).unwrap();
        shown.extend_from_slice(&part[..n]);
    }
    child
}

fn mode(slave: &File) -> (libc::tcflag_t, libc::cc_t, libc::cc_t) {
    // SAFETY: tcgetattr fills the zeroed local.
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(slave.as_raw_fd(), &mut t), 0);
        // macOS sets PENDIN itself when canonical mode comes back: "look at the queue again".
        let lflag = t.c_lflag & !libc::PENDIN;
        (lflag, t.c_cc[libc::VMIN], t.c_cc[libc::VTIME])
    }
}

/// Read what `ms` shows, as a terminal does, until every copy of the slave is closed. macOS holds
/// about 1 KB and `ms` writes about 2 KB: with no reader its write would wait for ever.
fn read_on(master: &File) -> std::thread::JoinHandle<()> {
    let mut master = master.try_clone().unwrap();
    std::thread::spawn(move || {
        let mut part = [0u8; 256];
        loop {
            match master.read(&mut part) {
                Ok(0) => break,
                Err(e) if e.kind() != ErrorKind::Interrupted => break,
                _ => {}
            }
        }
    })
}

/// Wait for `ms` to end, for a minute at most.
fn ended(child: &mut Child) -> ExitStatus {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if start.elapsed() > Duration::from_secs(60) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("ms did not end");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn an_empty_line_after_the_phrase_does_not_refuse_it() {
    let mut records = Vec::new();
    for end in ["\n", "\n\n", "\r\n", "\n\n\n"] {
        let (mut master, slave) = terminal();
        let before = mode(&slave);
        let mut child = at_the_prompt(&mut master, &slave);
        let reader = read_on(&master);
        write!(master, "{PHRASE}{end}").unwrap();
        assert_eq!(ended(&mut child).code(), Some(0), "{end:?}");
        assert_eq!(mode(&slave), before, "{end:?}");
        drop(slave);
        reader.join().unwrap();
        let o = child.wait_with_output().unwrap();
        records.push(o.stdout);
    }
    assert!(records[0].starts_with(b"hash:"));
    assert!(records.iter().all(|r| *r == records[0]));
}

#[test]
fn ctrl_c_after_the_phrase_leaves_the_terminal_as_it_was() {
    let (mut master, slave) = terminal();
    let before = mode(&slave);
    let mut child = at_the_prompt(&mut master, &slave);
    writeln!(master, "{PHRASE}").unwrap();
    // The read of what is left runs in another mode, for 0.1 s and longer while input arrives.
    let start = Instant::now();
    while mode(&slave) == before {
        assert!(start.elapsed() < Duration::from_secs(5), "never read on");
    }
    // SAFETY: a signal to our own child, which has not been waited for.
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) };
    assert_eq!(ended(&mut child).signal(), Some(libc::SIGINT));
    assert_eq!(mode(&slave), before);
}
