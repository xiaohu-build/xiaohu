//! Lightweight cross-crate hooks for background thread placement and hybrid
//! CPU core-count hints, registered once at startup by `xiaohu-hle::placement`
//! and consumed by worker pools in `xiaohu-gpu` and `xiaohu-hle` without
//! introducing cyclic crate dependencies.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static BACKGROUND_HINT: OnceLock<fn()> = OnceLock::new();
static HYBRID_FAST_CORES: AtomicUsize = AtomicUsize::new(0);
static PROCESS_PRIORITY_RAISED: AtomicBool = AtomicBool::new(false);

/// Register the process-wide background-thread placement callback (for example
/// steering worker threads onto compute-tile E-cores on hybrid Intel CPUs).
pub fn set_background_hint(hint: fn()) {
    let _ = BACKGROUND_HINT.set(hint);
}

/// Apply the registered background-thread placement hint to the calling thread,
/// if one was installed at startup.
#[inline]
pub fn hint_background() {
    if let Some(hint) = BACKGROUND_HINT.get() {
        hint();
    }
}

/// Bytes of stack `text` (`XIAOHU_WORKER_STACK_MB`) asks for: 2 to 64 MB, else 8.
fn worker_stack(text: Option<&str>) -> usize {
    text.and_then(|t| t.trim().parse::<usize>().ok())
        .filter(|mb| (2..=64).contains(mb))
        .unwrap_or(8)
        << 20
}

/// The beginnings of a thread that translates shaders or has the driver make
/// pipelines of them: with 8 MB of stack instead of the 2 every thread of ours
/// has (`XIAOHU_WORKER_STACK_MB`, alias `VICTORY_WORKER_STACK_MB`). Both walk a
/// program's nested blocks by calls within calls, and how deep that goes is the
/// program's doing; a stack that runs out ends the game without a word.
/// Windows only sets addresses aside for it: memory is taken as it is used.
pub fn deep() -> std::thread::Builder {
    static BYTES: OnceLock<usize> = OnceLock::new();
    let bytes = *BYTES.get_or_init(|| {
        let text = std::env::var("XIAOHU_WORKER_STACK_MB")
            .or_else(|_| std::env::var("VICTORY_WORKER_STACK_MB"));
        worker_stack(text.ok().as_deref())
    });
    std::thread::Builder::new().stack_size(bytes)
}

/// Record the number of P-cores (fast cores) on a hybrid CPU so GPU worker
/// pools (such as parallel command-list recording) avoid oversubscribing them.
pub fn set_hybrid_fast_cores(count: usize) {
    HYBRID_FAST_CORES.store(count, Ordering::Relaxed);
}

/// Return the hybrid P-core count when running on a hybrid CPU, or `None` on
/// homogeneous CPUs.
#[inline]
pub fn hybrid_fast_cores() -> Option<usize> {
    let n = HYBRID_FAST_CORES.load(Ordering::Relaxed);
    (n > 0).then_some(n)
}

static HYBRID_FAST_PROCESSORS: AtomicUsize = AtomicUsize::new(0);

/// Record the number of logical processors the P-cores of a hybrid CPU have:
/// two each with hyper-threading, one each without.
pub fn set_hybrid_fast_processors(count: usize) {
    HYBRID_FAST_PROCESSORS.store(count, Ordering::Relaxed);
}

/// Return the logical processors of the P-cores when running on a hybrid CPU,
/// or `None` on homogeneous CPUs.
#[inline]
pub fn hybrid_fast_processors() -> Option<usize> {
    let n = HYBRID_FAST_PROCESSORS.load(Ordering::Relaxed);
    (n > 0).then_some(n)
}

/// Record that startup raised this process's priority class via
/// `XIAOHU_PROCESS_PRIORITY` (`VICTORY_PROCESS_PRIORITY`), so child processes
/// we spawn explicitly request `NORMAL_PRIORITY_CLASS` instead of inheriting it.
pub fn set_process_priority_raised() {
    PROCESS_PRIORITY_RAISED.store(true, Ordering::Release);
}

/// `XIAOHU_KEEP_LIGHT_PRIORITY` (alias `VICTORY_KEEP_LIGHT_PRIORITY`, default
/// off): the title's few threads that ask for one step above normal get it
/// under the cap at normal (`XIAOHU_TITLE_PRIORITY_MAX=0`), and so do the
/// layer's threads they and the generated pictures wait for
/// ([`stand_with_light_threads`]).
///
/// The cap is there for the title's thirteen job threads, which ask for two
/// steps and on the console have eight processors of their own. It also takes
/// the step from up to three threads that work a little and often, the sound
/// engine's timer among them. They then stand in line behind the jobs, the
/// recorders and every other program. The title's thread that hands the frame's
/// lists to the card is not one of them: its table makes the step it asks for
/// time critical (15), which the cap lets through.
pub fn keep_light_priority() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on =
            crate::switch::on_either("XIAOHU_KEEP_LIGHT_PRIORITY", "VICTORY_KEEP_LIGHT_PRIORITY");
        if on {
            tracing::info!(
                "threads: one step above normal is kept for the title's light threads \
                 (XIAOHU_KEEP_LIGHT_PRIORITY)"
            );
        }
        on
    })
}

/// Puts the calling thread of the layer one step above normal where the
/// title's light threads have that step, so that none of them waits for one
/// that stands lower. Off, nothing.
pub fn stand_with_light_threads() {
    if !keep_light_priority() {
        return;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
        };
        // SAFETY: the calling thread's pseudo-handle and a standard priority.
        let set =
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) } != 0;
        let thread = std::thread::current();
        tracing::info!(
            thread = thread.name(),
            set,
            "threads: one step above normal"
        );
    }
}

pub use crate::critical_threads::{
    CriticalThreadsMode, CriticalTier, MAX_JOB_MMCSS_SLOTS, critical_threads_enabled,
    critical_threads_status_line, init_critical_threads, is_critical_tid,
    note_pending_critical_tid, promote_critical_thread, promote_pending_critical_thread,
    record_clobber_prevented,
};

/// Whether startup raised this process's priority class.
#[inline]
pub fn process_priority_raised() -> bool {
    PROCESS_PRIORITY_RAISED.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stack_of_a_worker_is_eight_megabytes_or_what_was_asked() {
        for (text, mb) in [(None, 8), (Some("16"), 16), (Some(" 2 "), 2), (Some("1"), 8), (Some("65"), 8), (Some("x"), 8)] {
            assert_eq!(worker_stack(text), mb << 20, "{text:?}");
        }
    }

    /// 5 MB of calls within calls, which the usual 2 MB cannot hold.
    #[test]
    fn a_deep_thread_goes_deeper_than_the_usual_one() {
        #[inline(never)]
        fn down(left: usize) -> usize {
            let room = std::hint::black_box([left as u8; 4096]);
            if left == 0 { 0 } else { 1 + down(left - 1) + usize::from(room[left % 4096] != left as u8) }
        }
        if std::env::var_os("XIAOHU_WORKER_STACK_MB").is_some() || std::env::var_os("VICTORY_WORKER_STACK_MB").is_some() {
            return;
        }
        let calls = (5 << 20) / 4096;
        assert_eq!(deep().spawn(move || down(calls)).unwrap().join().unwrap(), calls);
    }
}
