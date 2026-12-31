//! **`--out FILE` — the first mode-aware code `ms` has ever had.**
//!
//! Measured before P2: `git grep -n 'fs::write\|OpenOptions\|set_permissions\|0o600\|0o077\|0o044\|st_mode'`
//! scoped to `crates/` returned **zero hits**, and `ms encode > backup.txt` under
//! the default umask 022 creates **0644** holding an `ms1` that decodes to the
//! seed. `--out` is the answer, and it is the ONLY place a mode is decided: a secret
//! on a stdout file that others have rights to is warned about (`advisory.rs`), never
//! refused, and the file's mode is left alone.
//!
//! The write itself is the shared crate's [`mnemonic_io_lib::write::write_private`],
//! adopted rather than reimplemented. Since mnemonic-io-lib 0.1.3 it writes the new
//! contents to a temporary file beside the target (0600, synced) and renames it over
//! the target, so a failed write leaves an existing target byte-identical, and the
//! mode is set on the temporary, not on a file the run is about to truncate.

use crate::error::{CliError, Result};
use std::path::Path;

/// What ms saw at `--out` before a write (R2 of FIX_bughunt1119_ms_out_writes).
#[derive(PartialEq, Eq)]
enum Before {
    /// A regular file (symlinks followed), by identity, length and mtime.
    Regular(Stamp),
    /// `NotFound`, a dangling symlink included.
    Absent,
    /// Anything else (a directory, a device, a FIFO, another lookup error).
    Other,
}

#[derive(PartialEq, Eq)]
struct Stamp {
    /// (dev, ino) on Unix; `None` elsewhere, where only (len, mtime) are compared.
    id: Option<(u64, u64)>,
    len: u64,
    mtime: Option<std::time::SystemTime>,
}

fn stamp(md: &std::fs::Metadata) -> Stamp {
    #[cfg(unix)]
    let id = {
        use std::os::unix::fs::MetadataExt;
        Some((md.dev(), md.ino()))
    };
    #[cfg(not(unix))]
    let id = None;
    Stamp {
        id,
        len: md.len(),
        mtime: md.modified().ok(),
    }
}

fn look_before(path: &Path) -> Before {
    match std::fs::metadata(path) {
        Ok(md) if md.is_file() => Before::Regular(stamp(&md)),
        Ok(_) => Before::Other,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Before::Absent,
        Err(_) => Before::Other,
    }
}

/// R2: the one failure line for an `--out` write. A state sentence is added only
/// when a second look at the file confirms it; otherwise nothing about the disk.
fn write_failure(path: &Path, err: &std::io::Error, before: &Before) -> CliError {
    let state = match (before, std::fs::metadata(path)) {
        (Before::Regular(s), Ok(md)) if md.is_file() && stamp(&md) == *s => {
            ". It is unchanged.".to_string()
        }
        (Before::Absent, Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            ". Nothing was written.".to_string()
        }
        _ => String::new(),
    };
    CliError::OutputWrite(format!(
        "cannot write the output: {}: {}{}",
        crate::argv_guard::flag_path("--out", path),
        err,
        state
    ))
}

/// R3: `--out` is never the file standard output is on. Called by every verb that
/// also prints on stdout, before anything is read, drawn or written.
pub(crate) fn refuse_stdout_alias(path: &Path) -> Result<()> {
    use mnemonic_io_lib::write::{same_file, Endpoint};
    // On macOS stat of /dev/fd/N identifies the device, not the open file.
    // Keep pipes and terminals out of this regular-file refusal.
    if same_file(Endpoint::Path(path), &[Endpoint::Stdout]).is_some()
        || (names_stdout_stream(path) && same_file(Endpoint::Stdout, &[Endpoint::Stdout]).is_some())
    {
        return Err(CliError::StdoutIsOut(format!(
            "{} and standard output are the same file (the same path, a symlink or a hard link), so what ms prints on stdout would go into the file it writes. With >, the redirect empties that file before ms starts; with >>, the file is untouched. Check that it still holds what you expect. Write to a new name.",
            crate::argv_guard::flag_path("--out", path)
        )));
    }
    Ok(())
}

/// The exit-8 (REFUSED) refusal for an existing `--out` path. `what` names the artifact
/// that cannot be re-made ("a --random preimage", "a new share set") or the verb ("ms encode").
/// `offers_replace` selects the tail: a verb that takes `--replace` says so (spec 1.1, BRIAN-1);
/// `split` and `hashlock --random` keep the base text.
fn exists_refusal(path: &std::path::Path, what: &str, offers_replace: bool) -> CliError {
    let tail = if offers_replace {
        "choose another file, or add --replace to overwrite it"
    } else if is_stream_alias(path)
        || path == Path::new("/dev/tty")
        || std::fs::symlink_metadata(path).is_ok_and(|m| !m.is_file())
    {
        "choose a new regular file"
    } else {
        "choose another file, or move the old one first"
    };
    CliError::Refused(format!(
        "{} already exists; {what} will not overwrite it ({tail})",
        crate::argv_guard::flag_path("--out", path)
    ))
}

/// Refuse an existing `--out` path BEFORE any input is read or randomness drawn.
/// `symlink_metadata` does not follow links, so a dangling symlink counts as
/// existing, as it does for `O_EXCL`. Any other lookup error is left for the
/// create to report. The create stays `create_new`: this check is early, not
/// atomic. For `split` and `hashlock --random`, which keep the base rule: any entry at the
/// name is refused. The one exception is an `--out` that names standard output as a stream
/// (`/dev/stdout`, `/dev/fd/1`): it is written into, so that `<ADV>` has something to warn about
/// (spec 1.1, *What exists* and T67).
pub(crate) fn refuse_existing_out(path: &std::path::Path, what: &str) -> Result<()> {
    if names_stdout_stream(path) {
        return Ok(());
    }
    match std::fs::symlink_metadata(path) {
        Ok(_) => Err(exists_refusal(path, what, false)),
        Err(_) => Ok(()),
    }
}

/// What stands at an `--out` name (spec 1.1, *What exists*; constellation J8 until U5 moves ms to io-lib).
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub(crate) enum Exists {
    /// `symlink_metadata` finds nothing.
    Absent,
    /// A standard-stream alias, a FIFO or a character device (`/dev/null`), named directly or
    /// through symbolic links: written into, never replaced.
    Stream,
    /// A directory, a socket or a symbolic-link loop: the write reports it (exit 32).
    Failure,
    /// A regular file, a hard link, a block device, a symbolic link to one, a dangling symbolic link.
    Present,
}

/// Is `p` itself one of the standard-stream alias names?
fn is_stream_alias(p: &Path) -> bool {
    let Some(s) = p.to_str() else { return false };
    if s == "/dev/stdout" || s == "/dev/stderr" {
        return true;
    }
    let fd = |prefix: &str| {
        s.strip_prefix(prefix)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    fd("/dev/fd/") || fd("/proc/self/fd/")
}

/// Classify `path` per spec 1.1 *What exists*.
pub(crate) fn classify(path: &Path) -> Exists {
    // The name, or a link on its symbolic-link chain, is a standard-stream alias.
    let mut cur = path.to_path_buf();
    for _ in 0..40 {
        if is_stream_alias(&cur) {
            return Exists::Stream;
        }
        match std::fs::symlink_metadata(&cur) {
            Ok(md) if md.file_type().is_symlink() => match std::fs::read_link(&cur) {
                Ok(t) => {
                    cur = match cur.parent() {
                        Some(par) if t.is_relative() => par.join(t),
                        _ => t,
                    };
                }
                Err(_) => break,
            },
            _ => break,
        }
    }
    // Every other spelling of a standard stream (`/proc/thread-self/fd/1`, `d/1` with `d` ->
    // `/dev/fd`) is that stream too, whatever type of file it is open on.
    #[cfg(unix)]
    if stdio_alias_of(path).is_some() {
        return Exists::Stream;
    }
    match std::fs::metadata(path) {
        Ok(md) => {
            let ft = md.file_type();
            #[cfg(unix)]
            let (stream, failure) = {
                use std::os::unix::fs::FileTypeExt;
                (
                    ft.is_fifo() || ft.is_char_device(),
                    ft.is_dir() || ft.is_socket(),
                )
            };
            #[cfg(not(unix))]
            let (stream, failure) = (false, ft.is_dir());
            if stream {
                Exists::Stream
            } else if failure {
                Exists::Failure
            } else {
                Exists::Present
            }
        }
        #[cfg(unix)]
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => Exists::Failure,
        Err(_) => match std::fs::symlink_metadata(path) {
            Ok(_) => Exists::Present,
            Err(_) => Exists::Absent,
        },
    }
}

/// The descriptor `p` names as spelled: 0, 1, 2 for `/dev/stdin|stdout|stderr`; N for `/dev/fd/N`
/// and `/proc/W/fd/N` (W = `self`, `thread-self`, this pid, `self/task/T` or `<this pid>/task/T`).
/// N and T are digits and the name must exist. Any other path is `None`. Copy of the matching part
/// of mnemonic-io-lib 0.1.7 `write::alias_fd` (private there).
#[cfg(unix)]
fn alias_fd(p: &Path) -> Option<i32> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let s = p.to_str()?;
    match s {
        "/dev/stdin" => return Some(0),
        "/dev/stdout" => return Some(1),
        "/dev/stderr" => return Some(2),
        _ => {}
    }
    let n = match s.strip_prefix("/dev/fd/") {
        Some(n) => n,
        None => {
            let (who, n) = s.strip_prefix("/proc/")?.rsplit_once("/fd/")?;
            let who = match who.split_once("/task/") {
                Some((w, t)) if digits(t) && w != "thread-self" => w,
                Some(_) => return None,
                None => who,
            };
            let me = std::fs::read_link("/proc/self").ok()?;
            if who != "self" && who != "thread-self" && Path::new(who) != me {
                return None;
            }
            n
        }
    };
    if !digits(n) {
        return None;
    }
    let fd = n.parse().ok()?;
    std::fs::symlink_metadata(p).ok()?;
    Some(fd)
}

/// The descriptor `p` names: as given, or as its canonical parent joined with its name
/// (`/dev/./stdout`, or `d/1` with `d` -> `/dev/fd`). Copy of io-lib 0.1.7 `spelled_alias`.
#[cfg(unix)]
fn spelled_alias(p: &Path) -> Option<i32> {
    if let Some(n) = alias_fd(p) {
        return Some(n);
    }
    let dir = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    std::fs::symlink_metadata(p).ok()?;
    alias_fd(&std::fs::canonicalize(dir).ok()?.join(p.file_name()?))
}

/// The descriptor `path` reaches: itself, or a hop of its last component's symlink chain (at most
/// 40 hops). Copy of io-lib 0.1.7 `stdio_alias_of`. The path is never opened.
#[cfg(unix)]
fn stdio_alias_of(path: &Path) -> Option<i32> {
    let mut p = path.to_path_buf();
    for _ in 0..=40 {
        if let Some(n) = spelled_alias(&p) {
            return Some(n);
        }
        if !std::fs::symlink_metadata(&p).ok()?.file_type().is_symlink() {
            return None;
        }
        let link = std::fs::read_link(&p).ok()?;
        p = if link.is_absolute() {
            link
        } else {
            p.parent()?.join(link)
        };
    }
    None
}

/// Does `--out` name standard output as a stream (spec 1.1, DP1)? A stream by [`classify`] that
/// names descriptor 1, or another descriptor with fd 1's identity (a dup of stdout), through
/// `/dev/stdout`, `/dev/fd/N`, `/proc/.../fd/N` or a symlink to one; the path is never opened. A
/// name that is no such alias is compared by device and inode with fd 1 (a FIFO or device path).
/// macOS says a different device and inode for `/dev/stdout` than fd 1 has, so the name decides.
pub(crate) fn names_stdout_stream(path: &Path) -> bool {
    #[cfg(unix)]
    {
        names_stdout_stream_as(path, crate::sink::stdout_identity())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// [`names_stdout_stream`] with fd 1's identity given (tests pass their own).
#[cfg(unix)]
fn names_stdout_stream_as(path: &Path, stdout: Option<(u64, u64)>) -> bool {
    names_fd_stream_as(path, 1, stdout)
}

/// Does `--out` name standard error as a stream? The same rule as [`names_stdout_stream`], for
/// fd 2: a card printed on stderr has to say that the artifact went there too.
pub(crate) fn names_stderr_stream(path: &Path) -> bool {
    #[cfg(unix)]
    {
        names_fd_stream_as(path, 2, crate::sink::fd_identity(2))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

#[cfg(unix)]
fn names_fd_stream_as(path: &Path, std_fd: i32, identity: Option<(u64, u64)>) -> bool {
    use std::os::unix::fs::MetadataExt;
    if classify(path) != Exists::Stream {
        return false;
    }
    if let Some(fd) = stdio_alias_of(path) {
        if fd == std_fd {
            return true;
        }
        return match (crate::sink::fd_identity(fd), identity) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        };
    }
    match (std::fs::metadata(path), identity) {
        (Ok(md), Some(id)) => (md.dev(), md.ino()) == id,
        _ => false,
    }
}

/// Does stdout carry a secret from this `--out`: no `--out` (stdout is where the artifact goes),
/// or an `--out` that names stdout as a stream. `<ADV>` fires exactly then (spec 1.1, DP1).
pub(crate) fn stdout_carries_the_artifact(out: Option<&Path>) -> bool {
    match out {
        None => true,
        Some(p) => names_stdout_stream(p),
    }
}

/// `--replace` is a usage error (exit 64) without `--out FILE`, and with `hashlock --random`, whose
/// preimage cannot be re-made. Checked right after J6 (`--out -` is already `None`); `--random` first.
pub(crate) fn check_replace_flag(replace: bool, out: Option<&Path>, random: bool) -> Result<()> {
    if replace && random {
        return Err(CliError::Usage(
            "--random never permits --replace: a random preimage cannot be re-made, so ms never overwrites a file with it. Give --out a new name."
                .to_string(),
        ));
    }
    if replace && out.is_none() {
        return Err(CliError::Usage("--replace requires --out FILE".to_string()));
    }
    Ok(())
}

/// BRIAN-1: an existing `--out` FILE is refused (exit 8) unless `--replace`. Called before any input
/// is read. A stream and a write failure are not refused here: the write handles them as at base.
pub(crate) fn refuse_existing_unless_replace(path: &Path, verb: &str, replace: bool) -> Result<()> {
    if !replace && classify(path) == Exists::Present {
        return Err(exists_refusal(path, &format!("ms {verb}"), true));
    }
    Ok(())
}

/// The write for a verb that takes `--replace`: with it, `write_artifact` (temp + rename). Without
/// it, a new file through `create_new`, so a file that appeared since the check is refused; a stream
/// and a write failure go to `write_artifact` as at base.
pub(crate) fn write_artifact_for(path: &Path, body: &str, verb: &str, replace: bool) -> Result<()> {
    if replace || matches!(classify(path), Exists::Stream | Exists::Failure) {
        write_artifact(path, body)
    } else {
        write_artifact_create_new(path, body, &format!("ms {verb}"), true)
    }
}

/// The `--out` target of a verb that reads its input and also prints (`decode`, `combine`): the
/// path, `--replace`, and the verb named in the refusal. `write` is the one write, made before
/// anything is printed on stdout (spec 1.1, DP5).
pub(crate) struct OutTarget<'a> {
    pub path: &'a Path,
    pub replace: bool,
    pub verb: &'static str,
}

impl OutTarget<'_> {
    /// Write `body` to the `--out` FILE (a new owner-only file; `--replace` overwrites).
    pub(crate) fn write(&self, body: &str) -> Result<()> {
        write_artifact_for(self.path, body, self.verb, self.replace)
    }
}

/// The checks of `decode --out` and `combine --out` that run before any input is read, in the
/// order of spec section 5: J6 (`--out -` is no `--out`; with `--json` it is usage), the
/// `--replace` flag, the stdout alias (only when ms prints on stdout), D6 against `--in` and
/// against standard input when the verb reads it, then the existing-FILE refusal.
pub(crate) fn gate_out_before_input(
    out: &mut Option<std::path::PathBuf>,
    replace: bool,
    json: bool,
    verb: &'static str,
    in_path: Option<&Path>,
    stdout_prints: bool,
    reads_stdin: bool,
) -> Result<()> {
    out_dash_means_no_out(out, json, false)?;
    check_replace_flag(replace, out.as_deref(), false)?;
    let Some(path) = out.as_deref() else {
        return Ok(());
    };
    if stdout_prints {
        refuse_stdout_alias(path)?;
    }
    refuse_same_file(Some(path), in_path, reads_stdin)?;
    refuse_existing_unless_replace(path, verb, replace)
}

/// D6 for standard input: `--out` is never the file the verb reads from stdin.
fn refuse_stdin_alias(path: &Path) -> Result<()> {
    use mnemonic_io_lib::write::{same_file, Endpoint};
    #[cfg(unix)]
    let stream_alias = names_fd_stream_as(path, 0, crate::sink::fd_identity(0))
        && same_file(Endpoint::Stdin, &[Endpoint::Stdin]).is_some();
    #[cfg(not(unix))]
    let stream_alias = false;
    if stream_alias || same_file(Endpoint::Path(path), &[Endpoint::Stdin]).is_some() {
        return Err(CliError::Refused(format!(
            "{} and standard input are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.",
            crate::argv_guard::flag_path("--out", path)
        )));
    }
    Ok(())
}

/// Like `write_artifact`, but REFUSES an existing path (exit 8, naming it)
/// instead of truncating. For artifacts that are a function of nothing and
/// cannot be re-made: `hashlock --random` (SPEC_ms_hashlock §4.1) and `split`.
///
/// The refusal names the PATH and never the artifact, for the same reason
/// `write_artifact`'s does.
pub(crate) fn write_artifact_create_new(
    path: &std::path::Path,
    body: &str,
    what: &str,
    offers_replace: bool,
) -> Result<()> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    // O_CREAT|O_EXCL: the check and the create are ONE syscall, so nothing can
    // slip a file in between them and be truncated (R0 r0 fidelity I-4).
    let mut f = match opts.open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(exists_refusal(path, what, offers_replace));
        }
        Err(e) => return Err(write_failure(path, &e, &Before::Absent)),
    };
    // cc1205 ms#3 (R7): the file, then its directory entry, are durable before
    // success is reported; any failure takes the removal below.
    let res = f
        .write_all(body.as_bytes())
        .and_then(|()| sync_durable(&f))
        .and_then(|()| {
            #[cfg(unix)]
            {
                let parent = match path.parent() {
                    Some(p) if !p.as_os_str().is_empty() => p,
                    _ => std::path::Path::new("."),
                };
                sync_durable(&std::fs::File::open(parent)?)?;
            }
            Ok(())
        });
    if let Err(e) = res {
        // R4: remove the partial file this run created (the same file the handle
        // holds), so a retry is not refused as "already exists".
        #[cfg(unix)]
        remove_partial(path, &f);
        return Err(write_failure(path, &e, &Before::Absent));
    }
    folder_rights_notice(path);
    Ok(())
}

/// `sync_all`, with mnemonic-io-lib's Apple rule (`write.rs` `sync_temp`): on
/// Apple targets std's `sync_all` is `F_FULLFSYNC`, which SMB and some FUSE
/// volumes refuse with ENOTSUP (45); there a plain `fsync(2)` runs and its
/// result stands. Any other error is returned unchanged.
fn sync_durable(f: &std::fs::File) -> std::io::Result<()> {
    let r = f.sync_all();
    #[cfg(target_vendor = "apple")]
    if matches!(&r, Err(e) if e.raw_os_error() == Some(45)) {
        use std::os::unix::io::AsRawFd;
        loop {
            // SAFETY: the descriptor belongs to `f`, which outlives the call.
            if unsafe { libc::fsync(f.as_raw_fd()) } == 0 {
                return Ok(());
            }
            let e = std::io::Error::last_os_error();
            if e.kind() != std::io::ErrorKind::Interrupted {
                return Err(e);
            }
        }
    }
    r
}

/// §6j J6 (D1, D2): `--out -` is "no `--out`" on every verb that prints on stdout. Called first in
/// `run`. With `--json` it is refused (exit 64) because both would write to stdout; `skip_json` is
/// `hashlock --random`, whose own refusal names both.
pub(crate) fn out_dash_means_no_out(
    out: &mut Option<std::path::PathBuf>,
    json: bool,
    skip_json: bool,
) -> Result<()> {
    if out.as_deref() == Some(Path::new("-")) {
        if json && !skip_json {
            return Err(CliError::Usage(
                "--out - and --json both write to stdout; give --out FILE, or leave out --out."
                    .to_string(),
            ));
        }
        *out = None;
    }
    Ok(())
}

/// §6j J8 (D6): `--out` is never the file `--in` reads (the same path, a symlink or a hard link).
/// `--in -` is compared as stdin, not as a pathname. Called before anything is read.
pub(crate) fn refuse_same_file(
    out: Option<&Path>,
    in_path: Option<&Path>,
    reads_stdin: bool,
) -> Result<()> {
    use mnemonic_io_lib::write::{same_file, Endpoint};
    if let (Some(o), Some(i)) = (out, in_path) {
        if i != Path::new("-") && same_file(Endpoint::Path(o), &[Endpoint::Path(i)]).is_some() {
            return Err(CliError::Refused(format!(
                "{} and {} are the same file (the same path, a symlink or a hard link), and ms does not write into a file it reads its input from. Write to a new name.",
                crate::argv_guard::flag_path("--out", o),
                crate::argv_guard::flag_path("--in", i)
            )));
        }
    }
    if let (Some(path), true) = (out, reads_stdin) {
        refuse_stdin_alias(path)?;
    }
    Ok(())
}

/// §6h's `shell_word`: a path that begins with `-` gets `./`; a path of letters, digits and
/// `_./,:@+-` is then printed as it is; any other is single-quoted with each `'` written `'\''`.
/// `None` for a path that is not UTF-8 or holds a control character or a backslash.
pub(crate) fn shell_word(p: &Path) -> Option<String> {
    let s = p.to_str()?;
    if s.chars().any(|c| c.is_control() || c == '\\') {
        return None;
    }
    let s = if s.starts_with('-') {
        format!("./{s}")
    } else {
        s.to_string()
    };
    let plain = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_./,:@+-".contains(c));
    Some(if plain {
        s
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    })
}

/// Is `path` `/dev/tty` itself (by device number, so a link to it counts)?
#[cfg(unix)]
fn is_controlling_terminal(path: &Path) -> bool {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    match (std::fs::metadata(path), std::fs::metadata("/dev/tty")) {
        (Ok(a), Ok(b)) => a.file_type().is_char_device() && a.rdev() == b.rdev(),
        _ => false,
    }
}

/// Printed after a write where `ms` cannot give a file owner-only rights (Windows).
fn folder_rights_notice(path: &Path) {
    use std::io::Write;
    if cfg!(not(unix)) {
        let name = shell_word(path).unwrap_or_else(|| "the --out file".to_string());
        let _ = writeln!(
            std::io::stderr(),
            "note: on Windows, {name} has the rights of its folder, not owner-only ones: keep it in a folder that only you can open."
        );
    }
}

/// §6j J8 (D7): the line printed after a successful write over an existing file.
fn replaced_notice(path: &Path) {
    use std::io::Write;
    let name = crate::argv_guard::warned_name("--out", path)
        .or_else(|| shell_word(path))
        .unwrap_or_else(|| "the --out file".to_string());
    // A closed stderr loses only the notice.
    let _ = writeln!(std::io::stderr(), "ms: replaced {name}");
}

/// Write `body` to `path`, owner-only, replacing an existing file through a
/// temporary and a rename (a failed write leaves it unchanged), naming the path on
/// failure.
///
/// The refusal names the PATH and never the artifact: a message that echoed
/// what it failed to write would put the material in a second place at exactly
/// the moment the operator is looking at the screen.
pub(crate) fn write_artifact(path: &std::path::Path, body: &str) -> Result<()> {
    let before = look_before(path);
    // A standard descriptor closed at exec is plugged with `/dev/null`: the artifact would be lost
    // with exit 0.
    #[cfg(unix)]
    if stdio_alias_of(path).is_some_and(crate::sink::was_closed) {
        let e = std::io::Error::from_raw_os_error(libc::EBADF);
        return Err(write_failure(path, &e, &before));
    }
    // A stream (a FIFO, `/dev/null`, a standard-stream alias) is written into, never replaced.
    let replaced = classify(path) == Exists::Present && matches!(before, Before::Regular(_));
    mnemonic_io_lib::write::write_private(path, body.as_bytes())
        .map_err(|e| write_failure(path, &e, &before))?;
    if classify(path) != Exists::Stream {
        folder_rights_notice(path);
    }
    if replaced {
        replaced_notice(path);
    }
    #[cfg(unix)]
    if is_controlling_terminal(path) {
        use std::io::Write;
        // A closed stderr loses only the warning.
        let _ = writeln!(
            std::io::stderr(),
            "warning: --out /dev/tty wrote the secret to your terminal; it stays on the screen and in the scrollback."
        );
    }
    Ok(())
}

#[cfg(test)]
mod second_look_tests {
    use super::*;

    fn msg(e: CliError) -> String {
        match e {
            CliError::OutputWrite(m) => m,
            _ => panic!("not an OutputWrite"),
        }
    }
    fn efbig() -> std::io::Error {
        std::io::Error::from_raw_os_error(27)
    }

    #[test]
    fn unchanged_is_claimed_for_an_untouched_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "old\n").unwrap();
        let before = look_before(&p);
        assert!(msg(write_failure(&p, &efbig(), &before)).ends_with(". It is unchanged."));
    }

    #[test]
    fn a_file_whose_length_changed_is_not_called_unchanged() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "old\n").unwrap();
        let before = look_before(&p);
        std::fs::write(&p, "much longer\n").unwrap();
        assert!(!msg(write_failure(&p, &efbig(), &before)).contains("unchanged"));
    }

    #[test]
    fn a_file_whose_mtime_changed_is_not_called_unchanged() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "old\n").unwrap();
        let before = look_before(&p);
        let f = std::fs::OpenOptions::new().write(true).open(&p).unwrap();
        f.set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
        assert!(!msg(write_failure(&p, &efbig(), &before)).contains("unchanged"));
    }

    #[cfg(unix)]
    #[test]
    fn a_replaced_file_of_equal_length_and_mtime_is_not_called_unchanged() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "old\n").unwrap();
        let mt = std::fs::metadata(&p).unwrap().modified().unwrap();
        let before = look_before(&p);
        let q = d.path().join("G");
        std::fs::write(&q, "new\n").unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .open(&q)
            .unwrap()
            .set_modified(mt)
            .unwrap();
        std::fs::rename(&q, &p).unwrap();
        assert!(!msg(write_failure(&p, &efbig(), &before)).contains("unchanged"));
    }

    #[test]
    fn a_file_that_appeared_is_not_called_nothing_written() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("N");
        let before = look_before(&p);
        std::fs::write(&p, "x").unwrap();
        assert!(!msg(write_failure(&p, &efbig(), &before)).contains("Nothing was written"));
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    /// §6h's `shell_word`: plain paths as they are, a leading `-` gets `./`,
    /// anything else single-quoted with `'` written `'\''`, and a path that
    /// cannot be shown safely gets no word.
    #[test]
    fn shell_word_quotes_per_6h() {
        let w = |s: &str| shell_word(Path::new(s));
        assert_eq!(w("r.txt").as_deref(), Some("r.txt"));
        assert_eq!(w("-r.txt").as_deref(), Some("./-r.txt"));
        assert_eq!(w("a b.txt").as_deref(), Some("'a b.txt'"));
        assert_eq!(w("it's").as_deref(), Some("'it'\\''s'"));
        assert_eq!(w("r\tx.txt"), None);
        assert_eq!(w("a\\b"), None);
    }
}

#[cfg(test)]
mod exclusive_write_tests {
    use super::*;

    fn refused(r: Result<()>) -> String {
        match r {
            Err(CliError::Refused(m)) => m,
            Err(_) => panic!("not a Refused error"),
            Ok(()) => panic!("the write succeeded over an existing file"),
        }
    }

    /// T58 (spec 1.1 BRIAN-1), plan row P5-14: a file that appears after any early check is refused
    /// with the BRIAN-1 text for the verb, and is byte-identical afterwards. Mutant: `write_artifact`
    /// (rename over the file) after an early check only.
    #[test]
    fn exclusive_write_refuses_a_file_that_appeared_after_the_check() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "appeared\n").unwrap();
        let m = refused(write_artifact_create_new(&p, "new\n", "ms encode", true));
        assert_eq!(
            m,
            "the --out file already exists; ms encode will not overwrite it (choose another file, or add --replace to overwrite it)"
        );
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "appeared\n");
    }

    #[test]
    fn existing_stream_has_no_move_advice() {
        for path in ["/dev/stderr", "/dev/tty"]
            .into_iter()
            .chain(cfg!(unix).then_some("/dev/null"))
        {
            let CliError::Refused(msg) =
                exists_refusal(std::path::Path::new(path), "a --random preimage", false)
            else {
                panic!()
            };
            assert!(msg.contains("choose a new regular file"));
            assert!(!msg.contains("move the old one"));
        }
    }

    /// `split` and `hashlock --random` pass `offers_replace = false` and keep the base text.
    #[test]
    fn exclusive_write_without_the_replace_offer_keeps_the_base_text() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "appeared\n").unwrap();
        let m = refused(write_artifact_create_new(
            &p,
            "new\n",
            "a new share set",
            false,
        ));
        assert_eq!(
            m,
            "the --out file already exists; a new share set will not overwrite it (choose another file, or move the old one first)"
        );
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "appeared\n");
    }

    /// Review s2, plant A4 (`write_artifact_for` always renames): without `--replace` the write is the
    /// exclusive create, so a file that is there is refused with the BRIAN-1 text and left as it was.
    #[test]
    fn write_artifact_for_without_replace_refuses_an_existing_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("F");
        std::fs::write(&p, "appeared\n").unwrap();
        let m = refused(write_artifact_for(&p, "new\n", "encode", false));
        assert_eq!(
            m,
            "the --out file already exists; ms encode will not overwrite it (choose another file, or add --replace to overwrite it)"
        );
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "appeared\n");
        write_artifact_for(&p, "new\n", "encode", true).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "new\n");
    }
}

#[cfg(all(test, unix))]
mod stdout_name_tests {
    use super::*;
    use std::os::unix::io::{AsRawFd, FromRawFd, OwnedFd};

    fn pipe() -> (OwnedFd, OwnedFd) {
        let mut fds = [0i32; 2];
        // SAFETY: pipe fills two fresh descriptors, each owned once below.
        unsafe {
            assert_eq!(libc::pipe(fds.as_mut_ptr()), 0);
            (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1]))
        }
    }
    fn dup(fd: &OwnedFd) -> OwnedFd {
        fd.try_clone().unwrap()
    }
    /// A pipe standing for stdout: its write end, and its identity.
    fn stand_in_pipe() -> (OwnedFd, Option<(u64, u64)>) {
        let (_r, w) = pipe();
        let id = crate::sink::fd_identity(w.as_raw_fd());
        std::mem::forget(_r);
        (w, id)
    }

    #[test]
    fn dev_stdout_names_stdout_whatever_its_stat() {
        // Identity none and a mismatching identity: the name alone decides.
        assert!(names_stdout_stream_as(Path::new("/dev/stdout"), None));
        assert!(names_stdout_stream_as(
            Path::new("/dev/stdout"),
            Some((1, 2))
        ));
    }

    #[test]
    fn dev_fd_1_and_proc_spellings_name_stdout_by_name() {
        for s in [
            "/dev/fd/1",
            "/proc/self/fd/1",
            "/proc/thread-self/fd/1",
            &format!("/proc/{}/fd/1", std::process::id()),
            &format!("/proc/self/task/{}/fd/1", std::process::id()),
        ] {
            if std::fs::symlink_metadata(s).is_err() {
                continue; // this OS has no such spelling
            }
            assert!(names_stdout_stream_as(Path::new(s), Some((1, 2))), "{s}");
        }
    }

    #[test]
    fn a_symlink_to_dev_stdout_names_stdout_by_name() {
        let d = tempfile::tempdir().unwrap();
        let l = d.path().join("L");
        std::os::unix::fs::symlink("/dev/stdout", &l).unwrap();
        let l2 = d.path().join("L2");
        std::os::unix::fs::symlink(&l, &l2).unwrap();
        assert!(names_stdout_stream_as(&l, Some((1, 2))));
        assert!(names_stdout_stream_as(&l2, Some((1, 2))));
    }

    #[test]
    fn dev_fd_n_as_a_dup_of_stdout_names_stdout_by_name() {
        let (w, id) = stand_in_pipe();
        let n = dup(&w);
        let p = format!("/dev/fd/{}", n.as_raw_fd());
        if std::fs::symlink_metadata(&p).is_err() {
            return;
        }
        assert!(names_stdout_stream_as(Path::new(&p), id));
    }

    #[test]
    fn dev_fd_n_as_another_pipe_does_not_name_stdout_by_name() {
        let (_w, id) = stand_in_pipe();
        let (r2, w2) = pipe();
        for fd in [r2.as_raw_fd(), w2.as_raw_fd()] {
            let p = format!("/dev/fd/{fd}");
            if std::fs::symlink_metadata(&p).is_err() {
                continue;
            }
            assert!(!names_stdout_stream_as(Path::new(&p), id), "{p}");
        }
    }

    #[test]
    fn an_unrelated_fifo_does_not_name_stdout_by_name() {
        let (_w, id) = stand_in_pipe();
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("F");
        let c = std::ffi::CString::new(f.to_str().unwrap()).unwrap();
        // SAFETY: mkfifo on a fresh path in a temp dir.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        assert!(!names_stdout_stream_as(&f, id));
        assert!(!names_stdout_stream_as(&f, None));
    }

    #[test]
    fn dotted_and_linked_directory_spellings_name_fd_1() {
        assert!(names_stdout_stream_as(
            Path::new("/dev/./stdout"),
            Some((1, 2))
        ));
        let d = tempfile::tempdir().unwrap();
        // d/dd -> /dev, so d/dd/stdout names /dev/stdout through a linked directory.
        let dd = d.path().join("dd");
        std::os::unix::fs::symlink("/dev", &dd).unwrap();
        assert!(names_stdout_stream_as(&dd.join("stdout"), Some((1, 2))));
        // d/df -> /dev/fd, so d/df/1 is /dev/fd/1 through a linked directory (the last
        // component is itself a link to a non-path there, so only the canonical-parent step finds it).
        if std::fs::symlink_metadata("/dev/fd/1").is_ok() {
            let df = d.path().join("df");
            std::os::unix::fs::symlink("/dev/fd", &df).unwrap();
            assert!(names_stdout_stream_as(&df.join("1"), Some((1, 2))));
        }
    }

    #[test]
    fn a_relative_symlink_to_dev_stdout_names_fd_1() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("sub")).unwrap();
        std::os::unix::fs::symlink("/dev/stdout", d.path().join("M")).unwrap();
        std::os::unix::fs::symlink("../M", d.path().join("sub/L")).unwrap();
        assert!(names_stdout_stream_as(
            &d.path().join("sub/L"),
            Some((1, 2))
        ));
    }

    #[test]
    fn a_named_fifo_with_fd_1s_identity_names_fd_1() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("F");
        let c = std::ffi::CString::new(f.to_str().unwrap()).unwrap();
        // SAFETY: mkfifo on a fresh path in a temp dir.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        let open = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&f)
            .unwrap();
        let id = crate::sink::fd_identity(open.as_raw_fd());
        assert!(id.is_some());
        assert!(names_stdout_stream_as(&f, id));
    }

    #[test]
    fn dev_stderr_is_not_stdout_and_a_missing_or_foreign_name_is_no_alias() {
        assert!(!names_stdout_stream_as(
            Path::new("/dev/stderr"),
            Some((1, 2))
        ));
        // Linux has no `/dev/fd/01`; macOS's fdesc does (CI run 50661861441: it names fd 1), where
        // the name rightly is an alias. So the row asks the OS whether the name exists.
        if std::fs::symlink_metadata("/dev/fd/01").is_err() {
            assert!(!names_stdout_stream_as(
                Path::new("/dev/fd/01"),
                Some((1, 2))
            ));
        }
        assert!(!names_stdout_stream_as(
            Path::new("/dev/fd/999999"),
            Some((1, 2))
        ));
        // The parent process's fd 1 is its own: another pid's spelling is no alias of ours.
        // A child whose fd 1 is a pipe (its stderr pipe, `1>&2`): a FIFO whatever the test runner's own stdout is.
        let mut child = std::process::Command::new("sh")
            .args(["-c", "exec sleep 5 1>&2"])
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let p = format!("/proc/{}/fd/1", child.id());
        if std::fs::symlink_metadata(&p).is_ok() {
            assert!(!names_stdout_stream_as(Path::new(&p), Some((1, 2))), "{p}");
        }
        child.kill().unwrap();
        child.wait().unwrap();
    }

    #[test]
    fn dev_fd_n_as_a_regular_file_is_not_fd_1() {
        let f = tempfile::tempfile().unwrap();
        let p = format!("/dev/fd/{}", f.as_raw_fd());
        if std::fs::symlink_metadata(&p).is_err() {
            return;
        }
        assert!(!names_stdout_stream_as(Path::new(&p), Some((1, 2))));
        assert!(!names_stdout_stream_as(Path::new(&p), None));
    }

    #[test]
    fn dev_fd_n_as_a_dup_of_a_regular_file_stdout_names_fd_1() {
        let f = tempfile::tempfile().unwrap();
        let n = f.try_clone().unwrap();
        let id = crate::sink::fd_identity(f.as_raw_fd());
        assert!(id.is_some());
        let p = format!("/dev/fd/{}", n.as_raw_fd());
        if std::fs::symlink_metadata(&p).is_err() {
            return;
        }
        assert!(names_stdout_stream_as(Path::new(&p), id));
    }

    #[test]
    fn a_regular_file_never_names_stdout_by_name() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("R");
        std::fs::write(&f, "x").unwrap();
        assert!(!names_stdout_stream_as(&f, Some((1, 2))));
    }
}

#[cfg(unix)]
fn remove_partial(path: &Path, f: &std::fs::File) {
    use std::os::unix::fs::MetadataExt;
    if let (Ok(h), Ok(n)) = (f.metadata(), std::fs::symlink_metadata(path)) {
        if (h.dev(), h.ino()) == (n.dev(), n.ino()) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(all(test, unix))]
#[test]
fn partial_cleanup_preserves_a_replaced_entry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("out");
    let f = std::fs::File::create(&path).unwrap();
    std::fs::rename(&path, dir.path().join("old")).unwrap();
    std::fs::write(&path, b"replacement").unwrap();
    remove_partial(&path, &f);
    assert_eq!(std::fs::read(&path).unwrap(), b"replacement");
    remove_partial(&dir.path().join("old"), &f);
    assert!(!dir.path().join("old").try_exists().unwrap());
}
