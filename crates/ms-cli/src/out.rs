//! **`--out FILE` — the first mode-aware code `ms` has ever had.**
//!
//! Measured before P2: `git grep -n 'fs::write\|OpenOptions\|set_permissions\|0o600\|0o077\|0o044\|st_mode'`
//! scoped to `crates/` returned **zero hits**, and `ms encode > backup.txt` under
//! the default umask 022 creates **0644** holding an `ms1` that decodes to the
//! seed. `--out` is the answer, and it is deliberately the ONLY place a mode is
//! decided: P2 builds no stdout mode gate at all (§6, first bullet; F-281 carries
//! whether `ms` should ever have one, as an operator ruling).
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
    if same_file(Endpoint::Path(path), &[Endpoint::Stdout]).is_some() {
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

/// Does `--out` name standard output as a stream: a stream by [`classify`] whose device and inode
/// are those of fd 1? io-lib 0.1.3 `same_file` is `None` for such a name, so this is the test.
pub(crate) fn names_stdout_stream(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if classify(path) != Exists::Stream {
            return false;
        }
        match (std::fs::metadata(path), crate::sink::stdout_identity()) {
            (Ok(md), Some(id)) => (md.dev(), md.ino()) == id,
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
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
    refuse_same_file(Some(path), in_path)?;
    if reads_stdin {
        refuse_stdin_alias(path)?;
    }
    refuse_existing_unless_replace(path, verb, replace)
}

/// D6 for standard input: `--out` is never the file the verb reads from stdin.
fn refuse_stdin_alias(path: &Path) -> Result<()> {
    use mnemonic_io_lib::write::{same_file, Endpoint};
    if same_file(Endpoint::Path(path), &[Endpoint::Stdin]).is_some() {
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
        {
            use std::os::unix::fs::MetadataExt;
            if let (Ok(h), Ok(n)) = (f.metadata(), std::fs::symlink_metadata(path)) {
                if (h.dev(), h.ino()) == (n.dev(), n.ino()) {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        return Err(write_failure(path, &e, &Before::Absent));
    }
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
/// `--in -` is stdin and is never compared. Called before anything is read.
pub(crate) fn refuse_same_file(out: Option<&Path>, in_path: Option<&Path>) -> Result<()> {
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
    // A stream (a FIFO, `/dev/null`, a standard-stream alias) is written into, never replaced.
    let replaced = classify(path) == Exists::Present && matches!(before, Before::Regular(_));
    mnemonic_io_lib::write::write_private(path, body.as_bytes())
        .map_err(|e| write_failure(path, &e, &before))?;
    if replaced {
        replaced_notice(path);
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
