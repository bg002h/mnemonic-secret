//! cc1205 ms#3 (cc1205-ms3-hashlock-random-no-fsync; grading R7): the
//! create-new `--out` writer (`hashlock --random --out F`, `split --out F`)
//! reports success, and prints the digest, only after F and its directory are
//! synced; a failed sync removes F and exits with the write-failure code (32).
//! Public CLI. An LD_PRELOAD shim (built with `cc`) logs the target of every
//! fsync/fdatasync and, under FSYNC_FAIL, makes fsync return EIO: `all` fails
//! every fsync, `dir` only an fsync of a directory. Linux with glibc only (a static musl binary ignores LD_PRELOAD).
#![cfg(all(target_os = "linux", target_env = "gnu"))]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SHIM: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static void note(int fd, const char *what) {
  char l[64], t[4096]; snprintf(l, sizeof l, "/proc/self/fd/%d", fd);
  ssize_t n = readlink(l, t, sizeof t - 1); if (n < 0) return; t[n] = 0;
  const char *log = getenv("FSYNC_LOG"); if (!log) return;
  FILE *f = fopen(log, "a"); if (!f) return; fprintf(f, "%s %s\n", what, t); fclose(f);
}
static int fail(int fd) {
  const char *m = getenv("FSYNC_FAIL"); if (!m) return 0;
  if (strcmp(m, "all") == 0) return 1;
  struct stat st;
  return strcmp(m, "dir") == 0 && fstat(fd, &st) == 0 && S_ISDIR(st.st_mode);
}
int fsync(int fd) {
  static int (*r)(int); if (!r) r = dlsym(RTLD_NEXT, "fsync");
  note(fd, "fsync"); if (fail(fd)) { errno = EIO; return -1; } return r(fd);
}
int fdatasync(int fd) {
  static int (*r)(int); if (!r) r = dlsym(RTLD_NEXT, "fdatasync");
  note(fd, "fdatasync"); if (fail(fd)) { errno = EIO; return -1; } return r(fd);
}
"#;

const HEX32: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\n";
const HEX16: &str = "00000000000000000000000000000000\n";

struct Run {
    out: Output,
    log: String,
    dir: PathBuf,
    file: PathBuf,
    _tmp: tempfile::TempDir,
}

/// Runs `ms <args> <outdir>/<name>` under the shim, `stdin` on fd 0.
fn run(args: &[&str], name: &str, stdin: &str, fail: Option<&str>) -> Run {
    let tmp = tempfile::tempdir().unwrap();
    let c = tmp.path().join("shim.c");
    std::fs::write(&c, SHIM).unwrap();
    let so = tmp.path().join("shim.so");
    let st = Command::new("cc")
        .args(["-shared", "-fPIC", "-o"])
        .arg(&so)
        .arg(&c)
        .arg("-ldl")
        .status()
        .unwrap();
    assert!(st.success(), "cc failed");
    let log = tmp.path().join("log");
    let dir = tmp.path().join("outdir");
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join(name);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ms"));
    cmd.args(args)
        .arg(&file)
        .env("LD_PRELOAD", &so)
        .env("FSYNC_LOG", &log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(m) = fail {
        cmd.env("FSYNC_FAIL", m);
    }
    let mut ch = cmd.spawn().unwrap();
    ch.stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = ch.wait_with_output().unwrap();
    let log = std::fs::read_to_string(&log).unwrap_or_default();
    Run {
        out,
        log,
        dir,
        file,
        _tmp: tmp,
    }
}

fn synced(log: &str, p: &Path) -> bool {
    let p = p.to_string_lossy();
    log.lines()
        .any(|l| l.split_once(' ').is_some_and(|(_, t)| t == p))
}

fn assert_synced(r: &Run) {
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(0), "{err}");
    assert!(
        synced(&r.log, &r.file),
        "the file was never fsynced: {:?}",
        r.log
    );
    assert!(
        synced(&r.log, &r.dir),
        "the directory was never fsynced: {:?}",
        r.log
    );
}

/// Exit 32, the exact failure line, nothing on stdout, no file left.
fn assert_failed_closed(r: &Run) {
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(32), "stderr: {err}");
    assert_eq!(
        err,
        format!(
            "ms: cannot write the output: {}: Input/output error (os error 5). Nothing was written.\n",
            r.file.display()
        )
    );
    assert!(
        r.out.stdout.is_empty(),
        "stdout: {:?}",
        String::from_utf8_lossy(&r.out.stdout)
    );
    assert!(
        std::fs::symlink_metadata(&r.file).is_err(),
        "the file was left behind"
    );
}

const HASHLOCK_RANDOM: &[&str] = &["hashlock", "--random", "--no-engraving-card", "--out"];
const SPLIT: &[&str] = &["split", "--hex", "-", "-k", "2", "-n", "3", "--out"];

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_random_out_syncs_file_and_directory() {
    assert_synced(&run(HASHLOCK_RANDOM, "preimage.ms1", "", None));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_split_out_syncs_file_and_directory() {
    assert_synced(&run(SPLIT, "shares.txt", HEX16, None));
}

/// Control: the overwrite path (`--hex`, write_artifact -> mnemonic-io-lib)
/// already syncs, so the shim sees fsyncs.
#[test]
fn cc1205_ms3_hashlock_random_no_fsync_control_hex_out_syncs() {
    let r = run(
        &["hashlock", "--hex", "-", "--no-engraving-card", "--out"],
        "preimage.ms1",
        HEX32,
        None,
    );
    let err = String::from_utf8_lossy(&r.out.stderr);
    assert_eq!(r.out.status.code(), Some(0), "{err}");
    assert!(!r.log.is_empty(), "the shim saw no fsync");
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_file_sync_failure_prints_no_digest() {
    assert_failed_closed(&run(HASHLOCK_RANDOM, "preimage.ms1", "", Some("all")));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_dir_sync_failure_prints_no_digest() {
    assert_failed_closed(&run(HASHLOCK_RANDOM, "preimage.ms1", "", Some("dir")));
}

#[test]
fn cc1205_ms3_hashlock_random_no_fsync_split_sync_failure_prints_no_share() {
    assert_failed_closed(&run(SPLIT, "shares.txt", HEX16, Some("all")));
}
