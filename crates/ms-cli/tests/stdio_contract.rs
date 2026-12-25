//! FIX_stdio_contract (§6j J3, J4, J6, J8, J10): one test per R row of
//! `design/FIX_stdio_contract.rows.tsv`.
//!
//! A shell row runs exactly as printed in that file (`bash -c`, a fresh empty
//! directory, the `ms` under test first on PATH, stdin `/dev/null`). Each R test
//! with an O row runs the O form too and asserts equal stdout, stderr and exit.
//! The terminal rows (R50-R59, R61, R62) drive a pty instead of `script`.

use std::process::{Command, Stdio};

const ROWS: &str = include_str!("../../../design/FIX_stdio_contract.rows.tsv");
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const PH: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
/// The D6 refusal text (after `error: `).
const D: &str = "the --out file and the --in file are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.";
const CARD3: &str = "word count: 12\nlanguage: english (BIP-39 checksum valid)\npassphrase: not stored in ms1 (record separately if used)\n";
const WARN: &str = "warning: stdout carries private key material (can spend) — encrypt it (e.g. '| age -e ...') or rerun with --out FILE, which writes it owner-only\n";

#[derive(Debug, PartialEq, Eq)]
struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn row(id: &str) -> Out {
    let cmd = ROWS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let (i, c) = l.split_once('\t')?;
            (i == id).then_some(c)
        })
        .unwrap_or_else(|| panic!("no row {id}"));
    let bin = assert_cmd::cargo::cargo_bin("ms");
    let dir = bin.parent().unwrap().to_path_buf();
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let d = tempfile::tempdir().unwrap();
    let o = Command::new("bash")
        .arg("-c")
        .arg(cmd)
        .current_dir(d.path())
        .env("PATH", path)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn held(verb: &str, thing: &str) -> String {
    format!("ms: stdin held 2 lines; {verb} reads one {thing} (its lines are joined)\n")
}

// ---- J6 `--out -` ----

#[test]
fn stdio_r1_out_dash_is_stdout_encode() {
    let r = row("R1");
    assert_eq!(r, row("O1"));
    assert_eq!(r.code, 0);
    assert!(r.stdout.starts_with("ms10entr"), "{r:?}");
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r2_out_dash_json_refused() {
    let r = row("R2");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stdout,
        "{\"schema_version\":\"1\",\"error\":{\"kind\":\"Usage\",\"message\":\"--out - and --json both write to stdout; give --out FILE, or leave out --out.\",\"exit_code\":64,\"details\":null}}\n"
    );
    assert_eq!(r.stderr, "");
}

#[test]
fn stdio_r3_random_out_dash_refused() {
    let r = row("R3");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: --random needs --out FILE: a preimage that reaches no file is data loss (--json and --out - are stdout and do not count)\n"
    );
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r4_out_dash_is_stdout_repair() {
    let r = row("R4");
    assert_eq!(r, row("O4"));
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r5_out_dash_is_stdout_split() {
    let r = row("R5");
    // macOS `wc -l` pads its count with spaces ("       3"); the count itself is asserted exactly.
    let got = if cfg!(target_os = "macos") {
        r.stdout.trim_start()
    } else {
        r.stdout.as_str()
    };
    assert_eq!(got, "3\n", "{r:?}");
}

#[test]
fn stdio_r6_out_dash_is_stdout_hashlock() {
    let r = row("R6");
    assert_eq!(r, row("O6"));
    assert!(!r.stdout.contains("a file"), "{r:?}");
}

#[test]
fn stdio_r7_out_dash_json_refused_hashlock() {
    let r = row("R7");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(r.stderr, "");
    assert_eq!(r.stdout, "", "no file ./-: {r:?}");
}

#[test]
fn stdio_r8_override_placeholder_never_binds_to_out() {
    let r = row("R8");
    assert_eq!(
        r.stdout,
        "error: a value is required for '--out <FILE>' but none was supplied\n"
    );
}

#[test]
fn stdio_r9_gen_man_out_dash_is_a_directory() {
    let r = row("R9");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, "a directory ./- exists\n");
}

// ---- J8 same file ----

fn same_file_refused(id: &str, kept: &str) {
    let r = row(id);
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stderr, format!("error: {D}\n"));
    assert_eq!(r.stdout, kept, "{r:?}");
}

#[test]
fn stdio_r10_same_file_refused_encode() {
    same_file_refused("R10", &format!("p.txt: {PH}\n"));
}

#[test]
fn stdio_r11_same_file_refused_symlink() {
    same_file_refused("R11", &format!("p.txt: {PH}\n"));
}

#[test]
fn stdio_r12_same_file_refused_hard_link() {
    same_file_refused("R12", &format!("p.txt: {PH}\n"));
}

#[test]
fn stdio_r13_same_file_refused_split() {
    same_file_refused("R13", &format!("p.txt: {PH}\n"));
}

#[test]
fn stdio_r13b_same_file_before_k_n() {
    same_file_refused("R13b", &format!("p.txt: {PH}\n"));
}

#[test]
fn stdio_r14_same_file_refused_repair() {
    same_file_refused("R14", &format!("m.txt: {MS1}\n"));
}

#[test]
fn stdio_r15_same_file_refused_hashlock() {
    let r = row("R15");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(r.stderr, format!("error: {D}\n"));
    assert!(r.stdout.starts_with("h.txt: ms10hash"), "{r:?}");
}

#[test]
fn stdio_r16_stdin_alias_refused() {
    let r = row("R16");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stderr,
        format!("error: {}\n", D.replace("the --in file", "standard input"))
    );
    assert_eq!(r.stdout, format!("p.txt: {PH}\n"));
}

#[test]
fn stdin_alias_refused_before_reading() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("in");
    std::fs::write(&p, b"unread").unwrap();
    for args in [
        "encode --hex - --replace",
        "encode --phrase - --replace",
        "split --in - -k 2 -n 3",
        "repair --ms1 - --replace",
        "hashlock --hashlock-phrase-stdin --replace",
        "hashlock --hex - --replace",
        "hashlock --in - --replace",
    ] {
        let input = std::fs::File::open(&p).unwrap();
        let mut observer = input.try_clone().unwrap();
        let o = Command::new(assert_cmd::cargo::cargo_bin("ms"))
            .args(args.split_whitespace())
            .arg("--out")
            .arg(&p)
            .stdin(input)
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(8), "{args}: {o:?}");
        assert_eq!(
            String::from_utf8(o.stderr).unwrap(),
            format!("error: {}\n", D.replace("the --in file", "standard input")),
            "{args}"
        );
        assert_eq!(std::io::Seek::stream_position(&mut observer).unwrap(), 0);
        assert_eq!(std::fs::read(&p).unwrap(), b"unread");
    }
}

/// The same refusal when `--out` names standard input as a stream. On macOS `stat` of these names
/// gives the device, so this row is what holds that branch there.
#[cfg(unix)]
#[test]
fn stdin_stream_name_as_out_refused() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("in");
    std::fs::write(&p, b"unread").unwrap();
    for alias in ["/dev/stdin", "/dev/fd/0"] {
        let o = Command::new(assert_cmd::cargo::cargo_bin("ms"))
            .args(["encode", "--hex", "-", "--replace", "--out", alias])
            .stdin(std::fs::File::open(&p).unwrap())
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(8), "{alias}: {o:?}");
        assert!(
            String::from_utf8(o.stderr)
                .unwrap()
                .contains("and standard input are the same file"),
            "{alias}"
        );
        assert_eq!(std::fs::read(&p).unwrap(), b"unread");
    }
}

// ---- J8 replace notice ----

#[test]
fn stdio_r17_replaced_line_spec_row() {
    assert_eq!(row("R17").stdout, "1\n");
}

#[test]
fn stdio_r18_replaced_line_first() {
    let r = row("R18");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stderr, format!("ms: replaced r.txt\n{CARD3}"));
}

#[test]
fn stdio_r19_no_replaced_line_for_a_new_file() {
    assert_eq!(row("R19").stdout, "0\n");
}

#[test]
fn stdio_r20_replaced_path_single_quoted() {
    assert_eq!(row("R20").stdout, "ms: replaced 'a b.txt'\n");
}

#[test]
fn stdio_r21_replaced_leading_dash_gets_dot_slash() {
    assert_eq!(row("R21").stdout, "ms: replaced ./-r.txt\n");
}

#[test]
fn stdio_r22_replaced_unprintable_path_named_by_flag() {
    assert_eq!(row("R22").stdout, "ms: replaced the --out file\n");
}

#[test]
fn stdio_r23_replaced_symlink_named_as_given() {
    assert_eq!(row("R23").stdout, "ms: replaced l.txt\n");
}

#[test]
fn stdio_r24_replaced_line_repair() {
    let r = row("R24");
    assert_eq!(r.code, 0, "{r:?}");
    // DP3: with `--out FILE` stdout carries nothing and the advisory does not fire.
    assert_eq!(r.stdout, "");
    assert_eq!(
        r.stderr,
        "ms: replaced o.txt\nrepair: wrote the private file. Corrected symbols: 0\n"
    );
}

#[test]
fn stdio_r25_replaced_line_hashlock() {
    let r = row("R25");
    let mut l = r.stdout.lines();
    assert_eq!(l.next(), Some("ms: replaced o.txt"));
    assert_eq!(
        l.next(),
        Some("THE PREIMAGE -- the secret -- is in o.txt, not on this card. stdout carries only the public digest.")
    );
}

#[test]
fn stdio_r26_random_never_replaces() {
    let r = row("R26");
    assert_eq!(r.code, 8, "{r:?}");
    assert!(!r.stderr.contains("replaced"), "{r:?}");
    assert_eq!(r.stdout, "ex.txt: x\n");
}

/// BRIAN-1: an existing `--out` FILE is refused unless `--replace` is given.
#[test]
fn stdio_r27_existing_out_refused_without_replace() {
    let r = row("R27");
    assert_eq!(r.code, 8, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: the --out file already exists; ms encode will not overwrite it (choose another file, or add --replace to overwrite it)\n"
    );
    assert_eq!(r.stdout, "o.txt: old\n");
}

// ---- J4 BOM ----

#[test]
fn stdio_r30_bom_decode_stdin() {
    let r = row("R30");
    assert_eq!(r, row("O30"));
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r31_bom_encode_in_file() {
    let r = row("R31");
    assert_eq!(r, row("O31"));
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r32_bom_crlf_decode_in_file() {
    let r = row("R32");
    assert_eq!(r, row("O32"));
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r33_bom_encode_hex_stdin() {
    let r = row("R33");
    assert_eq!(r, row("O33"));
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r34_bom_combine_stdin() {
    let r = row("R34");
    assert_eq!(r, row("O34"));
    assert_eq!(r.code, 0, "{r:?}");
}

#[test]
fn stdio_r35_bom_combine_in_file() {
    let r = row("R35");
    assert_eq!(r, row("O34"));
}

#[test]
fn stdio_r36_second_bom_kept() {
    let r = row("R36");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "note: the input still starts with a byte-order mark (U+FEFF) after one was removed; remove it.\nerror: string length 53 not in allowed lengths [50, 51, 56, 58, 62, 64, 69, 70, 75, 77]\n",
        "{r:?}"
    );
}

#[test]
fn stdio_r37_passphrase_bom_untouched() {
    let r = row("R37");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.contains("306a48ec"), "{r:?}");
}

#[test]
fn stdio_r38_hashlock_phrase_bom_untouched() {
    let r = row("R38");
    assert_eq!(r.code, 2, "{r:?}");
    assert!(r.stderr.contains("byte 0xef at position 0"), "{r:?}");
}

// ---- J4 joined lines ----

#[test]
fn stdio_r40_joined_lines_spec_row() {
    assert_eq!(row("R40").stdout, "1\n");
}

#[test]
fn stdio_r41_joined_lines_on_failure() {
    let r = row("R41");
    assert_eq!(r.code, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        format!(
            "{}error: stdin holds 2 ms1 strings; `ms decode` reads one at a time: put one alone in a \
             file and run `ms decode --in FILE` (shares of one set are recombined with \
             `ms combine --in FILE`, one per line)\n",
            held("decode", "ms1 string")
        )
    );
}

#[test]
fn stdio_r42_joined_lines_on_success() {
    let r = row("R42");
    assert_eq!(r.code, 0, "{r:?}");
    assert!(r.stdout.starts_with("entropy: 0000"), "{r:?}");
    assert_eq!(
        r.stderr,
        format!(
            "{}note: --language defaulted to 'english'; if your wallet was created with a different wordlist, decode with --language <lang>.\n{WARN}",
            held("decode", "ms1 string")
        )
    );
}

#[test]
fn stdio_r43_blank_lines_are_not_counted() {
    assert_eq!(row("R43").stdout, "0\n");
}

#[test]
fn stdio_r44_joined_lines_phrase() {
    let r = row("R44");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, format!("{MS1}\n"));
    assert_eq!(
        r.stderr,
        format!("{}{CARD3}{WARN}", held("encode", "phrase"))
    );
}

#[test]
fn stdio_r45_no_joined_line_for_in_file() {
    assert_eq!(row("R45").stdout, "0\n");
}

#[test]
fn stdio_r46_joined_lines_in_dash() {
    let r = row("R46");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, held("decode", "ms1 string"));
}

#[test]
fn stdio_r47_joined_lines_hex() {
    let r = row("R47");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(r.stdout, held("encode", "hex string"));
}

#[test]
fn stdio_r48_no_joined_line_for_combine() {
    assert_eq!(row("R48").stdout, "0\n");
}

#[test]
fn stdio_r49_joined_lines_verify_phrase() {
    let r = row("R49");
    assert_eq!(r.code, 0, "{r:?}");
    assert_eq!(
        r.stdout,
        "OK: round-trip valid (12 words, language=english)\n"
    );
    assert_eq!(r.stderr, held("verify", "phrase"));
}

// ---- J3 terminal hint (a pty) ----

#[cfg(unix)]
mod tty {
    use std::io::{Read, Write};
    use std::os::fd::FromRawFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    /// What the terminal displayed, for `ms args` run in `dir` with stdin and
    /// stderr on a pty, `typed` typed, then EOT.
    #[allow(clippy::zombie_processes)] // every panic path is a failed test
    pub fn shown(dir: &std::path::Path, args: &[&str], typed: &str) -> String {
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
        let slave_in = unsafe { Stdio::from(std::fs::File::from_raw_fd(libc::dup(slave))) };
        let slave_err = unsafe { Stdio::from(std::fs::File::from_raw_fd(libc::dup(slave))) };
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("ms"));
        cmd.args(args)
            .current_dir(dir)
            .stdin(slave_in)
            .stderr(slave_err)
            .stdout(Stdio::piped());
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let mut child = cmd.spawn().unwrap();
        unsafe { libc::close(slave) };
        let mut master = unsafe { std::fs::File::from_raw_fd(master) };
        std::thread::sleep(Duration::from_millis(700));
        master.write_all(typed.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        master.write_all(&[0x04]).unwrap();
        let mut shown = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut stdout = child.stdout.take().unwrap();
        unsafe {
            use std::os::fd::AsRawFd;
            let fd = master.as_raw_fd();
            let fl = libc::fcntl(fd, libc::F_GETFL);
            libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK);
        }
        let mut done = false;
        while Instant::now() < deadline {
            let mut buf = [0u8; 4096];
            if let Ok(n) = master.read(&mut buf) {
                shown.extend_from_slice(&buf[..n]);
            }
            if child.try_wait().unwrap().is_some() {
                done = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if !done {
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
        let mut sink = String::new();
        let _ = stdout.read_to_string(&mut sink);
        String::from_utf8_lossy(&shown).into_owned()
    }
}

#[cfg(unix)]
fn on_tty(args: &[&str]) -> String {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("m.txt"), format!("{MS1}\n")).unwrap();
    tty::shown(d.path(), args, "")
}

#[cfg(unix)]
fn hint(what: &str, alt: bool) -> String {
    let or = if alt {
        " (To read a file instead, run it with --in FILE and without `-`, `--ms1 -` or `--phrase -`.)"
    } else {
        ""
    };
    format!("ms: reading {what} from stdin — end with Ctrl-D.{or}")
}

/// Row ms-stdio-split-in-dash-rows: the hint names the phrase on `split` and `encode` for
/// `--in -` and `--phrase -`, with the `--in FILE` alternative.
#[cfg(unix)]
#[test]
fn ms_stdio_split_in_dash_rows() {
    for args in [
        &["split", "--phrase", "-", "-k", "2", "-n", "3"][..],
        &["split", "--in", "-", "-k", "2", "-n", "3"][..],
        &["encode", "--in", "-"][..],
    ] {
        let s = on_tty(args);
        assert!(
            s.contains(&(hint("the phrase", true) + "\r\n")),
            "{args:?}: {s}"
        );
    }
}

#[cfg(unix)]
#[test]
fn stdio_r50_tty_hint_spec_row() {
    let s = on_tty(&["decode"]);
    assert!(
        s.contains("ms: reading ") && s.contains(" from stdin — end with Ctrl-D"),
        "{s}"
    );
}

#[cfg(unix)]
#[test]
fn stdio_r51_tty_hint_decode() {
    let s = on_tty(&["decode"]);
    assert!(s.contains(&(hint("the ms1 string", true) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r52_tty_hint_encode_hex() {
    let s = on_tty(&["encode", "--hex", "-"]);
    assert!(s.contains(&(hint("the hex string", false) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r53_tty_hint_encode_phrase() {
    let s = on_tty(&["encode", "--phrase", "-"]);
    assert!(s.contains(&(hint("the phrase", true) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r54_tty_hint_verify_phrase() {
    let s = on_tty(&["verify", "--in", "m.txt", "--phrase", "-"]);
    assert!(s.contains(&(hint("the phrase", false) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r55_tty_hint_repair() {
    let s = on_tty(&["repair", "--ms1", "-"]);
    assert!(s.contains(&(hint("the ms1 string", true) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r56_tty_hint_combine() {
    let s = on_tty(&["combine", "-"]);
    assert!(s.contains(&(hint("the shares", true) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r57_tty_hint_derive_hex() {
    let s = on_tty(&["derive", "--hex", "-", "--network", "testnet"]);
    assert!(s.contains(&(hint("the hex string", false) + "\r\n")), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r58_no_tty_hint_for_passphrase() {
    let s = on_tty(&["derive", "--in", "m.txt", "--passphrase-stdin"]);
    assert!(!s.contains("from stdin — end with Ctrl-D"), "{s}");
}

#[cfg(unix)]
#[test]
fn stdio_r59_hashlock_phrase_prompt_unchanged() {
    let s = on_tty(&["hashlock", "--kind", "sha256", "--hashlock-phrase-stdin"]);
    assert!(s.contains("Type the hashlock phrase, then Enter."), "{s}");
    assert!(!s.contains("Ctrl-D"), "{s}");
}

#[test]
fn stdio_r60_no_hint_off_a_terminal() {
    assert_eq!(row("R60").stdout, "0\n");
}

#[cfg(unix)]
#[test]
fn stdio_r62_tty_hint_hashlock_hex() {
    let s = on_tty(&["hashlock", "--hex", "-"]);
    assert!(s.contains(&(hint("the hex string", false) + "\r\n")), "{s}");
}

// ---- J10 leading-dash remedy ----

#[test]
fn stdio_r70_leading_dash_remedy_spec_row() {
    assert_eq!(row("R70").stdout, "1\n");
}

#[test]
fn stdio_r71_leading_dash_remedy_text() {
    let r = row("R71");
    assert_eq!(r.code, 64, "{r:?}");
    assert_eq!(
        r.stderr,
        "error: unexpected argument at position 3 (not echoed)\n\n  tip: a value that begins with '-' is read as a flag; write it as --in=VALUE or ./VALUE\n\nUsage: ms decode [OPTIONS] [MS1]\n\nFor more information, try '--help'.\n"
    );
}

#[test]
fn stdio_r72_the_remedies_run() {
    let r = row("R72");
    assert_eq!(
        r.stdout,
        "entropy: 00000000000000000000000000000000\nentropy: 00000000000000000000000000000000\n"
    );
}

#[test]
fn stdio_r73_leading_dash_remedy_out() {
    let r = row("R73");
    assert_eq!(r.code, 64, "{r:?}");
    assert!(
        r.stderr.starts_with(
            "error: unexpected argument at position 5 (not echoed)\n\n  tip: a value that begins with '-' is read as a flag; write it as --out=VALUE or ./VALUE\n\nUsage: "
        ),
        "{r:?}"
    );
}

#[test]
fn stdio_r74_leading_dash_remedy_short_flag() {
    let r = row("R74");
    assert_eq!(r.code, 64, "{r:?}");
    // No tip on a numeric option (2026-12-24): `-k=-2` ends in a range error.
    assert!(
        r.stderr
            .starts_with("error: unexpected argument at position 5 (not echoed)\n\nUsage: "),
        "{r:?}"
    );
}

#[test]
fn stdio_r75_no_remedy_for_a_positional() {
    let r = row("R75");
    assert_eq!(r.code, 64, "{r:?}");
    assert!(!r.stderr.contains("tip:"), "{r:?}");
}

#[test]
fn stdio_r76_no_remedy_after_an_equals_value() {
    let r = row("R76");
    assert_eq!(r.code, 64, "{r:?}");
    assert!(!r.stderr.contains("tip:"), "{r:?}");
}
