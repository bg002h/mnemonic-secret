//! FIX_seed_visible (ms): a seed typed at a terminal is shown. One test per row of
//! `design/FIX_seed_visible.md` §5 (Brian 2026-12-09: "A user must be able to see a seed they type anywhere
//! and everywhere."). The tty rows drive the real binary on a pty and read what the terminal itself displays
//! (the master side): stderr plus the terminal's own echo. stdout stays on a pipe. Passphrase reads keep echo
//! off (P rows); the seed reads never touch the terminal's echo (V, X rows).
//!
//! Each V test names its MUTATION; the H tests assert the hint line is followed by `\r\n` at once.

const PHRASE: &str = "correct horse battery staple";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const BIP39: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

#[cfg(unix)]
mod pty {
    use super::*;
    use std::io::{Read, Write};
    use std::os::fd::FromRawFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    /// What a pty run shows: terminal output, stdout, exit code, and whether the pty's ECHO bit is on after
    /// the child exited (read from the master side, which reports the slave's termios on Linux).
    pub struct PtyRun {
        pub shown: String,
        pub stdout: String,
        pub code: Option<i32>,
        pub echo_after: bool,
    }

    impl PtyRun {
        /// `shown` with every `\r` removed, as lines.
        pub fn lines(&self) -> Vec<String> {
            self.shown
                .replace('\r', "")
                .split('\n')
                .map(str::to_string)
                .collect()
        }
        pub fn has_line(&self, want: &str) -> bool {
            self.lines().iter().any(|l| l == want)
        }
    }

    /// Run `ms args` with stdin and stderr on a pty, type `typed` after 700 ms (then EOT when `eot`), and
    /// return what the terminal displayed. When `echo_off_before`, ECHO is cleared on the slave before the
    /// spawn (as `stty -echo`).
    #[allow(clippy::zombie_processes)] // every panic path is a failed test
    pub fn on_pty_full(args: &[&str], typed: &str, eot: bool, echo_off_before: bool) -> PtyRun {
        // SAFETY: plain pty setup; every fd is checked and owned below.
        let (master, slave) = unsafe {
            let m = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            assert!(m >= 0, "posix_openpt");
            assert_eq!(libc::grantpt(m), 0);
            assert_eq!(libc::unlockpt(m), 0);
            let name = libc::ptsname(m);
            assert!(!name.is_null());
            let s = libc::open(name, libc::O_RDWR | libc::O_NOCTTY);
            assert!(s >= 0, "open slave");
            (m, s)
        };
        if echo_off_before {
            // SAFETY: tcgetattr/tcsetattr on the open slave fd with a zeroed termios.
            unsafe {
                let mut t: libc::termios = std::mem::zeroed();
                assert_eq!(libc::tcgetattr(slave, &mut t), 0);
                t.c_lflag &= !libc::ECHO;
                assert_eq!(libc::tcsetattr(slave, libc::TCSANOW, &t), 0);
            }
        }
        let slave_in = unsafe { Stdio::from(std::fs::File::from_raw_fd(libc::dup(slave))) };
        let slave_err = unsafe { Stdio::from(std::fs::File::from_raw_fd(libc::dup(slave))) };
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("ms"));
        cmd.args(args)
            .stdin(slave_in)
            .stderr(slave_err)
            .stdout(Stdio::piped());
        // A new session, so the slave can be the child's controlling terminal.
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                // The slave becomes the controlling terminal, so `/dev/tty` opens.
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let mut child = cmd.spawn().unwrap();
        unsafe { libc::close(slave) };
        let mut master = unsafe { std::fs::File::from_raw_fd(master) };
        // Give the child time to start reading.
        std::thread::sleep(Duration::from_millis(700));
        master.write_all(typed.as_bytes()).unwrap();
        if eot {
            std::thread::sleep(Duration::from_millis(300));
            master.write_all(&[0x04]).unwrap();
        }
        let mut shown = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut stdout = child.stdout.take().unwrap();
        let mut status = None;
        // Non-blocking read of the master until the child exits.
        unsafe {
            use std::os::fd::AsRawFd;
            let fd = master.as_raw_fd();
            let fl = libc::fcntl(fd, libc::F_GETFL);
            libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK);
        }
        while Instant::now() < deadline {
            let mut buf = [0u8; 4096];
            if let Ok(n) = master.read(&mut buf) {
                if n > 0 {
                    shown.extend_from_slice(&buf[..n]);
                }
            }
            if let Some(s) = child.try_wait().unwrap() {
                status = Some(s);
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if status.is_none() {
            let _ = child.kill();
            let _ = child.wait();
        }
        loop {
            let mut buf = [0u8; 4096];
            match master.read(&mut buf) {
                Ok(n) if n > 0 => shown.extend_from_slice(&buf[..n]),
                _ => break,
            }
        }
        let mut out = String::new();
        let _ = stdout.read_to_string(&mut out);
        let echo_after = {
            use std::os::fd::AsRawFd;
            // SAFETY: tcgetattr on the open master fd into a zeroed termios.
            let mut t: libc::termios = unsafe { std::mem::zeroed() };
            assert_eq!(unsafe { libc::tcgetattr(master.as_raw_fd(), &mut t) }, 0);
            t.c_lflag & libc::ECHO != 0
        };
        PtyRun {
            shown: String::from_utf8_lossy(&shown).into_owned(),
            stdout: out,
            code: status.and_then(|s| s.code()),
            echo_after,
        }
    }

    /// Type `typed` (then EOT when `eot`) at `ms args`, echo on at the start.
    pub fn run(args: &[&str], typed: &str, eot: bool) -> PtyRun {
        on_pty_full(args, typed, eot, false)
    }

    /// A temp dir holding `m.txt` = the ms1 vector, and the path of that file.
    pub fn m_txt() -> (tempfile::TempDir, String) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("m.txt");
        std::fs::write(&p, format!("{MS1}\n")).unwrap();
        let s = p.to_str().unwrap().to_string();
        (d, s)
    }

    pub fn hint(what: &str, in_alt: bool) -> String {
        format!(
            "ms: reading {what} from stdin \u{2014} end with Ctrl-D.{}",
            if in_alt {
                " (To read a file instead, run it with --in FILE and without `-`, `--ms1 -` or `--phrase -`.)"
            } else {
                ""
            }
        )
    }
}

#[cfg(unix)]
use pty::*;

/// Assert the hint line is followed by `\r\n` at once (the old line carried ` (typing is hidden)` there).
#[cfg(unix)]
fn assert_hint_first(args: &[&str], what: &str, in_alt: bool) {
    let r = run(args, "", true);
    let want = format!("{}\r\n", hint(what, in_alt));
    assert!(
        r.shown.starts_with(&want),
        "shown does not start with the hint + CRLF:\n{:?}",
        r.shown
    );
}

// ---- V: typed seed shown ------------------------------------------------------------------------------

/// MUTATION: turn echo off again in `parse::read_record_stdin` -> the typed ms1 is not displayed.
#[cfg(unix)]
#[test]
fn sv_v1_decode_stdin_shows_typed_ms1() {
    let r = run(&["decode"], &format!("{MS1}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` (phrase read) -> the phrase is not displayed.
#[cfg(unix)]
#[test]
fn sv_v2_encode_phrase_stdin_shows_typed_phrase() {
    let r = run(&["encode", "--phrase", "-"], &format!("{BIP39}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(BIP39), "phrase not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` (hex read) -> the hex is not displayed.
#[cfg(unix)]
#[test]
fn sv_v3_encode_hex_stdin_shows_typed_hex() {
    let hex = "0".repeat(32);
    let r = run(&["encode", "--hex", "-"], &format!("{hex}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(&hex), "hex not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `cmd/combine.rs` stdin read (`read_record_stdin`) -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v4_combine_stdin_shows_typed_share() {
    let r = run(&["combine", "-"], &format!("{MS1}\n"), true);
    assert!(r.has_line(MS1), "share not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` for `verify --phrase -` -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v5_verify_phrase_stdin_shows_typed_phrase() {
    let (_d, m) = m_txt();
    let r = run(
        &["verify", "--in", &m, "--phrase", "-"],
        &format!("{BIP39}\n"),
        true,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(BIP39), "phrase not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` for `derive --hex -` -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v6_derive_hex_stdin_shows_typed_hex() {
    let hex = "0".repeat(32);
    let r = run(
        &["derive", "--hex", "-", "--network", "testnet"],
        &format!("{hex}\n"),
        true,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(&hex), "hex not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` for `hashlock --hex -` -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v7_hashlock_hex_stdin_shows_typed_hex() {
    let hex = "0".repeat(64);
    let r = run(&["hashlock", "--hex", "-"], &format!("{hex}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(&hex), "hex not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_in_file` -> the ms1 typed at `--in /dev/tty` is not displayed.
#[cfg(unix)]
#[test]
fn sv_v8_in_dev_tty_shows_typed_ms1() {
    let r = run(&["decode", "--in", "/dev/tty"], &format!("{MS1}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_in_file` -> the ms1 typed at `--in /dev/stdin` is not displayed.
#[cfg(unix)]
#[test]
fn sv_v9_in_dev_stdin_shows_typed_ms1() {
    let r = run(&["decode", "--in", "/dev/stdin"], &format!("{MS1}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `hashlock_phrase::read_phrase_stdin` -> the phrase is not displayed.
#[cfg(unix)]
#[test]
fn sv_v10_hashlock_phrase_stdin_shows_typed_phrase() {
    let r = run(
        &["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"],
        &format!("{PHRASE}\n"),
        false,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(PHRASE), "phrase not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `hashlock_phrase::read_phrase_stdin` -> the phrase is not displayed.
#[cfg(unix)]
#[test]
fn sv_v11_hashlock_phrase_dash_shows_typed_phrase() {
    let r = run(
        &["hashlock", "--kind", "sha256", "--hashlock-phrase", "-"],
        &format!("{PHRASE}\n"),
        false,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(PHRASE), "phrase not displayed:\n{}", r.shown);
    assert!(
        r.has_line("Type the hashlock phrase, then Enter."),
        "no prompt shown:\n{}",
        r.shown
    );
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` for `split --in -` -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v12_split_in_dash_shows_typed_phrase() {
    let r = run(
        &["split", "-k", "2", "-n", "3", "--in", "-"],
        &format!("{BIP39}\n"),
        true,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(BIP39), "phrase not displayed:\n{}", r.shown);
}

/// Row ms-seedvis-repair-typed-row.
#[cfg(unix)]
#[test]
fn sv_v18_repair_ms1_dash_shows_typed_ms1() {
    let r = run(&["repair", "--ms1", "-"], &format!("{MS1}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// The transcript reads hint, the typed ms1, then the result (stdout is its own pipe).
/// MUTATION: turn echo off again in `parse::read_record_stdin` -> line 2 is blank, not the ms1.
#[cfg(unix)]
#[test]
fn sv_v13_decode_transcript_hint_then_typed_then_result() {
    let r = run(&["decode"], &format!("{MS1}\n"), true);
    let l = r.lines();
    assert_eq!(l[0], hint("the ms1 string", true), "shown:\n{}", r.shown);
    assert_eq!(l[1], MS1, "shown:\n{}", r.shown);
    assert_eq!(
        r.stdout.lines().next(),
        Some("entropy: 00000000000000000000000000000000")
    );
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` for `inspect -` -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v14_inspect_stdin_shows_typed_ms1() {
    let r = run(&["inspect", "-"], &format!("{MS1}\n"), true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_in_file` (via `combine --in`) -> not displayed.
#[cfg(unix)]
#[test]
fn sv_v15_combine_in_dev_tty_shows_typed_share() {
    let r = run(&["combine", "--in", "/dev/tty"], &format!("{MS1}\n"), true);
    assert!(r.has_line(MS1), "share not displayed:\n{}", r.shown);
}

/// MUTATION: turn echo off again in `parse::read_record_stdin` -> the omitted-positional read hides the ms1.
#[cfg(unix)]
#[test]
fn sv_v16_derive_omitted_positional_shows_typed_ms1() {
    let r = run(
        &["derive", "--network", "testnet"],
        &format!("{MS1}\n"),
        true,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(r.has_line(MS1), "ms1 not displayed:\n{}", r.shown);
}

/// The §6j J3 test form inverted (was stdio R61): a typed marker is displayed.
/// MUTATION: turn echo off again in `parse::read_record_stdin` -> the marker is not displayed.
#[cfg(unix)]
#[test]
fn sv_v17_j3_marker_shown() {
    let r = run(&["decode"], "zzsecretzz\n", true);
    assert!(
        r.shown.contains("zzsecretzz"),
        "marker not displayed:\n{}",
        r.shown
    );
}

// ---- H: the hint, without ` (typing is hidden)` -------------------------------------------------------

#[cfg(unix)]
#[test]
fn sv_h1_hint_decode() {
    assert_hint_first(&["decode"], "the ms1 string", true);
}

#[cfg(unix)]
#[test]
fn sv_h2_hint_encode_hex() {
    assert_hint_first(&["encode", "--hex", "-"], "the hex string", false);
}

#[cfg(unix)]
#[test]
fn sv_h3_hint_encode_phrase() {
    assert_hint_first(&["encode", "--phrase", "-"], "the phrase", true);
}

#[cfg(unix)]
#[test]
fn sv_h4_hint_verify_phrase() {
    let (_d, m) = m_txt();
    assert_hint_first(
        &["verify", "--in", &m, "--phrase", "-"],
        "the phrase",
        false,
    );
}

#[cfg(unix)]
#[test]
fn sv_h5_hint_repair() {
    assert_hint_first(&["repair", "--ms1", "-"], "the ms1 string", true);
}

#[cfg(unix)]
#[test]
fn sv_h6_hint_combine() {
    assert_hint_first(&["combine", "-"], "the shares", true);
}

#[cfg(unix)]
#[test]
fn sv_h7_hint_derive_hex() {
    assert_hint_first(
        &["derive", "--hex", "-", "--network", "testnet"],
        "the hex string",
        false,
    );
}

#[cfg(unix)]
#[test]
fn sv_h8_hint_hashlock_hex() {
    assert_hint_first(&["hashlock", "--hex", "-"], "the hex string", false);
}

#[cfg(unix)]
#[test]
fn sv_h9_no_typing_is_hidden() {
    let r = run(&["decode"], "", true);
    assert!(
        !r.shown.contains("typing is hidden"),
        "old suffix shown:\n{}",
        r.shown
    );
}

// ---- P: the passphrase reads are unchanged -------------------------------------------------------------

#[cfg(unix)]
#[test]
fn sv_p1_passphrase_stdin_not_shown() {
    let (_d, m) = m_txt();
    let r = run(
        &[
            "derive",
            "--in",
            &m,
            "--passphrase-stdin",
            "--network",
            "testnet",
        ],
        "TREZOR\n",
        false,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(
        !r.shown.contains("TREZOR"),
        "passphrase shown:\n{}",
        r.shown
    );
}

#[cfg(unix)]
#[test]
fn sv_p2_passphrase_dash_not_shown() {
    let (_d, m) = m_txt();
    let r = run(
        &[
            "derive",
            "--in",
            &m,
            "--passphrase",
            "-",
            "--network",
            "testnet",
        ],
        "TREZOR\n",
        false,
    );
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(
        !r.shown.contains("TREZOR"),
        "passphrase shown:\n{}",
        r.shown
    );
}

#[cfg(unix)]
#[test]
fn sv_p3_passphrase_prompt_unchanged() {
    let (_d, m) = m_txt();
    let r = run(
        &[
            "derive",
            "--in",
            &m,
            "--passphrase-stdin",
            "--network",
            "testnet",
        ],
        "TREZOR\n",
        false,
    );
    assert!(
        r.has_line("Enter passphrase: "),
        "prompt line missing:\n{:?}",
        r.shown
    );
}

#[cfg(unix)]
#[test]
fn sv_p4_passphrase_type_ahead_discarded() {
    let (_d, m) = m_txt();
    let r = run(
        &[
            "derive",
            "--in",
            &m,
            "--passphrase-stdin",
            "--network",
            "testnet",
        ],
        "TREZOR\nzzaheadzz\n",
        false,
    );
    assert!(
        r.has_line(
            "note: discarded 1 line(s) typed after the passphrase (not run, not used; not shown)"
        ),
        "no drain note:\n{}",
        r.shown
    );
    assert!(
        !r.shown.contains("zzaheadzz"),
        "type-ahead shown:\n{}",
        r.shown
    );
}

#[cfg(unix)]
#[test]
fn sv_p5_echo_on_after_passphrase() {
    let (_d, m) = m_txt();
    let r = run(
        &[
            "derive",
            "--in",
            &m,
            "--passphrase-stdin",
            "--network",
            "testnet",
        ],
        "TREZOR\n",
        false,
    );
    assert!(r.echo_after, "ECHO still off after exit:\n{}", r.shown);
}

#[test]
fn sv_p6_passphrase_pipe_unchanged() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("m.txt");
    std::fs::write(&p, format!("{MS1}\n")).unwrap();
    let o = assert_cmd::Command::cargo_bin("ms")
        .unwrap()
        .args(["derive", "--in"])
        .arg(&p)
        .args(["--passphrase-stdin", "--network", "testnet"])
        .write_stdin("TREZOR\n")
        .output()
        .unwrap();
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(all.contains("b4e3f5ed"), "fingerprint missing:\n{all}");
}

// ---- X: pins -------------------------------------------------------------------------------------------

#[cfg(unix)]
#[test]
fn sv_x1_no_discard_after_hashlock_phrase() {
    let r = run(
        &["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"],
        &format!("{PHRASE}\nzzaheadzz\n"),
        false,
    );
    assert!(
        !r.shown.contains("discarded"),
        "a discard note was printed:\n{}",
        r.shown
    );
}

/// A terminal whose echo the holder switched off stays as the holder set it (D4).
#[cfg(unix)]
#[test]
fn sv_x2_echo_off_terminal_left_as_is() {
    let r = on_pty_full(&["decode"], &format!("{MS1}\n"), true, true);
    assert_eq!(r.code, Some(0), "shown:\n{}", r.shown);
    assert!(!r.shown.contains(MS1), "ms1 displayed:\n{}", r.shown);
    assert!(!r.echo_after, "ms turned echo on:\n{}", r.shown);
}

#[cfg(unix)]
#[test]
fn sv_x3_hashlock_prompt_unchanged() {
    let r = run(
        &["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"],
        &format!("{PHRASE}\n"),
        false,
    );
    assert!(
        r.has_line("Type the hashlock phrase, then Enter."),
        "prompt missing:\n{}",
        r.shown
    );
}

#[cfg(unix)]
#[test]
fn sv_x4_echo_on_after_seed_read() {
    let r = run(&["decode"], &format!("{MS1}\n"), true);
    assert!(r.echo_after, "ECHO off after a seed read:\n{}", r.shown);
}

#[test]
fn sv_x5_no_hint_off_a_terminal() {
    let o = assert_cmd::Command::cargo_bin("ms")
        .unwrap()
        .arg("decode")
        .write_stdin(format!("{MS1}\n"))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        !err.contains("from stdin") && !err.contains("echo"),
        "stderr off a terminal: {err}"
    );
}
