//! Keeps `ssh` from outliving a `SIGKILL`ed, crashed, or OOM-killed `rusty-conduit-ssh`,
//! where it would keep holding its `-R` ports and make the next start fail.
//!
//! - Linux: `PR_SET_PDEATHSIG(SIGTERM)` in the child.
//! - macOS: a forked watchdog process stops `ssh` when the parent exits.
//! - Windows: the process puts itself in a kill-on-close Job Object at startup
//!   ([`kill_children_on_exit`]); `ssh` joins it when spawned.
//! - Elsewhere: nothing yet. `kill_on_drop` still covers orderly exits on every platform.

use tokio::process::Command;

/// Puts this process in a new Job Object that Windows kills as a whole when its last handle
/// closes. Every child started afterwards joins the job, so it dies with this process however
/// the process ends. Call once, before any child is spawned, and only from the binary.
#[cfg(windows)]
pub(crate) fn kill_children_on_exit() -> std::io::Result<()> {
    use std::{io, mem, ptr};
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    // SAFETY: null attributes and name are allowed; `info` outlives the call that reads it,
    // and its size is passed with it; `job` is a valid handle until it is closed.
    unsafe {
        let job = CreateJobObjectW(ptr::null(), ptr::null());
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let assigned = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&info).cast(),
            mem::size_of_val(&info) as u32,
        ) != 0
            && AssignProcessToJobObject(job, GetCurrentProcess()) != 0;
        if !assigned {
            let error = io::Error::last_os_error();
            CloseHandle(job);
            return Err(error);
        }
        // `job` is never closed: the job must live exactly as long as this process.
    }
    Ok(())
}

/// Arms the guard for an `ssh` command before it is spawned.
pub(crate) fn guard(command: &mut Command) {
    imp::guard(command);
}

/// Linux sends the signal when the thread that spawned `ssh` exits. That thread is a runtime
/// worker (or the `block_on` thread), which lives as long as the runtime.
#[cfg(target_os = "linux")]
mod imp {
    use std::io;
    use tokio::process::Command;

    pub(super) fn guard(command: &mut Command) {
        // SAFETY: `getpid` has no preconditions.
        let parent = unsafe { libc::getpid() };
        // SAFETY: the closure only makes async-signal-safe calls and does not allocate.
        unsafe {
            command.pre_exec(move || set_parent_death_signal(parent));
        }
    }

    /// The check after `prctl` closes the race where the parent died just before it.
    fn set_parent_death_signal(expected_parent: libc::pid_t) -> io::Result<()> {
        let signal = libc::SIGTERM as libc::c_ulong;
        // SAFETY: `PR_SET_PDEATHSIG` takes integer arguments and touches no memory.
        if unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, signal, 0, 0, 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `getppid` has no preconditions.
        if unsafe { libc::getppid() } != expected_parent {
            return Err(io::Error::from_raw_os_error(libc::ESRCH));
        }
        Ok(())
    }
}

/// macOS has no parent-death signal. Between fork and exec, the child forks once more: the
/// grandchild becomes a watchdog and the child goes on to exec `ssh`, which therefore stays
/// the direct child of `rusty-conduit-ssh`. The watchdog waits on `kqueue` for either process
/// to exit; when the parent goes first it sends `SIGTERM`, then `SIGKILL` after the grace.
///
/// The watchdog is a forked copy of this program and has its name, so `pkill -9
/// rusty-conduit-ssh` kills it together with the parent and leaves `ssh` running.
#[cfg(target_os = "macos")]
mod imp {
    use std::io;
    use std::ptr;
    use tokio::process::Command;

    /// Matches `TERMINATE_GRACE` in `ssh.rs`.
    const GRACE_SECS: libc::time_t = 3;

    pub(super) fn guard(command: &mut Command) {
        // SAFETY: `getpid` and `getdtablesize` have no preconditions.
        let (parent, fd_limit) = unsafe { (libc::getpid(), libc::getdtablesize()) };
        // SAFETY: the closure and the watchdog only make async-signal-safe system calls and
        // never allocate.
        unsafe {
            command.pre_exec(move || start_watchdog(parent, fd_limit));
        }
    }

    fn start_watchdog(expected_parent: libc::pid_t, fd_limit: libc::c_int) -> io::Result<()> {
        // SAFETY: `getppid` has no preconditions.
        if unsafe { libc::getppid() } != expected_parent {
            return Err(io::Error::from_raw_os_error(libc::ESRCH));
        }
        // SAFETY: the forked process runs only `watchdog`, which makes async-signal-safe
        // calls and ends in `_exit`.
        match unsafe { libc::fork() } {
            -1 => Err(io::Error::last_os_error()),
            0 => watchdog(expected_parent, fd_limit),
            _ => Ok(()),
        }
    }

    fn watchdog(parent: libc::pid_t, fd_limit: libc::c_int) -> ! {
        // SAFETY: plain system calls on integers and on locals that outlive each call.
        unsafe {
            let ssh = libc::getppid();
            // First, because std's exec-status pipe is among these descriptors and `spawn`
            // blocks until every copy of its write end is closed.
            for fd in 3..fd_limit {
                libc::close(fd);
            }
            libc::setsid();
            let null = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
            if null >= 0 {
                for fd in 0..3 {
                    libc::dup2(null, fd);
                }
                if null > 2 {
                    libc::close(null);
                }
            }

            let kq = libc::kqueue();
            if kq < 0 || !watch_exit(kq, ssh) {
                libc::_exit(0);
            }
            if !watch_exit(kq, parent) {
                if *libc::__error() == libc::ESRCH {
                    stop(kq, ssh);
                }
                libc::_exit(1);
            }
            loop {
                match wait_exit(kq, ptr::null()) {
                    Some(pid) if pid == parent => stop(kq, ssh),
                    Some(_) => libc::_exit(0),
                    None => {}
                }
            }
        }
    }

    /// `false` when the process is already gone.
    unsafe fn watch_exit(kq: libc::c_int, pid: libc::pid_t) -> bool {
        // SAFETY: an all-zero `kevent` is valid; `kevent` reads only `change`.
        unsafe {
            let mut change: libc::kevent = std::mem::zeroed();
            change.ident = pid as libc::uintptr_t;
            change.filter = libc::EVFILT_PROC;
            change.flags = libc::EV_ADD;
            change.fflags = libc::NOTE_EXIT;
            libc::kevent(kq, &change, 1, ptr::null_mut(), 0, ptr::null()) == 0
        }
    }

    /// The PID that exited, or `None` on timeout or interruption.
    unsafe fn wait_exit(kq: libc::c_int, timeout: *const libc::timespec) -> Option<libc::pid_t> {
        // SAFETY: an all-zero `kevent` is valid; `kevent` writes at most one event into it.
        unsafe {
            let mut event: libc::kevent = std::mem::zeroed();
            match libc::kevent(kq, ptr::null(), 0, &mut event, 1, timeout) {
                1 => Some(event.ident as libc::pid_t),
                _ => None,
            }
        }
    }

    /// The parent is gone: stop `ssh` the way `terminate` in `ssh.rs` does, then exit.
    unsafe fn stop(kq: libc::c_int, ssh: libc::pid_t) -> ! {
        // SAFETY: plain system calls on integers and on a local `timespec`.
        unsafe {
            libc::kill(ssh, libc::SIGTERM);
            let grace = libc::timespec {
                tv_sec: GRACE_SECS,
                tv_nsec: 0,
            };
            if wait_exit(kq, &grace) != Some(ssh) {
                libc::kill(ssh, libc::SIGKILL);
            }
            libc::_exit(0)
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod imp {
    use tokio::process::Command;

    pub(super) fn guard(_command: &mut Command) {}
}
