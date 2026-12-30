//! The ids of this process's threads, asked of this process alone.
//!
//! A Toolhelp snapshot lists every thread of the PC, and each step through it
//! maps the list into the process and takes it out again: with 5,570 threads on
//! the PC one look took 11,250 page faults and 30 ms, each fault under the lock
//! of the whole address space, which the title's threads then wait for. Asked
//! this way the same look (204 threads) took none and 3 ms.
//!
//! `XIAOHU_OWN_THREADS` (alias `VICTORY_OWN_THREADS`, default on): off, and
//! where Windows does not know the call, [`each`] says `false` and the caller
//! takes its snapshot as before.

use std::sync::OnceLock;

/// Whether threads are asked for this way (`XIAOHU_OWN_THREADS`).
fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = crate::switch::asked_either("XIAOHU_OWN_THREADS", "VICTORY_OWN_THREADS").unwrap_or(true);
        tracing::info!(on, "threads: this process's are asked of it alone (XIAOHU_OWN_THREADS)");
        on
    })
}

/// Calls `see` with the id of each running thread of this process, the caller's
/// too, in no order to rely on. `false`: not (all) told, take a snapshot.
/// Allocates nothing itself.
pub fn each(see: impl FnMut(u32)) -> bool {
    wanted() && walk(see)
}

/// [`each`] as a list; `None` where it says `false`.
pub fn ids() -> Option<Vec<u32>> {
    let mut ids = Vec::with_capacity(256);
    each(|id| ids.push(id)).then_some(ids)
}

#[cfg(windows)]
fn walk(mut see: impl FnMut(u32)) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetThreadId, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SYNCHRONIZE, WaitForSingleObject,
    };
    type NtGetNextThread = unsafe extern "system" fn(HANDLE, HANDLE, u32, u32, u32, *mut HANDLE) -> i32;
    const NO_MORE_ENTRIES: i32 = 0x8000_001Au32 as i32;
    static NEXT: OnceLock<Option<NtGetNextThread>> = OnceLock::new();
    let Some(next_thread) = *NEXT.get_or_init(|| {
        // SAFETY: NUL-terminated names; `ntdll.dll` stays mapped as long as the process lives,
        // and its export has the signature above.
        unsafe {
            let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
            if ntdll.is_null() {
                return None;
            }
            let found = GetProcAddress(ntdll, c"NtGetNextThread".as_ptr().cast())?;
            Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, NtGetNextThread>(found))
        }
    }) else {
        return false;
    };
    let mut at: HANDLE = std::ptr::null_mut();
    loop {
        let mut next: HANDLE = std::ptr::null_mut();
        // SAFETY: the process's pseudo-handle; `at` is null or the handle the last call opened,
        // closed here once and not used after.
        let status = unsafe {
            let status = next_thread(
                GetCurrentProcess(),
                at,
                THREAD_QUERY_LIMITED_INFORMATION | THREAD_SYNCHRONIZE,
                0,
                0,
                &mut next,
            );
            if !at.is_null() {
                CloseHandle(at);
            }
            status
        };
        if status < 0 || next.is_null() {
            return status == NO_MORE_ENTRIES;
        }
        // One that has ended is listed for as long as anybody holds a handle to it, which a
        // snapshot does not do: whoever forgets ended threads by these ids would hold it for good.
        // SAFETY: `next` was opened with both rights asked for here.
        let (ended, id) = unsafe { (WaitForSingleObject(next, 0) == WAIT_OBJECT_0, GetThreadId(next)) };
        if !ended && id != 0 {
            see(id);
        }
        at = next;
    }
}

#[cfg(not(windows))]
fn walk(_: impl FnMut(u32)) -> bool {
    false
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Threading::{GetCurrentThreadId, GetThreadId};

    fn listed() -> Vec<u32> {
        let mut ids = Vec::new();
        assert!(super::walk(|id| ids.push(id)), "Windows tells this process's threads");
        ids
    }

    #[test]
    fn a_thread_is_listed_while_it_runs_and_not_while_only_its_handle_is_held() {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let other = std::thread::spawn(move || {
            let _ = wait.recv();
        });
        // SAFETY: plain queries; `other` holds its thread's handle.
        let (me, id) = unsafe { (GetCurrentThreadId(), GetThreadId(other.as_raw_handle().cast())) };
        let while_it_runs = listed();
        assert!(while_it_runs.contains(&me) && while_it_runs.contains(&id), "{me} and {id} in {while_it_runs:?}");
        let mut once = while_it_runs.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), while_it_runs.len(), "each once");
        drop(go);
        // SAFETY: waits for the thread whose handle `other` still holds afterwards.
        unsafe {
            windows_sys::Win32::System::Threading::WaitForSingleObject(other.as_raw_handle().cast(), 10_000);
        }
        assert!(!listed().contains(&id), "ended, its handle still open");
        other.join().unwrap();
    }
}
