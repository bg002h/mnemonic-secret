//! Process-level secret-exposure hardening.
//!
//! `set_non_dumpable()` calls `prctl(PR_SET_DUMPABLE, 0)` (Linux), which:
//!   - makes the files of `/proc/$PID/` owned by root, which closes the 0400
//!     ones (`environ`, `mem`, ...) to every non-root user, and
//!   - disables core dumps (so a secret on argv/heap won't land in a core file).
//!
//! It does NOT close `/proc/$PID/cmdline`: that file is mode 0444, so EVERY user
//! can read a secret passed inline on argv while the process runs.
//!
//! On the BSDs (FreeBSD/OpenBSD/NetBSD) `prctl` does not exist; the function
//! gets parity via a second cfg arm:
//!   - FreeBSD only — `procctl(PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` disables
//!     ptrace/ktrace/debugging-sysctl introspection AND core dumping for this
//!     process, and
//!   - all three BSDs — `setrlimit(RLIMIT_CORE, {0, 0})` hard-zeros the core-dump
//!     size so a secret on heap/argv cannot land in a core file.
//!
//! On macOS the same `setrlimit(RLIMIT_CORE, {0, 0})` runs. Windows remains a
//! documented no-op (no equivalent primitive wired).
//!
//! `wipe_stack()` runs last in `main`: see there.
//!
//! This is the companion to the `--*-stdin` argv-leakage advisories. Best-effort: a `prctl` failure is ignored.

/// Deny other-UID reads of the 0400 files of `/proc/$PID` (not `cmdline`) + core
/// dumps for this process.
/// Linux + the three BSDs; core dumps alone on macOS; a documented no-op on Windows.
pub fn set_non_dumpable() {
    #[cfg(target_os = "linux")]
    unsafe {
        // SAFETY: prctl(PR_SET_DUMPABLE, 0) takes no pointers; always sound.
        let _ = libc::prctl(libc::PR_SET_DUMPABLE, 0);
    }

    // BSD parity: prctl(PR_SET_DUMPABLE) is Linux-only. The closest analog +
    // a portable backstop:
    //   (i)  FreeBSD only — procctl(PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE):
    //        disables ptrace/ktrace/debugging-sysctl/hwpmc/dtrace introspection
    //        AND core dumping for THIS process (re-enabled on execve, which we
    //        never call). OpenBSD/NetBSD have no procctl — they get parity via:
    //   (ii) ALL three BSDs and macOS — setrlimit(RLIMIT_CORE, {0,0}): hard-zeros the
    //        core-dump size regardless of the kern.corefile / kern.coredump
    //        sysctl, so a secret on heap/argv cannot land in a core file.
    #[cfg(any(
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "macos"
    ))]
    unsafe {
        // (i) FreeBSD trace-disable (best-effort; ignored on failure).
        #[cfg(target_os = "freebsd")]
        {
            // SAFETY: procctl with P_PID/id=0 (calling process) and a pointer
            // to a valid c_int `data`. The kernel reads sizeof(int) at `data`;
            // `ctl` outlives the call. No aliasing. Return value ignored.
            let mut ctl: libc::c_int = libc::PROC_TRACE_CTL_DISABLE;
            let _ = libc::procctl(
                libc::P_PID,
                0,
                libc::PROC_TRACE_CTL,
                &mut ctl as *mut libc::c_int as *mut libc::c_void,
            );
        }
        // (ii) Portable core-dump hard-zero on all three BSDs and macOS.
        // SAFETY: setrlimit reads sizeof(rlimit) at the pointer; `lim` is a
        // fully-initialized stack value that outlives the call. The `0` field
        // literals coerce to whichever signedness `rlim_t` has on the target
        // (i64 on freebsdlike, u64 on netbsdlike) — the arm is signedness-agnostic.
        let lim = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        let _ = libc::setrlimit(libc::RLIMIT_CORE, &lim);
    }
}

/// How far below `main`'s frame [`wipe_stack`] reaches.
const WIPED: usize = 256 * 1024;
/// The same under a stack limit of less than two times [`WIPED`] (`ulimit -s`): the arguments and
/// the environment take up to a quarter of the limit, and a wipe past its end would kill `ms`
/// after its work, with another exit code.
const WIPED_SMALL: usize = 32 * 1024;

/// Zero the stack below the caller: what finished calls left there (entropy, a phrase, a preimage)
/// is gone before the process ends. The caller's own frame and those above it are not touched, and
/// a deeper call than [`WIPED`] bytes ([`WIPED_SMALL`] under a small stack limit) keeps its end.
#[inline(never)]
pub fn wipe_stack() {
    if stack_limit() >= 2 * WIPED as u64 {
        wipe::<WIPED>();
    } else {
        wipe::<WIPED_SMALL>();
    }
}

/// The frame of this function is what is zeroed: nothing outside it is written.
#[inline(never)]
fn wipe<const N: usize>() {
    let mut below = [std::mem::MaybeUninit::<u8>::uninit(); N];
    zeroize::Zeroize::zeroize(&mut below[..]);
    std::hint::black_box(&below);
}

/// The stack limit of the process in bytes; `u64::MAX` when there is none to ask for.
#[cfg_attr(unix, allow(clippy::unnecessary_cast))]
fn stack_limit() -> u64 {
    #[cfg(unix)]
    {
        let mut lim = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: getrlimit writes one rlimit to the live local.
        if unsafe { libc::getrlimit(libc::RLIMIT_STACK, &mut lim) } == 0 {
            return lim.rlim_cur as u64;
        }
        0
    }
    #[cfg(not(unix))]
    u64::MAX
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    #[test]
    fn set_non_dumpable_clears_dumpable_flag() {
        super::set_non_dumpable();
        // SAFETY: PR_GET_DUMPABLE takes no pointers.
        let d = unsafe { libc::prctl(libc::PR_GET_DUMPABLE) };
        assert_eq!(d, 0, "PR_SET_DUMPABLE(0) should leave dumpable == 0");
    }

    /// What a finished call leaves on the stack is gone after [`super::wipe_stack`]. Read through
    /// the kernel (`process_vm_readv` on this process), not by a Rust read of a dead frame.
    #[cfg(target_os = "linux")]
    #[test]
    fn wipe_stack_clears_what_a_finished_call_left() {
        #[inline(never)]
        fn leave() -> usize {
            let mut a = [0u8; 4096];
            for b in &mut a {
                // SAFETY: a plain write to a live local.
                unsafe { std::ptr::write_volatile(b, 0xA5) };
            }
            std::hint::black_box(&a).as_ptr() as usize
        }
        fn marks(at: usize) -> usize {
            let mut buf = vec![0u8; 4096];
            let local = libc::iovec {
                iov_base: buf.as_mut_ptr().cast(),
                iov_len: 4096,
            };
            let remote = libc::iovec {
                iov_base: at as *mut libc::c_void,
                iov_len: 4096,
            };
            // SAFETY: `buf` is live and 4096 bytes long; the kernel checks `at`.
            let n = unsafe { libc::process_vm_readv(libc::getpid(), &local, 1, &remote, 1, 0) };
            assert_eq!(n, 4096, "{}", std::io::Error::last_os_error());
            // Whole words of the mark: an address in this call's own frame can hold a single 0xA5.
            buf.chunks_exact(8)
                .filter(|w| w.iter().all(|b| *b == 0xA5))
                .count()
        }
        let at = leave();
        assert!(marks(at) > 100, "control: the call left its bytes");
        super::wipe_stack();
        assert_eq!(marks(at), 0);
    }

    /// `main` calls it last.
    #[test]
    fn main_wipes_the_stack_before_it_ends() {
        let main = include_str!("main.rs");
        assert!(main.contains(concat!(
            "    process_hardening::wipe_",
            "stack();\n    ExitCode::from(sink::exit_code(code))\n}"
        )));
    }

    // BSD tests below are COMPILE-GATED ONLY and are NEVER executed by the CI
    // in these cycles (the only BSD CI leg is a `cargo check` compile-gate, not
    // a test-execution leg). Their runtime asserts are compile-checked for
    // symbol/type correctness but their RUNTIME truth is unverified by any
    // automation here — they are documentation / future-native-VM scaffolding,
    // not a live runtime gate.
    #[cfg(target_os = "freebsd")]
    #[test]
    fn set_non_dumpable_disables_trace_on_freebsd() {
        super::set_non_dumpable();
        let mut status: libc::c_int = 0;
        // SAFETY: procctl with P_PID/id=0 (calling process) and a pointer to a
        // valid c_int `status`. The kernel writes sizeof(int) at `status`.
        unsafe {
            libc::procctl(
                libc::P_PID,
                0,
                libc::PROC_TRACE_STATUS,
                &mut status as *mut libc::c_int as *mut libc::c_void,
            );
        }
        // PROC_TRACE_STATUS writes *data = -1 when tracing is DISABLED, 0 when
        // enabled-but-no-debugger, the debugger PID when a debugger is attached
        // (procctl(2) man page). After PROC_TRACE_CTL_DISABLE, -1 is the correct
        // value in the normal case (precondition: no external tracer attached).
        assert_eq!(status, -1); // -1 == tracing disabled (per procctl(2) man page)
    }

    #[cfg(any(
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "macos"
    ))]
    #[test]
    fn set_non_dumpable_zeros_core_limit_on_bsd() {
        super::set_non_dumpable();
        // SAFETY: getrlimit writes sizeof(rlimit) into the zeroed stack value.
        let mut lim = unsafe { std::mem::zeroed::<libc::rlimit>() };
        unsafe {
            libc::getrlimit(libc::RLIMIT_CORE, &mut lim);
        }
        // Compare against the `0` integer literal — no signedness assumption
        // (`rlim_t` is i64 on FreeBSD, u64 on NetBSD/OpenBSD).
        assert_eq!(lim.rlim_cur, 0); // 0 literal — no signedness assumption
    }
}
