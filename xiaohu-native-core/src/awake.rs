//! A clock that stands still while the PC sleeps. By any other, whatever was begun before that has taken hours when it wakes: a program that compiles
//! counts as one that hangs, and a pipeline as one the driver is never done with.
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Hundreds of nanoseconds since the PC started, without those it slept. (It goes on in steps of some milliseconds.)
    fn QueryUnbiasedInterruptTime(time: *mut u64) -> i32;
}

/// A moment by that clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Awake(u64);

impl Awake {
    pub fn now() -> Awake {
        let mut time = 0;
        // SAFETY: a place for the answer. (Every Windows this runs on has it, and it does not fail.)
        unsafe { QueryUnbiasedInterruptTime(&mut time) };
        Awake(time)
    }

    /// How long that is ago, as long as the PC was awake.
    pub fn elapsed(self) -> Duration {
        Duration::from_nanos(Awake::now().0.saturating_sub(self.0).saturating_mul(100))
    }

    /// Now by this clock, for what reckons with [`Instant`]s: they stand still while the PC sleeps, too. (To be compared with others from here alone.)
    pub fn instant() -> Instant {
        static BEGAN: OnceLock<(Instant, Awake)> = OnceLock::new();
        let (at, began) = BEGAN.get_or_init(|| (Instant::now(), Awake::now()));
        *at + began.elapsed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_on_as_the_others_do_while_the_pc_is_awake() {
        let (began, other) = (Awake::now(), std::time::Instant::now());
        assert!(began.0 > 0);
        std::thread::sleep(Duration::from_millis(120));
        let (took, other) = (began.elapsed(), other.elapsed());
        assert!(took >= Duration::from_millis(60) && took <= other + Duration::from_millis(60), "{took:?} and {other:?}");
        assert!(Awake::now() > began);
        let first = Awake::instant();
        std::thread::sleep(Duration::from_millis(60));
        let since = Awake::instant().duration_since(first);
        assert!(since >= Duration::from_millis(30), "{since:?}");
    }
}
