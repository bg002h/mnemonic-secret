//! F-687 — **the one rule for the value of `--passphrase`.** Semantics are
//! identical to mnemonic-toolkit's `passphrase_input` (the rule is shared
//! across the constellation; the vectors in `vectors/passphrase_channels.json`
//! pin it):
//!
//! | value                    | the passphrase is                             | stderr note |
//! |--------------------------|-----------------------------------------------|-------------|
//! | absent                   | the empty string (BIP-39 default)             | none        |
//! | `--passphrase-stdin`     | stdin, minus ONE trailing `\n` / `\r\n`       | none        |
//! | `-`                      | stdin, byte-identical to `--passphrase-stdin` | none        |
//! | `@env:VAR`               | `$VAR` minus ONE trailing `\n` / `\r\n` (the stdin rule); unset → error naming `VAR`; invalid name → error; set-but-empty → the empty passphrase | none |
//! | anything else            | that literal string, verbatim                 | one line    |
//!
//! Before F-687, `ms derive --passphrase -` derived with the one-character
//! passphrase `-` at exit 0, even with the real passphrase piped on stdin
//! (measured: fingerprint `66d564d1` instead of `b4e3f5ed` for "abandon ×11
//! about" + `TREZOR`), and `--passphrase @env:VAR` was refused by the argv
//! guard as material or, under `--allow-argv-secret`, taken literally.
//!
//! **A literal `-` passphrase is no longer expressible on argv**, nor one that
//! begins `@env:`. Both remain reachable through stdin or `@env:VAR`.

use zeroize::Zeroizing;

use crate::error::{CliError, Result};

/// Where the value of `--passphrase` comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PassphraseSource {
    /// Neither `--passphrase` nor `--passphrase-stdin`.
    Absent,
    /// `--passphrase-stdin`, or `--passphrase -`.
    Stdin,
    /// `--passphrase @env:VAR`.
    Env,
    /// Any other `--passphrase` value: the passphrase itself, on argv.
    Argv,
}

/// The whole-value environment sentinel. `prefix@env:VAR` is a literal.
pub(crate) const ENV_PREFIX: &str = "@env:";

/// Is this `--passphrase` VALUE (exactly as clap sees it) a private channel —
/// `-` (stdin) or `@env:VAR` — rather than the passphrase itself? The argv
/// guard and [`source`] both call THIS, so they cannot disagree about a
/// padded `" -"` (F-687 fold 1, review M2). Exact match: `" -"` is a literal.
pub(crate) fn is_channel_value(raw: &str) -> bool {
    raw == "-" || raw.starts_with(ENV_PREFIX)
}

/// Is this input PATH really stdin? `/dev/stdin`, `/dev/fd/0` and
/// `/proc/self/fd/0` by name, and on Unix anything that is the same file as
/// fd 0 (device + inode, fd 0 identified by `fstat` on fd 0 itself —
/// F-687e). Such a path reads the SAME stream as a stdin
/// passphrase (review M1: `ms derive --in /dev/stdin --passphrase -` drained
/// stdin into the ms1 read and derived with the EMPTY passphrase at exit 0).
/// Byte-identical rule to mnemonic-toolkit's `passphrase_input::path_is_stdin`.
pub(crate) fn path_is_stdin(path: &std::path::Path) -> bool {
    if matches!(
        path.to_str(),
        Some("/dev/stdin" | "/dev/fd/0" | "/proc/self/fd/0")
    ) {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // F-687e: identify fd 0 by fstat-ing fd 0 ITSELF (a dup of it), never
        // by stat-ing "/dev/stdin". On macOS `/dev/stdin` is a symlink into
        // the fdesc filesystem, and stat of that node does not report the
        // dev/ino of the file fd 0 is open on, so a `< seed.txt` redirect was
        // not recognised and `--secret-file seed.txt --passphrase -` derived a
        // wallet from the file's bytes as the passphrase (CI run 36188069667,
        // macos-latest). Linux's /proc-backed /dev/stdin hid it.
        use std::os::fd::AsFd;
        let fd0 = std::io::stdin()
            .as_fd()
            .try_clone_to_owned()
            .ok()
            .map(std::fs::File::from);
        if let (Ok(a), Some(Ok(b))) = (std::fs::metadata(path), fd0.map(|f| f.metadata())) {
            return a.dev() == b.dev() && a.ino() == b.ino();
        }
    }
    false
}

/// Classify. Pure.
///
/// `admitted` is what `--allow-argv-secret` took off argv for `--passphrase`:
/// the argv guard substitutes the VALUE with `-` and keeps the material on a
/// side channel, so with `admitted` present the `-` seen here is a
/// placeholder — the source is argv, not stdin.
pub(crate) fn source(
    value: Option<&str>,
    stdin_flag: bool,
    admitted: Option<&str>,
) -> PassphraseSource {
    if stdin_flag {
        return PassphraseSource::Stdin;
    }
    if admitted.is_some() {
        return PassphraseSource::Argv;
    }
    match value {
        None => PassphraseSource::Absent,
        Some(v) if !is_channel_value(v) => PassphraseSource::Argv,
        Some("-") => PassphraseSource::Stdin,
        Some(_) => PassphraseSource::Env,
    }
}

/// Does the passphrase consume stdin? The single-stdin guard asks THIS.
pub(crate) fn reads_stdin(value: Option<&str>, stdin_flag: bool, admitted: Option<&str>) -> bool {
    source(value, stdin_flag, admitted) == PassphraseSource::Stdin
}

/// The note printed once for a literal argv passphrase. Never carries the
/// value. Byte-identical to mnemonic-toolkit's `passphrase_input::ARGV_NOTE`.
pub(crate) const ARGV_NOTE: &str = "warning: secret material on argv (--passphrase) \u{2014} \
read it privately with --passphrase - or --passphrase-stdin (stdin), \
or --passphrase @env:VAR (environment variable)";

/// Emit [`ARGV_NOTE`] iff the passphrase is literal on argv.
pub(crate) fn emit_argv_note<W: std::io::Write>(
    value: Option<&str>,
    stdin_flag: bool,
    admitted: Option<&str>,
    stderr: &mut W,
) {
    if source(value, stdin_flag, admitted) == PassphraseSource::Argv {
        let _ = writeln!(stderr, "{ARGV_NOTE}");
    }
}

/// F-687b ruling 2: the one line printed when a PRIVATE channel yields an
/// EMPTY passphrase. `origin` is `stdin` or `environment variable VAR`.
/// Byte-identical to mnemonic-toolkit's `passphrase_input::empty_warning`.
pub(crate) fn empty_warning(origin: &str) -> String {
    format!("warning: --passphrase from {origin} is empty; proceeding with the EMPTY passphrase")
}

fn warn_if_empty(origin: &str, value: &str) {
    if value.is_empty() {
        eprintln!("{}", empty_warning(origin));
    }
}

/// The terminal prompt (ruling 3). Same text as mnemonic-toolkit.
pub(crate) const PROMPT: &str = "Enter passphrase: ";

/// Is the PROCESS stdin a terminal? Never in unit tests.
pub(crate) fn stdin_is_terminal() -> bool {
    use std::io::IsTerminal;
    !cfg!(test) && std::io::stdin().is_terminal()
}

/// Echo off on fd 0 for the life of the guard (Unix). `ECHONL` keeps the
/// Enter visible, so the cursor moves on without showing the secret. The
/// saved mode is restored on drop (including on an error return) AND, while
/// the guard is live, by a handler for SIGINT/SIGTERM/SIGHUP/SIGQUIT that
/// restores the mode, resets the signal to its default and re-raises it, so
/// Ctrl-C at the prompt exits with the conventional signal status and a
/// working terminal. A signal the process inherited as IGNORED stays ignored.
pub(crate) struct EchoOff {
    #[cfg(unix)]
    fd: libc::c_int,
    #[cfg(unix)]
    saved: Option<libc::termios>,
    #[cfg(unix)]
    old_actions: Option<[libc::sigaction; 4]>,
}

#[cfg(unix)]
mod echo_signal {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    /// The mode to restore from the handler. Written BEFORE `ACTIVE` is set
    /// and read only while it is set.
    static mut SAVED: std::mem::MaybeUninit<libc::termios> = std::mem::MaybeUninit::uninit();
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    /// The fd whose mode to restore from the handler; written with SAVED.
    static FD: AtomicI32 = AtomicI32::new(0);
    pub(super) const SIGNALS: [libc::c_int; 4] =
        [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

    /// Async-signal-safe: tcsetattr, signal and raise only.
    extern "C" fn restore_and_reraise(sig: libc::c_int) {
        if ACTIVE.swap(false, Ordering::SeqCst) {
            // SAFETY: SAVED was fully written before ACTIVE was set.
            unsafe {
                libc::tcsetattr(
                    FD.load(Ordering::SeqCst),
                    libc::TCSANOW,
                    (*std::ptr::addr_of!(SAVED)).as_ptr(),
                );
            }
        }
        // SAFETY: default disposition, then deliver the same signal again.
        unsafe {
            libc::signal(sig, libc::SIG_DFL);
            libc::raise(sig);
        }
    }

    /// Is a prompt's mode, with its handlers, in force?
    pub(super) fn armed() -> bool {
        ACTIVE.load(Ordering::SeqCst)
    }

    /// Install the handlers; returns the previous actions.
    ///
    /// # Safety
    /// Single-threaded use around one prompt at a time.
    pub(super) unsafe fn arm(fd: libc::c_int, saved: &libc::termios) -> [libc::sigaction; 4] {
        (*std::ptr::addr_of_mut!(SAVED)).write(*saved);
        FD.store(fd, Ordering::SeqCst);
        ACTIVE.store(true, Ordering::SeqCst);
        let mut old: [libc::sigaction; 4] = std::mem::zeroed();
        for (i, s) in SIGNALS.iter().enumerate() {
            libc::sigaction(*s, std::ptr::null(), &mut old[i]);
            if old[i].sa_sigaction == libc::SIG_IGN {
                continue;
            }
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = restore_and_reraise as extern "C" fn(libc::c_int) as usize;
            libc::sigemptyset(&mut sa.sa_mask);
            libc::sigaction(*s, &sa, std::ptr::null_mut());
        }
        old
    }

    /// Put the previous actions back.
    ///
    /// # Safety
    /// `old` is what [`arm`] returned.
    pub(super) unsafe fn disarm(old: &[libc::sigaction; 4]) {
        ACTIVE.store(false, Ordering::SeqCst);
        for (i, s) in SIGNALS.iter().enumerate() {
            libc::sigaction(*s, &old[i], std::ptr::null_mut());
        }
    }
}

impl EchoOff {
    /// `(guard, echo_disabled)`.
    pub(crate) fn new() -> (Self, bool) {
        Self::new_on(0)
    }

    /// As [`EchoOff::new`] on terminal fd `fd`, which must stay open for the
    /// guard's life (an `--in /dev/tty` read holds its own handle).
    pub(crate) fn new_on(fd: i32) -> (Self, bool) {
        #[cfg(not(unix))]
        let _ = fd;
        #[cfg(unix)]
        {
            // SAFETY: tcgetattr/tcsetattr on `fd` with a zeroed, then
            // kernel-filled, termios; the handlers are armed before echo goes
            // off, so no window exists with echo off and no handler.
            unsafe {
                let mut t: libc::termios = std::mem::zeroed();
                if libc::tcgetattr(fd, &mut t) == 0 {
                    let saved = t;
                    let old = echo_signal::arm(fd, &saved);
                    t.c_lflag &= !libc::ECHO;
                    t.c_lflag |= libc::ECHONL;
                    if libc::tcsetattr(fd, libc::TCSANOW, &t) == 0 {
                        return (
                            Self {
                                fd,
                                saved: Some(saved),
                                old_actions: Some(old),
                            },
                            true,
                        );
                    }
                    echo_signal::disarm(&old);
                }
            }
            (
                Self {
                    fd,
                    saved: None,
                    old_actions: None,
                },
                false,
            )
        }
        #[cfg(not(unix))]
        {
            (Self {}, false)
        }
    }
}

/// hashlock-echo-bool-ignored: the line printed, before the read, when a
/// terminal's echo cannot be turned off (the sibling mr-cli prints the same
/// shape, mr noecho.rs SHOWN). The read goes on with the echo on.
pub(crate) const ECHO_SHOWN_WARNING: &str =
    "warning: the terminal's echo cannot be turned off here: what you type will be shown as it is typed";

/// Echo off on terminal `fd` for a passphrase read (`parse::read_stdin`; no seed read turns echo off,
/// FIX_seed_visible D1). When the terminal refuses, [`ECHO_SHOWN_WARNING`] goes to `err` and the read
/// proceeds visible. The only way a read site turns echo off: no caller sees the `bool`.
pub(crate) fn echo_off_or_warn(fd: i32, err: &mut impl std::io::Write) -> EchoOff {
    let (guard, off) = EchoOff::new_on(fd);
    if !off {
        // A closed stderr loses only the warning.
        let _ = writeln!(err, "{ECHO_SHOWN_WARNING}");
    }
    guard
}

impl Drop for EchoOff {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            if let Some(t) = self.saved.take() {
                // SAFETY: restores the attributes read in `new`. Restore
                // FIRST, then disarm: a signal in between restores again.
                unsafe {
                    libc::tcsetattr(self.fd, libc::TCSANOW, &t);
                }
            }
            if let Some(old) = self.old_actions.take() {
                // SAFETY: `old` came from `arm`.
                unsafe { echo_signal::disarm(&old) };
            }
        }
    }
}

/// F-687c (operator ruling 2026-09-25: "Yes to the paste question but print
/// what was dropped on stderr"). On the TERMINAL path only, after the
/// prompted line is read and, at a prompt with the echo off, while its mode
/// and signal handlers are still in force: read whatever input is already
/// pending, so a multi-line paste or type-ahead is not left for the shell to
/// run (and record in its history), and flush the input queue. What was read is
/// returned; empty when nothing was pending.
///
/// The queue is read in non-canonical mode (`VMIN = 0`, `VTIME = 1`: each
/// read waits at most 0.1 s), so a partial last line and input still arriving
/// from a paste are both caught, and the read ends 0.1 s after input stops.
/// `ISIG` stays on, so Ctrl-C during the drain is handled by the prompt's
/// handler, which restores the ORIGINAL mode; where the prompt armed none (a
/// phrase read with the echo on), the drain arms it for itself. The prompt's
/// mode is restored before returning; `EchoOff`'s drop then restores the original.
#[cfg(unix)]
pub(crate) fn drain_pending_input() -> Zeroizing<Vec<u8>> {
    let mut got: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::new());
    // SAFETY: tcgetattr/tcsetattr/read/tcflush on fd 0 with buffers we own.
    unsafe {
        let mut prompt_mode: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(0, &mut prompt_mode) != 0 {
            return got;
        }
        let mut raw = prompt_mode;
        raw.c_lflag &= !libc::ICANON;
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 1;
        let own = (!echo_signal::armed()).then(|| echo_signal::arm(0, &prompt_mode));
        if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
            if let Some(old) = &own {
                echo_signal::disarm(old);
            }
            return got;
        }
        let mut chunk = [0u8; 256];
        loop {
            let n = libc::read(0, chunk.as_mut_ptr().cast(), chunk.len());
            if n > 0 {
                got.extend_from_slice(&chunk[..n as usize]);
                if got.len() < 1 << 20 {
                    continue;
                }
            } else if n < 0
                && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
            {
                continue;
            }
            break;
        }
        // Belt and braces: nothing is left for the shell.
        libc::tcflush(0, libc::TCIFLUSH);
        chunk.iter_mut().for_each(|b| *b = 0);
        libc::tcsetattr(0, libc::TCSANOW, &prompt_mode);
        if let Some(old) = &own {
            echo_signal::disarm(old);
        }
    }
    got
}

#[cfg(not(unix))]
pub(crate) fn drain_pending_input() -> Zeroizing<Vec<u8>> {
    Zeroizing::new(Vec::new())
}

/// How many lines `got` holds; a last one without its line end counts.
pub(crate) fn line_count(got: &[u8]) -> usize {
    let body = got.strip_suffix(b"\n").unwrap_or(got);
    body.split(|&b| b == b'\n').count()
}

/// F-687d, as changed by pp-s2-4 (architect-secret-mn-decisions-1124 T6): the
/// one-line note for input discarded after a terminal prompt. It states how
/// many lines were discarded and shows none of their text: not a masked
/// head, not a word or character count. Pinned by `drain_preview.json` (the same
/// golden mnemonic-toolkit carries).
pub(crate) fn drain_note(noun: &str, got: &[u8]) -> String {
    let n = line_count(got);
    // FIX_seed_visible D7: an ms1 is read visibly (Q-tk1), so its note does not say "not shown".
    let shown = if noun == "ms1" { "" } else { "; not shown" };
    format!("note: discarded {n} line(s) typed after the {noun} (not run, not used{shown})\n")
}

/// Read the passphrase from stdin under the one byte rule. On a terminal:
/// prompt on stderr, echo off where possible, read ONE line. Otherwise read
/// to EOF, no prompt. Warns once if the result is empty.
pub(crate) fn read_stdin_passphrase() -> Result<crate::parse::LockedInput> {
    use std::io::{Read, Write};
    let mut s: Zeroizing<String> = if stdin_is_terminal() {
        let (_echo, hidden) = EchoOff::new();
        let mut e = std::io::stderr();
        let _ = write!(
            e,
            "{PROMPT}{}",
            if hidden {
                ""
            } else {
                "(input will be visible) "
            }
        );
        let _ = e.flush();
        let mut bytes: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::new());
        let mut b = [0u8; 1];
        let mut stdin = std::io::stdin().lock();
        loop {
            match stdin.read(&mut b) {
                Ok(0) => break,
                Ok(_) => {
                    bytes.push(b[0]);
                    if b[0] == b'\n' {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(CliError::Io(format!("failed to read stdin: {e}"))),
            }
        }
        if bytes.last() != Some(&b'\n') {
            // Ctrl-D at the prompt: move off the prompt line (review N1).
            let _ = writeln!(e);
        }
        drop(stdin);
        // F-687d / pp-s2-4: the line count only, none of the text.
        let more = drain_pending_input();
        if !more.is_empty() {
            let _ = write!(std::io::stderr(), "{}", drain_note("passphrase", &more));
        }
        Zeroizing::new(
            String::from_utf8(bytes.to_vec())
                .map_err(|_| CliError::BadInput("--passphrase: stdin is not valid UTF-8".into()))?,
        )
    } else {
        // `read_stdin` already stripped the one trailing line ending.
        let input = crate::parse::read_stdin()?;
        warn_if_empty("stdin", &input);
        return Ok(input);
    };
    strip_one_newline(&mut s);
    warn_if_empty("stdin", &s);
    Ok(crate::parse::LockedInput::new(s))
}

/// POSIX env-var name as the toolkit accepts it: `[A-Z_][A-Z0-9_]*`.
fn is_valid_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_uppercase() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// The refusal for a name that fails `is_valid_env_name`. Deep read 2026-12-25: it names the rule
/// and never the name, which may be a passphrase typed after `@env:` by mistake.
const BAD_ENV_NAME: &str = "--passphrase: invalid env-var name after @env: (it must be capitals, \
     digits and `_`, not beginning with a digit; it is not repeated here)";

/// The `--passphrase` checks judged from the command line alone (R2: 64
/// before any input is read): one passphrase source, and an `@env:` NAME of
/// the accepted form.
pub(crate) fn check_usage(
    value: Option<&str>,
    stdin_flag: bool,
    admitted: Option<&str>,
) -> Result<()> {
    if stdin_flag && value.is_some() {
        return Err(CliError::Usage(
            "--passphrase and --passphrase-stdin cannot both be given (one passphrase, one stdin)"
                .into(),
        ));
    }
    if source(value, stdin_flag, admitted) == PassphraseSource::Env {
        let var = value.unwrap_or("").strip_prefix(ENV_PREFIX).unwrap_or("");
        if !is_valid_env_name(var) {
            return Err(CliError::Usage(BAD_ENV_NAME.into()));
        }
    }
    Ok(())
}

/// Resolve `--passphrase @env:VAR`. Unset is an ERROR naming `VAR`: treating
/// it as the empty passphrase would silently derive a different wallet.
fn resolve_env(value: &str) -> Result<Zeroizing<String>> {
    let var = value.strip_prefix(ENV_PREFIX).unwrap_or(value);
    if !is_valid_env_name(var) {
        // Judged from the command line alone: a usage error (64).
        return Err(CliError::Usage(BAD_ENV_NAME.into()));
    }
    let mut v = std::env::var(var)
        .map(Zeroizing::new)
        .map_err(|e| match e {
            // F-687 fold 1 (review N1): set-but-not-UTF-8 is not "not set". The
            // value is a malformed input (2); an unset variable is something the
            // environment lacks (32, the exit-code spec's `@env:NAME` row).
            std::env::VarError::NotUnicode(_) => CliError::BadInput(format!(
                "--passphrase: env-var {var} referenced by sentinel is set but not valid UTF-8"
            )),
            std::env::VarError::NotPresent => CliError::Io(format!(
                "--passphrase: env-var {var} referenced by sentinel is not set"
            )),
        })?;
    strip_one_newline(&mut v);
    warn_if_empty(&format!("environment variable {var}"), &v);
    Ok(v)
}

/// Remove exactly ONE trailing `\n` (and a `\r` before it), nothing else —
/// the byte rule `read_stdin_passphrase` has always applied, now shared by
/// `@env:VAR` so the three private forms agree on the bytes.
pub(crate) fn strip_one_newline(s: &mut String) {
    if s.ends_with('\n') {
        s.pop();
        if s.ends_with('\r') {
            s.pop();
        }
    }
}

/// Resolve to the passphrase; absent = the empty passphrase. `admitted` as in
/// [`source`].
pub(crate) fn resolve_or_empty(
    value: Option<&str>,
    stdin_flag: bool,
    admitted: Option<&str>,
) -> Result<crate::parse::LockedInput> {
    use crate::parse::LockedInput;
    check_usage(value, stdin_flag, admitted)?;
    let (pp, origin) = match source(value, stdin_flag, admitted) {
        PassphraseSource::Absent => return Ok(LockedInput::new(Zeroizing::new(String::new()))),
        PassphraseSource::Stdin => (read_stdin_passphrase()?, "stdin".to_string()),
        PassphraseSource::Env => {
            let v = value.unwrap_or("");
            let var = v.strip_prefix(ENV_PREFIX).unwrap_or(v);
            (
                LockedInput::new(resolve_env(v)?),
                format!("environment variable {var}"),
            )
        }
        PassphraseSource::Argv => {
            let v = admitted.or(value).unwrap_or("");
            // Its own line: the shared vectors keep `empty_warning` for the private channels.
            if v.is_empty() {
                eprintln!(
                    "warning: the passphrase on the command line is empty; proceeding with the \
                     EMPTY passphrase"
                );
            }
            (
                LockedInput::new(Zeroizing::new(v.to_string())),
                "argv".to_string(),
            )
        }
    };
    if has_control_char(&pp) {
        eprintln!("{}", control_char_warning(&origin));
    }
    Ok(pp)
}

/// A passphrase with a space, tab or byte-order mark at an end (J4 of the
/// constellation spec): easy to type by accident, and it changes the wallet.
/// `ms derive` refuses it (exit 8) unless `--passphrase-exact`. Same edge
/// characters and same sentences as mnemonic-toolkit's `refuse_edge_space`.
/// Call it only after [`resolve_or_empty`] accepted the same three arguments.
pub(crate) fn refuse_edge_space(
    pass: &str,
    value: Option<&str>,
    stdin_flag: bool,
    admitted: Option<&str>,
) -> Result<()> {
    // Trailing line ends are not edge characters, and may hide one.
    let mut line = pass;
    while let Some(s) = line.strip_suffix('\n') {
        line = s.strip_suffix('\r').unwrap_or(s);
    }
    let kept = line.trim_matches(|c| {
        matches!(
            c,
            '\t' | ' ' | '\u{a0}' | '\u{2000}'
                ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    });
    if kept.len() == line.len() {
        return Ok(());
    }
    let from = match source(value, stdin_flag, admitted) {
        PassphraseSource::Stdin if stdin_is_terminal() => "the prompt".to_string(),
        PassphraseSource::Stdin => "stdin".to_string(),
        PassphraseSource::Env => {
            let v = value.unwrap_or("");
            let var = v.strip_prefix(ENV_PREFIX).unwrap_or(v);
            format!("environment variable {var}")
        }
        _ => "the command line".to_string(),
    };
    Err(CliError::Refused(if kept.is_empty() {
        let remedy = if from == "the prompt" {
            "answer with an empty line"
        } else if stdin_flag {
            "leave out --passphrase-stdin"
        } else {
            "leave out --passphrase"
        };
        format!(
            "the passphrase from {from} held only spaces, tabs or a byte-order mark. To use them as the passphrase, give --passphrase-exact; for no passphrase, {remedy}."
        )
    } else {
        format!(
            "the passphrase from {from} begins or ends with spaces, tabs or a byte-order mark, so it was not used. Remove them; or, if they are part of the passphrase, give --passphrase-exact, here and every time this passphrase is read."
        )
    }))
}

/// Bug hunt 2026-11-25 ms#3: does the resolved passphrase still hold a line
/// break or another control character (after the strip-one-newline rule)?
fn has_control_char(s: &str) -> bool {
    s.chars().any(char::is_control)
}

/// The one line printed when the resolved passphrase holds a control
/// character. The value is used exactly as read -- changing it would change
/// the wallet -- and is never echoed.
pub(crate) fn control_char_warning(origin: &str) -> String {
    format!(
        "warning: --passphrase from {origin} contains a line break or other control character \
         (after removing one trailing newline); it is used exactly as read, and most wallets \
         cannot type it -- check for an extra blank line or a second line"
    )
}

#[cfg(all(test, unix))]
mod echo_warn_tests {
    use super::*;

    /// A pipe is not a terminal, so tcgetattr fails on it: the real
    /// echo-off path reports "not disabled" and the warning is printed.
    #[test]
    fn echo_off_or_warn_warns_when_echo_stays_on() {
        let mut fds = [0i32; 2];
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
        let mut err: Vec<u8> = Vec::new();
        let g = echo_off_or_warn(fds[0], &mut err);
        drop(g);
        unsafe {
            libc::close(fds[0]);
            libc::close(fds[1]);
        }
        assert_eq!(
            String::from_utf8(err).unwrap(),
            format!("{ECHO_SHOWN_WARNING}\n")
        );
    }

    #[test]
    fn echo_shown_warning_text() {
        assert_eq!(
            ECHO_SHOWN_WARNING,
            "warning: the terminal's echo cannot be turned off here: what you type will be shown as it is typed"
        );
    }
}

#[cfg(test)]
mod tests {
    /// cc1205 ms#2 (cc1205-ms2-drain-note-echoes-words): the note carries the
    /// line count and none of the discarded text (pp-s2-4).
    #[test]
    fn cc1205_ms2_drain_note_echoes_words_shows_the_count_only() {
        let note = super::drain_note("passphrase", b"zxqvsentinelwordone\nabandon\nability\n");
        assert_eq!(
            note,
            "note: discarded 3 line(s) typed after the passphrase (not run, not used; not shown)\n"
        );
    }

    /// F-687d: the masked drain note, against the golden file that
    /// mnemonic-toolkit and mnemonic-secret carry byte-identically.
    #[test]
    fn drain_note_matches_the_shared_golden() {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../vectors/drain_preview.json")).unwrap();
        let cases = v["cases"].as_array().unwrap();
        assert!(cases.len() >= 15, "golden lost cases");
        for c in cases {
            let got = super::drain_note(
                c["noun"].as_str().unwrap(),
                c["input"].as_str().unwrap().as_bytes(),
            );
            assert_eq!(got, c["note"].as_str().unwrap(), "{}", c["why"]);
        }
    }

    use super::*;

    #[test]
    fn classification() {
        assert_eq!(source(None, false, None), PassphraseSource::Absent);
        assert_eq!(source(None, true, None), PassphraseSource::Stdin);
        assert_eq!(source(Some("-"), false, None), PassphraseSource::Stdin);
        assert_eq!(source(Some("@env:PP"), false, None), PassphraseSource::Env);
        assert_eq!(source(Some("TREZOR"), false, None), PassphraseSource::Argv);
        assert_eq!(source(Some(""), false, None), PassphraseSource::Argv);
        assert_eq!(
            source(Some("x@env:PP"), false, None),
            PassphraseSource::Argv
        );
        assert_eq!(source(Some(" -"), false, None), PassphraseSource::Argv);
        // The override's placeholder `-` is NOT stdin.
        assert_eq!(
            source(Some("-"), false, Some("TREZOR")),
            PassphraseSource::Argv
        );
        assert!(!reads_stdin(Some("-"), false, Some("TREZOR")));
    }

    #[test]
    fn env_rules() {
        std::env::set_var("MS_F687_UNIT_SET", "TREZOR");
        assert_eq!(
            resolve_env("@env:MS_F687_UNIT_SET").unwrap().as_str(),
            "TREZOR"
        );
        std::env::set_var("MS_F687_UNIT_EMPTY", "");
        assert_eq!(resolve_env("@env:MS_F687_UNIT_EMPTY").unwrap().as_str(), "");
        let e = resolve_env("@env:MS_F687_UNIT_NEVER_SET").unwrap_err();
        assert!(format!("{e}").contains("MS_F687_UNIT_NEVER_SET"), "{e}");
        for (val, want) in [
            ("TREZOR\n", "TREZOR"),
            ("TREZOR\r\n", "TREZOR"),
            ("TREZOR\n\n", "TREZOR\n"),
            ("TRE\nZOR", "TRE\nZOR"),
            (" TREZOR ", " TREZOR "),
        ] {
            std::env::set_var("MS_F687_UNIT_NL", val);
            assert_eq!(
                resolve_env("@env:MS_F687_UNIT_NL").unwrap().as_str(),
                want,
                "{val:?}"
            );
        }
        assert!(resolve_env("@env:lower").is_err());
        assert!(resolve_env("@env:").is_err());
    }

    #[test]
    fn only_a_literal_gets_the_note() {
        for (v, flag, noted) in [
            (Some("TREZOR"), false, true),
            (Some(""), false, true),
            (Some("-"), false, false),
            (Some("@env:PP"), false, false),
            (None, true, false),
            (None, false, false),
        ] {
            let mut e = Vec::new();
            emit_argv_note(v, flag, None, &mut e);
            assert_eq!(
                e.iter().filter(|b| **b == b'\n').count(),
                usize::from(noted)
            );
        }
        let mut e = Vec::new();
        emit_argv_note(Some("-"), false, Some("TREZOR"), &mut e);
        assert_eq!(
            e.iter().filter(|b| **b == b'\n').count(),
            1,
            "admitted literal is noted"
        );
        assert!(!String::from_utf8(e).unwrap().contains("TREZOR"));
    }

    #[test]
    fn admitted_literal_wins_over_the_placeholder_dash() {
        assert_eq!(
            resolve_or_empty(Some("-"), false, Some("TREZOR"))
                .unwrap()
                .as_str(),
            "TREZOR"
        );
        assert!(resolve_or_empty(Some("-"), true, None).is_err());
    }
}
