//! Input-source resolution: arg | stdin (with strip-whitespace).
//!
//! Realizes SPEC §3.2. Stdin reader strips ALL whitespace before parsing,
//! handling three workflows with one mechanism: pipe round-trip,
//! engraver-typed-back chunked form, and terminal copy-paste artifacts.

use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;

use zeroize::{Zeroize, Zeroizing};

use crate::error::{CliError, Result};

/// Storage a [`LockedInput`] can scrub in place without freeing it.
pub(crate) trait InputStorage: Zeroize {
    fn scrub_in_place(&mut self);
}

impl InputStorage for String {
    fn scrub_in_place(&mut self) {
        #[cfg(test)]
        LOCKED_KB_AT_SCRUB.store(vm_lck_kb(), std::sync::atomic::Ordering::SeqCst);
        self.zeroize();
    }
}

impl InputStorage for Vec<String> {
    fn scrub_in_place(&mut self) {
        #[cfg(test)]
        LOCKED_KB_AT_SCRUB.store(vm_lck_kb(), std::sync::atomic::Ordering::SeqCst);
        // `Vec::zeroize` would free the inner `String` buffers before they are unlocked.
        for item in self.iter_mut() {
            item.zeroize();
        }
    }
}

/// The kernel's `VmLck` (kB) of this process, or 0 where `/proc/self/status` is absent.
#[cfg(test)]
pub(crate) fn vm_lck_kb() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|l| l.strip_prefix("VmLck:"))
                .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
        })
        .unwrap_or(0)
}

/// Test seam (spec 1.6, T31): `VmLck` in kB at the moment a `LockedInput` scrubs its value.
#[cfg(test)]
pub(crate) static LOCKED_KB_AT_SCRUB: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(usize::MAX);

/// A secret input buffer that owns its page locks (spec 1.6). Never expose mutable storage: the heap
/// address must stay stable until `Drop` scrubs the contents, then the `pins` field munlocks, then
/// the storage is freed.
pub(crate) struct LockedInput<T: InputStorage = String> {
    pins: Vec<crate::mlock::PinnedPageRange>,
    value: Zeroizing<T>,
}

impl LockedInput {
    /// Pin the allocation `value` already owns (no copy), best effort.
    pub(crate) fn new(value: Zeroizing<String>) -> Self {
        let pin = crate::mlock::pin_pages_for(value.as_bytes());
        Self {
            pins: vec![pin],
            value,
        }
    }
}

impl LockedInput<Vec<String>> {
    pub(crate) fn shares() -> Self {
        Self {
            pins: Vec::new(),
            value: Zeroizing::new(Vec::new()),
        }
    }

    /// Pin the share's allocation, then keep it.
    pub(crate) fn push_share(&mut self, share: String) {
        self.pins
            .push(crate::mlock::pin_pages_for(share.as_bytes()));
        self.value.push(share);
    }
}

impl<T: InputStorage> std::ops::Deref for LockedInput<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: InputStorage> Drop for LockedInput<T> {
    fn drop(&mut self) {
        // Scrub first; the `pins` field then drops (munlock), then `value` is freed.
        self.value.scrub_in_place();
    }
}

/// **Where one verb's material comes from.**
///
/// P2 gives `ms` a second private channel. Before it, every intake helper took
/// a bare `Option<&str>` and treated `None` / `Some("-")` as stdin, so there was
/// exactly one place material could arrive from privately. `--in FILE` is a
/// second, and threading it as a struct rather than as a third positional
/// parameter is what keeps the two `Option`s from being swapped at a call site.
///
/// `in_path` and `arg` are mutually exclusive at every call site. clap catches
/// the collision first on every verb that declares the two in one group (or with
/// `conflicts_with`); the runtime refusal below is the backstop, because a
/// channel that silently WINS over another is how an operator engraves the
/// wrong card.
#[derive(Copy, Clone, Debug)]
pub struct Source<'a> {
    arg: Option<&'a str>,
    in_path: Option<&'a Path>,
    /// Which of the fourteen secret channels this is, for the override's side
    /// channel. `""` means "not a channel the override can admit".
    channel: &'a str,
    /// The subcommand, for the §6j J4 joined-lines line.
    verb: &'a str,
}

/// What a single-record read holds, for the §6j J3 hint and the J4 joined-lines line.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Thing {
    Ms1,
    Phrase,
    Hex,
}

impl Thing {
    fn word(self) -> &'static str {
        match self {
            Thing::Ms1 => "ms1 string",
            Thing::Phrase => "phrase",
            Thing::Hex => "hex string",
        }
    }
}

/// Mirror encode and split's input choice, including argv values masked as a dash.
pub(crate) fn seed_reads_stdin(
    phrase: Option<&str>,
    hex: Option<&str>,
    path: Option<&Path>,
) -> bool {
    match hex {
        Some(h) => Source::new(Some(h), None).on("--hex").reads_stdin(),
        None => Source::new(phrase, path).on("--phrase").reads_stdin(),
    }
}

impl<'a> Source<'a> {
    /// `arg` is the verb's own argv channel (`None` when omitted, `Some("-")`
    /// for explicit stdin, `Some(v)` for a value). `in_path` is `--in`.
    pub fn new(arg: Option<&'a str>, in_path: Option<&'a Path>) -> Self {
        // §6j J1: `--in -` is stdin. With no argument channel it becomes the
        // stdin form (the positional `-`), so `reads_stdin`, `empty` and
        // `read_raw` all treat it as such. With an argument channel the pair
        // is left as given, so the "cannot read from both" refusal still fires.
        let (arg, in_path) = match (arg, in_path) {
            (None, Some(p)) if p == Path::new("-") => (Some("-"), None),
            other => other,
        };
        Self {
            arg,
            in_path,
            channel: "",
            verb: "",
        }
    }

    /// Name the subcommand (`decode`, `encode`, ...), for the joined-lines line.
    pub fn verb(mut self, verb: &'a str) -> Self {
        self.verb = verb;
        self
    }

    /// Name the channel, so `--allow-argv-secret`-admitted material can be
    /// routed to it without ever being handed back to clap.
    pub fn on(mut self, channel: &'a str) -> Self {
        self.channel = channel;
        self
    }

    /// True iff this source will consume the process's stdin.
    ///
    /// **`--in` is what makes this interesting.** `ms verify --in card.txt
    /// --phrase -` used to be refused because the ms1 channel was `None` and
    /// `None` meant stdin; with `--in` supplied it does not, so the refusal
    /// stops firing and the round-trip check becomes performable privately for
    /// the first time.
    ///
    /// **An admitted value is not a stdin read (F-679).** `--allow-argv-secret`
    /// rewrites each admitted value to `-` before clap parses, so `self.arg`
    /// alone cannot tell the user's `-` from the placeholder. The side channel
    /// can: `read_raw` consults it before stdin, and so must this.
    pub fn reads_stdin(&self) -> bool {
        self.in_path.is_none()
            && is_stdin_arg(self.arg)
            && crate::argv_guard::admitted(self.channel).is_none()
    }

    /// The empty-input error (decision 3: exit 2), naming where it was read.
    fn empty(&self) -> CliError {
        let from = match (self.in_path, self.arg) {
            (Some(p), _) => crate::argv_guard::flag_path("--in", p),
            (None, Some(s)) if s != "-" && !self.channel.is_empty() => self.channel.to_string(),
            (None, Some(s)) if s != "-" => "the argument".to_string(),
            _ if crate::argv_guard::admitted(self.channel).is_some() => self.channel.to_string(),
            _ => "stdin".to_string(),
        };
        CliError::BadInput(format!("the input is empty ({from})"))
    }

    /// The raw bytes this source names, as a scrub-on-drop `String`, or the
    /// contention refusal.
    fn read_raw(&self, thing: Thing) -> Result<LockedInput> {
        match (self.in_path, self.arg) {
            (Some(p), Some(_)) => Err(CliError::Usage(format!(
                "cannot read from both {} and the argument channel \
                 (one input source per invocation)",
                crate::argv_guard::flag_path("--in", p)
            ))),
            (Some(p), None) => read_in_file(p),
            (None, Some(s)) if s != "-" => Ok(LockedInput::new(Zeroizing::new(s.to_string()))),
            // The override's side channel is consulted BEFORE stdin. `-` here
            // is a placeholder that satisfies clap's arity, not a real read --
            // which is why the gate runs the same invocation with stdin at
            // /dev/null: material that truly came from stdin cannot survive it.
            (None, _) => match crate::argv_guard::admitted(self.channel) {
                Some([first, ..]) => Ok(LockedInput::new(Zeroizing::new(first.clone()))),
                _ => {
                    // §6j J3 (D10): `--in FILE` is offered where it reads the same input from a file.
                    let in_alt = thing == Thing::Ms1
                        || (thing == Thing::Phrase && matches!(self.verb, "encode" | "split"));
                    let buf = read_record_stdin(&format!("the {}", thing.word()), in_alt)?;
                    // §6j J4 (D9): several lines on a single-record stdin are joined; say so.
                    let n = non_blank_lines(&buf);
                    if n >= 2 {
                        use std::io::Write;
                        let _ = writeln!(
                            io::stderr(),
                            "ms: stdin held {n} lines; {} reads one {} (its lines are joined)",
                            self.verb,
                            thing.word()
                        );
                    }
                    Ok(buf)
                }
            },
        }
    }
}

/// A read failure's class: bytes that are not UTF-8 are a malformed input (2);
/// anything else (missing, unreadable, a directory) is the system's (32).
fn read_error(msg: String, e: &io::Error) -> CliError {
    if e.kind() == io::ErrorKind::InvalidData {
        CliError::BadInput(msg)
    } else {
        CliError::Io(msg)
    }
}

/// Read `path` whole, naming it by its flag on failure (MSE-W2).
///
/// **It never falls back to stdin.** `--in -` is stdin, but `Source::new` turns it into the stdin form
/// before this function is reached (§6j J1); only a path gets here, so a mistyped `--in` path still fails
/// rather than reading a terminal or the previous stage of a pipeline.
pub(crate) fn read_in_file(path: &Path) -> Result<LockedInput> {
    let fail = |e: io::Error| {
        read_error(
            format!(
                "failed to read {}: {}",
                crate::argv_guard::flag_path("--in", path),
                e
            ),
            &e,
        )
    };
    let mut file = std::fs::File::open(path).map_err(fail)?;
    let mut buf: Zeroizing<String> = Zeroizing::new(String::new());
    file.read_to_string(&mut buf).map_err(fail)?;
    strip_bom(&mut buf);
    Ok(LockedInput::new(buf))
}

/// The shortest ms1 string (BIP-93's shortest code).
const MIN_MS1_LEN: usize = 48;

/// How many ms1 strings `s` (display separators already stripped) holds: the runs that begin `ms1`, in
/// either case, each long enough to be a string of its own. `1` is not in the data alphabet, so a sound
/// string holds one; and no card or share is long enough to hold two such runs, so a single damaged one
/// is never counted twice. It copies nothing: `s` is secret.
pub(crate) fn ms1_strings_in(s: &str) -> usize {
    let mut starts = s
        .as_bytes()
        .windows(3)
        .enumerate()
        .filter(|(_, w)| w.eq_ignore_ascii_case(b"ms1"))
        .map(|(at, _)| at)
        .peekable();
    let mut n = 0;
    while let Some(at) = starts.next() {
        let end = starts.peek().copied().unwrap_or(s.len());
        n += usize::from(end - at >= MIN_MS1_LEN);
    }
    n
}

/// Read input from either the supplied arg (if `Some` and not `"-"`) or stdin.
/// The returned String is whitespace-stripped (per `char::is_whitespace`).
///
/// Use for ms1 string inputs where ALL whitespace is removed so that chunked /
/// pipe-round-trip / copy-paste forms all reach the same canonical string.
///
/// The `arg` is `None` when the positional was omitted, `Some("-")` when the
/// user explicitly requested stdin, or `Some(s)` when the user provided a value.
pub fn read_input(src: Source) -> Result<LockedInput> {
    let thing = if src.channel == "--hex" {
        Thing::Hex
    } else {
        Thing::Ms1
    };
    let raw = src.read_raw(thing)?;
    let s = Zeroizing::new(strip_whitespace(&raw));
    // §6j J4 removes one byte-order mark. A second is kept and fails as a bad length, which names
    // no cause, so say what it is first.
    if s.starts_with('\u{feff}') {
        use std::io::Write as _;
        let _ = writeln!(
            io::stderr(),
            "note: the input still starts with a byte-order mark (U+FEFF) after one was removed; remove it."
        );
    }
    if s.is_empty() {
        return Err(src.empty());
    }
    // Two strings joined by the strip above are not one damaged string: say so.
    let n = ms1_strings_in(&s);
    if thing == Thing::Ms1 && n >= 2 {
        let from = match (src.in_path, src.arg) {
            (Some(p), _) => crate::argv_guard::flag_path("--in", p),
            (None, Some(a)) if a != "-" => "one argument".to_string(),
            _ if crate::argv_guard::admitted(src.channel).is_some() => "one argument".to_string(),
            _ => "stdin".to_string(),
        };
        let verb = src.verb;
        return Err(CliError::BadInput(format!(
            "{from} holds {n} ms1 strings; `ms {verb}` reads one at a time: put one alone in a \
             file and run `ms {verb} --in FILE` (shares of one set are recombined with \
             `ms combine --in FILE`, one per line)"
        )));
    }
    Ok(LockedInput::new(s))
}

/// Read a BIP-39 phrase from either the supplied arg or stdin.
/// The returned String is edge-trimmed and internal whitespace runs are
/// collapsed to single spaces — preserving the space-separated word structure
/// that `bip39::Mnemonic::parse_in` requires.
///
/// Returns the normalized allocation, pinned (best effort) until it is scrubbed (spec 1.6).
pub fn read_phrase_input(src: Source) -> Result<LockedInput> {
    let raw = src.read_raw(Thing::Phrase)?;
    let s = Zeroizing::new(normalize_phrase(&raw));
    if s.is_empty() {
        return Err(src.empty());
    }
    Ok(LockedInput::new(s))
}

/// Normalize a BIP-39 phrase: trim edges and collapse whitespace runs.
fn normalize_phrase(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// §6j J4 (D8): remove ONE leading U+FEFF, in place on the scrub-on-drop buffer (never through a new
/// `String`). A second is kept.
pub(crate) fn strip_bom(buf: &mut Zeroizing<String>) {
    if buf.starts_with('\u{feff}') {
        buf.drain(..'\u{feff}'.len_utf8());
    }
}

/// §6j J4 (D9): the lines of `s` that hold more than whitespace.
pub(crate) fn non_blank_lines(s: &str) -> usize {
    s.lines().filter(|l| !l.trim().is_empty()).count()
}

/// The §6j J3 hint: one line on `err` saying what is being read and how to end it. `what` is `the ms1
/// string`, `the phrase`, `the hex string` or `the shares`; `in_alt` adds `(To read a file instead, run it with --in FILE and without `-`, `--ms1 -` or `--phrase -`.)`.
/// A closed stderr loses only the hint.
fn record_hint(err: &mut impl Write, what: &str, in_alt: bool) {
    let _ = writeln!(
        err,
        "ms: reading {what} from stdin \u{2014} end with Ctrl-D.{}",
        if in_alt {
            " (To read a file instead, run it with --in FILE and without `-`, `--ms1 -` or `--phrase -`.)"
        } else {
            ""
        }
    );
}

/// Read a RECORD (an ms1, phrase, hex or share input) from stdin: the §6j J3 hint printed first at a
/// terminal (D10), one leading BOM removed (D8). The terminal's echo is left as it is, so typed text is
/// shown (FIX_seed_visible D1).
///
/// [`read_stdin`] is the separate passphrase path: it strips one trailing line ending.
pub(crate) fn read_record_stdin(what: &str, in_alt: bool) -> Result<LockedInput> {
    let mut buf: Zeroizing<String> = Zeroizing::new(String::new());
    if io::stdin().is_terminal() {
        record_hint(&mut io::stderr().lock(), what, in_alt);
    }
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| read_error(format!("failed to read stdin: {}", e), &e))?;
    strip_bom(&mut buf);
    Ok(LockedInput::new(buf))
}

/// Read the whole of stdin for the passphrase path, stripping ONE trailing line ending. The returned
/// owner keeps the buffer pinned until it is scrubbed (spec 1.6).
pub(crate) fn read_stdin() -> Result<LockedInput> {
    read_stdin_from(&mut io::stdin(), io::stdin().is_terminal())
}

/// [`read_stdin`] over any reader; `is_terminal` turns the echo off for the read (restored by the
/// guard's drop).
pub(crate) fn read_stdin_from(r: &mut impl Read, is_terminal: bool) -> Result<LockedInput> {
    // The raw stdin buffer scrubs on drop (SPEC v0.9.0 §1 item 2) and is pinned by the owner it is
    // moved into; its heap address is stable across that move.
    let mut buf: Zeroizing<String> = Zeroizing::new(String::new());
    let _echo =
        is_terminal.then(|| crate::passphrase_input::echo_off_or_warn(0, &mut io::stderr().lock()));
    r.read_to_string(&mut buf)
        .map_err(|e| read_error(format!("failed to read stdin: {}", e), &e))?;
    crate::passphrase_input::strip_one_newline(&mut buf);
    Ok(LockedInput::new(buf))
}

/// Strip mstring display separators from `s`: ALL Unicode whitespace PLUS `-`
/// and `,` (SPEC §3.2). Delegates to `format::strip_display_separators` so a
/// grouped (space/hyphen/comma) or unbroken card both re-ingest. Plain filter,
/// NO doubling-dedup — that heuristic is removed now that every emit point is
/// print-once (§10), so the `<ms1>\n\n<chunked>` doubling can no longer occur.
pub fn strip_whitespace(s: &str) -> String {
    crate::format::strip_display_separators(s)
}

/// Returns `true` if the supplied arg resolves to stdin (None or "-").
pub fn is_stdin_arg(arg: Option<&str>) -> bool {
    matches!(arg, None | Some("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_hint_text_has_no_hidden_suffix() {
        let mut v: Vec<u8> = Vec::new();
        record_hint(&mut v, "the ms1 string", true);
        assert_eq!(
            String::from_utf8(v).unwrap(),
            "ms: reading the ms1 string from stdin \u{2014} end with Ctrl-D. (To read a file instead, run it with --in FILE and without `-`, `--ms1 -` or `--phrase -`.)\n"
        );
        let mut v: Vec<u8> = Vec::new();
        record_hint(&mut v, "the hex string", false);
        assert_eq!(
            String::from_utf8(v).unwrap(),
            "ms: reading the hex string from stdin \u{2014} end with Ctrl-D.\n"
        );
    }

    /// Row ms-both-source-unreachable: clap's conflict keeps a command from reaching this arm,
    /// so it is pinned here.
    #[test]
    fn ms_both_source_refusal_names_the_flag() {
        let both = Source::new(Some("x"), Some(Path::new("card.txt")));
        let e = both.read_raw(Thing::Ms1).err().expect("refused");
        assert_eq!(
            e.message(),
            "cannot read from both the --in file and the argument channel \
             (one input source per invocation)"
        );
    }

    #[test]
    fn in_dash_source_reads_stdin() {
        let both = Source::new(Some("placeholder"), Some(Path::new("-")));
        assert_eq!(both.arg, Some("placeholder"));
        assert_eq!(both.in_path, Some(Path::new("-")));
        assert!(Source::new(None, Some(Path::new("-"))).reads_stdin());
        assert!(!Source::new(None, Some(Path::new("./-"))).reads_stdin());
    }

    #[test]
    fn strip_whitespace_handles_all_three_workflows() {
        // Pipe round-trip with non-equal halves (no dedupe triggered — lengths differ
        // after strip): just verifies whitespace removal.
        let pipe = "ms10entrsqqqq\n\nms10e ntrsq qqqq qqqq";
        assert_eq!(strip_whitespace(pipe), "ms10entrsqqqqms10entrsqqqqqqqqq");

        // Engraver-typed-back chunked form.
        let typed = "ms10e ntrsq qqqqq\nqqqqq cj9sx";
        assert_eq!(strip_whitespace(typed), "ms10entrsqqqqqqqqqqqcj9sx");

        // Terminal copy-paste artifacts: leading/trailing whitespace + tabs.
        let pasted = "\t  ms10entrsqqqq  \n";
        assert_eq!(strip_whitespace(pasted), "ms10entrsqqqq");
    }

    #[test]
    fn strip_whitespace_strips_hyphen_and_comma_too() {
        // mstring-grouping P2: now strips `-` and `,` in addition to whitespace
        // (no doubling-dedup — emit is print-once).
        assert_eq!(strip_whitespace("ms10e,ntrs,qqqq"), "ms10entrsqqqq");
        assert_eq!(strip_whitespace("ms10e-ntrs-qqqq"), "ms10entrsqqqq");
        assert_eq!(strip_whitespace("ms10e ntrs\tqqqq"), "ms10entrsqqqq");
        assert_eq!(strip_whitespace("ms-10, e nt"), "ms10ent");
    }

    #[test]
    fn one_leading_bom_is_removed() {
        let mut a = Zeroizing::new(String::from("\u{feff}abc"));
        strip_bom(&mut a);
        assert_eq!(a.as_str(), "abc");
        let mut b = Zeroizing::new(String::from("\u{feff}\u{feff}abc"));
        strip_bom(&mut b);
        assert_eq!(b.as_str(), "\u{feff}abc");
        let mut c = Zeroizing::new(String::from("abc\u{feff}"));
        strip_bom(&mut c);
        assert_eq!(c.as_str(), "abc\u{feff}");
    }

    #[test]
    fn joined_lines_count_skips_blank_lines() {
        assert_eq!(non_blank_lines("\n a \n\n"), 1);
        assert_eq!(non_blank_lines("a\n \t \nb\r\n"), 2);
        assert_eq!(non_blank_lines(""), 0);
    }

    #[test]
    fn is_stdin_arg_recognizes_none_and_dash() {
        assert!(is_stdin_arg(None));
        assert!(is_stdin_arg(Some("-")));
        assert!(!is_stdin_arg(Some("ms10...")));
    }

    #[test]
    fn read_input_with_explicit_arg_returns_stripped() {
        // Note: can't easily test stdin path in a unit test; integration tests
        // (Phase 4) cover the stdin path via `assert_cmd`'s `write_stdin`.
        let out = read_input(Source::new(Some("  ms10  "), None)).unwrap();
        assert_eq!(out.as_str(), "ms10");
    }

    #[test]
    fn normalize_phrase_preserves_word_spaces() {
        let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        assert_eq!(normalize_phrase(phrase), phrase);
    }

    #[test]
    fn normalize_phrase_collapses_runs_and_trims() {
        let phrase = "  abandon  abandon  about  ";
        assert_eq!(normalize_phrase(phrase), "abandon abandon about");
    }

    #[test]
    fn read_phrase_input_with_explicit_arg_preserves_spaces() {
        let out = read_phrase_input(Source::new(Some("abandon abandon about"), None)).unwrap();
        assert_eq!(out.as_str(), "abandon abandon about");
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;
    use std::sync::atomic::Ordering;

    /// T31 (spec 1.6), plan row P1-03. The pins release only after the scrub: a `LockedInput` that is
    /// dropped (never scrubbed by the test) records the kernel's `VmLck` at the moment of the scrub, and
    /// the lock is still held then. Mutants: no explicit `Drop` (the `pins` field drops first), a `Drop`
    /// that clears `pins` before the scrub, or a pin released at the end of `read_stdin` as at base.
    #[test]
    fn normalized_buffers_own_their_page_guards_until_scrubbed() {
        // The normalized allocation (not the raw read) is what the pin covers.
        let before = crate::mlock::attempts_for_test();
        let input = read_phrase_input(Source::new(Some("  test   words "), None)).unwrap();
        assert_eq!(input.as_str(), "test words");
        assert!(crate::mlock::attempts_for_test() > before);
        assert_eq!(input.pins.len(), 1);
        let ptr = input.as_ptr();
        let pin = &input.pins[0];
        if pin.page_count > 0 {
            let start = pin.start as usize;
            assert!(start <= ptr as usize);
            assert!(
                ptr as usize + input.len()
                    <= start + pin.page_count * crate::mlock::page_size_for_test()
            );
        }
        drop(input);

        ordering_leg();
    }

    /// Scrub first, unlock second: read from `/proc/self/status`, so Linux only.
    #[cfg(target_os = "linux")]
    fn ordering_leg() {
        LOCKED_KB_AT_SCRUB.store(usize::MAX, Ordering::SeqCst);
        let input = LockedInput::new(Zeroizing::new("order of release".to_string()));
        if input.pins[0].page_count == 0 {
            eprintln!("skipped: the page lock was refused (RLIMIT_MEMLOCK)");
            assert!(crate::mlock::failure_count_for_test() > 0);
            return;
        }
        let locked = vm_lck_kb();
        assert!(locked > 0, "VmLck is {locked} kB with a live pin");
        drop(input);
        assert_eq!(
            LOCKED_KB_AT_SCRUB.load(Ordering::SeqCst),
            locked,
            "the pages were already unlocked when the value was scrubbed"
        );
        assert!(
            vm_lck_kb() < locked,
            "the pin was not released after the scrub"
        );
    }

    #[cfg(not(target_os = "linux"))]
    fn ordering_leg() {}

    /// Plan row P1-04, spec 1.6 "`read_stdin` strips one trailing newline". Mutants: strips all trailing
    /// newlines, or none, or `\r` alone; the caller in passphrase_input.rs strips a second time.
    #[test]
    fn read_stdin_strips_one_trailing_newline() {
        for (given, want) in [("a\n\n", "a\n"), ("a\n", "a"), ("a", "a"), ("a\r\n", "a")] {
            let got = read_stdin_from(&mut io::Cursor::new(given.as_bytes()), false).unwrap();
            assert_eq!(got.as_str(), want, "input {given:?}");
        }
    }
}
