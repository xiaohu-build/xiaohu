//! Memory for our own code that Windows refuses at the moment: it makes its page file larger meanwhile, and others give back what they only keep. Without
//! this one such moment is the end of the process, by Rust's own way: at once, past every handler, with no word in the log and a save half written. The
//! game's memory (`system/memory.rs`) and the card's (`render/promise.rs`) have been asked for again since long.
//!
//! Nothing in here may ask for memory itself, nor say anything in the log, which does: whoever asks may hold any lock.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Milliseconds: two seconds in all.
const WAITS: [u64; 6] = [15, 60, 150, 300, 500, 1000];
/// After it was in vain nobody waits for so long: the game would stand still.
const REST: u64 = 20_000;
/// Nobody of ours means more than that.
const MOST: usize = 4 << 30;

static VAIN: AtomicU64 = AtomicU64::new(0);
static GIVES: OnceLock<fn()> = OnceLock::new();

/// Who has the others give back what they only keep. (It must not ask for memory.)
pub fn gives(gives: fn()) {
    let _ = GIVES.set(gives);
}

/// What `gets` memory of so many bytes, asked again for a while where there is none.
#[inline]
pub fn again(bytes: usize, gets: impl Fn() -> *mut u8) -> *mut u8 {
    let at = gets();
    if at.is_null() && bytes <= MOST { waits(&gets, &VAIN) } else { at }
}

fn now() -> u64 {
    static BEGAN: OnceLock<Instant> = OnceLock::new();
    BEGAN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[cold]
fn waits(gets: &dyn Fn() -> *mut u8, vain: &AtomicU64) -> *mut u8 {
    if let Some(gives) = GIVES.get() {
        gives();
    }
    if now() >= vain.load(Relaxed) {
        for wait in WAITS {
            std::thread::sleep(Duration::from_millis(wait));
            let at = gets();
            if !at.is_null() {
                return at;
            }
        }
        vain.store(now() + REST, Relaxed);
    }
    gets()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn what_is_refused_for_a_moment_comes_and_what_never_comes_is_waited_for_once() {
        let (count, vain) = (Cell::new(0), AtomicU64::new(0));
        let asked = &count;
        let from = |n: u32| {
            asked.set(0);
            move || {
                asked.set(asked.get() + 1);
                if asked.get() >= n { std::ptr::dangling_mut::<u8>() } else { std::ptr::null_mut() }
            }
        };
        assert!(!waits(&from(3), &vain).is_null() && asked.get() == 3);
        let began = Instant::now();
        assert!(waits(&from(u32::MAX), &vain).is_null() && began.elapsed() >= Duration::from_secs(2));
        let began = Instant::now();
        assert!(waits(&from(u32::MAX), &vain).is_null() && began.elapsed() < Duration::from_secs(1));
        // What nobody can mean is not waited for; what is there is there at once.
        assert!(again(usize::MAX / 2, from(2)).is_null() && asked.get() == 1);
        assert!(!again(8, from(1)).is_null() && asked.get() == 1);
    }
}
