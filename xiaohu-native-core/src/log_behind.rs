//! The log's lines written behind the game: whoever says something puts it into a queue, and a thread of its own writes it.
//!
//! One write to the log's file or to the launcher's pipe can stand still for 30 to 100 ms, and the thread that ends the frames says most of what is in
//! it. (12-23: eleven frames of 33 to 107 ms in one run, each with that gap between two lines.) Until [`go`] every line is written at once, as before.
//! An error is waited for, with all that waits before it: something may end the program next. But only for [`SOON`]: with a busy disk one write can take half
//! a second, and whoever says it may be a thread the frame waits for. A warning is not waited for: the thread is told of it at once, as of every line, and
//! whoever ends the program or reports why it ends has all written first ([`written`]), and from then on every line at once again ([`stop`]).
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use tracing::{Level, Metadata};
use tracing_subscriber::fmt::MakeWriter;

/// More than this does not wait: whoever reads the log has stopped.
const MOST: usize = 16 << 20;
/// So long somebody who writes himself waits for the thread that is at it. (It may have ended, or stand still for good.)
const PATIENCE: Duration = Duration::from_millis(500);
/// So much longer all who ask for everything to be written wait together for the log's file: the last lines say why the program ends, and the thread may be in
/// the middle of a write a busy disk takes its time with. (Together, for whoever ends asks several times, and a disk that is gone never answers.)
pub(crate) const AT_THE_END: Duration = Duration::from_secs(3);
/// So long somebody who says an error waits until the thread has written it.
const SOON: Duration = Duration::from_millis(50);

/// Where lines go, and those not written yet.
pub(crate) struct Behind {
    to: Mutex<Box<dyn Write + Send>>,
    waits: Mutex<Waits>,
    more: Condvar,
    /// Some were written.
    done: Condvar,
    /// A thread writes them.
    goes: AtomicBool,
    /// What is left of [`AT_THE_END`] here, in milliseconds. (Of its own: a pipe nobody reads any more takes nothing from the file.)
    at_the_end: AtomicU64,
    /// It is what is read when the program has ended: the log's file, not the launcher's pipe. Only there an error is waited for ([`SOON`]).
    lasts: bool,
}

#[derive(Default)]
struct Waits {
    lines: Vec<u8>,
    /// How many were said so far, and how many of those are written.
    said: u64,
    written: u64,
}

static ALL: Mutex<Vec<&'static Behind>> = Mutex::new(Vec::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The lock, unless it takes too long.
fn patient<T>(m: &Mutex<T>, most: Duration) -> Option<MutexGuard<'_, T>> {
    let began = Instant::now();
    loop {
        match m.try_lock() {
            Ok(held) => return Some(held),
            Err(TryLockError::Poisoned(held)) => return Some(held.into_inner()),
            Err(TryLockError::WouldBlock) if began.elapsed() >= most => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(1)),
        }
    }
}

impl Behind {
    /// One for the whole of the program. `at_the_end`: so much longer than usual its last lines are waited for; nought: nobody
    /// reads them after the end.
    pub(crate) fn new(to: impl Write + Send + 'static, at_the_end: Duration) -> &'static Behind {
        let new: &'static Behind = Box::leak(Box::new(Behind {
            to: Mutex::new(Box::new(to)),
            waits: Mutex::default(),
            more: Condvar::new(),
            done: Condvar::new(),
            goes: AtomicBool::new(false),
            at_the_end: AtomicU64::new(at_the_end.as_millis() as u64),
            lasts: !at_the_end.is_zero(),
        }));
        lock(&ALL).push(new);
        new
    }

    /// Writes what waits, in its order: whoever writes holds `to` from before it takes the lines. `most`: so long it waits for that. Whether it got there.
    fn write_out(&self, most: Duration) -> bool {
        let Some(mut to) = patient(&self.to, most) else { return false };
        let Some((lines, said)) = patient(&self.waits, PATIENCE).map(|mut waits| (std::mem::take(&mut waits.lines), waits.said)) else { return false };
        let _ = to.write_all(&lines).and_then(|()| to.flush());
        if let Some(mut waits) = patient(&self.waits, PATIENCE) {
            waits.written = waits.written.max(said);
        }
        self.done.notify_all();
        true
    }

    fn work(&self) {
        loop {
            drop(self.more.wait_while(lock(&self.waits), |waits| waits.lines.is_empty()));
            self.write_out(PATIENCE);
        }
    }
}

/// For one line.
pub(crate) struct Line {
    to: &'static Behind,
    /// It is waited for ([`SOON`]).
    waited: bool,
}

/// Whether whoever says a line of this level waits for it to be written.
fn waited(level: Level) -> bool {
    level == Level::ERROR
}

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let said = {
            let mut waits = lock(&self.to.waits);
            // (One there is no room for is not waited for.)
            if waits.lines.len() + bytes.len() <= MOST {
                waits.lines.extend_from_slice(bytes);
                waits.said += 1;
                waits.said
            } else {
                0
            }
        };
        if !self.to.goes.load(Relaxed) {
            self.to.write_out(PATIENCE);
            return Ok(bytes.len());
        }
        self.to.more.notify_one();
        if self.waited {
            drop(self.to.done.wait_timeout_while(lock(&self.to.waits), SOON, |waits| waits.written < said));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for &'static Behind {
    type Writer = Line;

    fn make_writer(&'a self) -> Line {
        Line { to: self, waited: false }
    }

    fn make_writer_for(&'a self, of: &Metadata<'_>) -> Line {
        Line { to: self, waited: self.lasts && waited(*of.level()) }
    }
}

/// From now on lines are written behind whoever says them.
pub fn go() {
    for &of in lock(&ALL).iter() {
        if !of.goes.load(Relaxed) {
            of.goes.store(std::thread::Builder::new().name("log".into()).spawn(move || of.work()).is_ok(), Relaxed);
        }
    }
}

/// From now on whoever says something writes it himself again: the other threads are about to end.
pub fn stop() {
    if let Some(all) = patient(&ALL, PATIENCE) {
        all.iter().for_each(|of| of.goes.store(false, Relaxed));
    }
    written();
}

/// Everything said so far is written when this comes back. For whoever ends the program, or reports why it ends.
pub fn written() {
    // (Nobody else waits for the list meanwhile.)
    let Some(all) = patient(&ALL, PATIENCE).map(|all| all.clone()) else { return };
    // (The log's file comes first: it was the first to be made.)
    for of in all.iter() {
        let (left, began) = (of.at_the_end.load(Relaxed), Instant::now());
        if !of.write_out(PATIENCE + Duration::from_millis(left)) {
            of.at_the_end.store(left.saturating_sub(began.elapsed().as_millis() as u64), Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Takes its time with every write.
    struct Slow(Arc<Mutex<Vec<u8>>>, Duration);

    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            std::thread::sleep(self.1);
            lock(&self.0).extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn who_says_something_does_not_wait_for_the_file() {
        const SLOW: Duration = Duration::from_millis(60);
        let there = Arc::new(Mutex::new(Vec::new()));
        let to = Behind::new(Slow(there.clone(), SLOW), AT_THE_END);
        let say = |text: &str, waited| {
            let began = Instant::now();
            Line { to, waited }.write_all(text.as_bytes()).unwrap();
            began.elapsed()
        };
        let read = || String::from_utf8(lock(&there).clone()).unwrap();
        // Before it goes a line is there when it is said.
        assert!(say("a", false) >= SLOW);
        assert_eq!(read(), "a");
        go();
        let took: Duration = ["b", "c", "d"].map(|text| say(text, false)).iter().sum();
        assert!(took < SLOW, "{took:?}");
        // Whoever ends the program has all of it written first.
        say("e", false);
        written();
        assert_eq!(read(), "abcde");
        say("f", false);
        written();
        assert_eq!(read(), "abcdef");
        // And by itself.
        say("g", false);
        let began = Instant::now();
        while read() != "abcdefg" && began.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(read(), "abcdefg");
    }

    /// 28 Dec 2026: with a busy disk one write took 511 ms.
    #[test]
    fn nobody_stands_for_a_busy_disk() {
        assert_eq!([Level::ERROR, Level::WARN, Level::INFO].map(waited), [true, false, false]);
        let say = |to, waited| {
            let began = Instant::now();
            Line { to, waited }.write_all(b"x").unwrap();
            began.elapsed()
        };
        let there = Arc::new(Mutex::new(Vec::new()));
        // A disk as usual: an error is there when whoever said it goes on.
        // (Not by [`go`]: that would send another test's behind as well.)
        let goes = |of: &'static Behind| {
            of.goes.store(true, Relaxed);
            std::thread::spawn(move || of.work());
        };
        let quick = Behind::new(Slow(there.clone(), Duration::from_millis(1)), AT_THE_END);
        goes(quick);
        for n in 1..=5 {
            let took = say(quick, true);
            assert!(lock(&there).len() == n || took >= SOON, "{took:?}");
        }
        // A busy one: an error is waited for a moment, a warning not at all, and both get there.
        const BUSY: Duration = Duration::from_millis(400);
        let there = Arc::new(Mutex::new(Vec::new()));
        let busy = Behind::new(Slow(there.clone(), BUSY), AT_THE_END);
        goes(busy);
        let took = [say(busy, false), say(busy, true)];
        assert!(took[0] < BUSY / 2 && took[1] >= SOON && took[1] < BUSY / 2, "{took:?}");
        let began = Instant::now();
        while lock(&there).len() < 2 && began.elapsed() < 10 * BUSY {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(lock(&there).len(), 2);
    }

    #[test]
    fn the_last_lines_are_waited_for_longer_than_a_busy_disk_takes() {
        const BUSY: Duration = Duration::from_millis(800);
        let there = Arc::new(Mutex::new(Vec::new()));
        let of = Behind::new(Slow(there.clone(), BUSY), AT_THE_END);
        of.goes.store(true, Relaxed);
        std::thread::spawn(move || of.work());
        Line { to: of, waited: false }.write_all(b"a").unwrap();
        // (The thread is at it, longer than others have patience.)
        std::thread::sleep(Duration::from_millis(50));
        Line { to: of, waited: true }.write_all(b"b").unwrap();
        written();
        assert_eq!(*lock(&there), b"ab");
    }

    /// Every panic asks for all to be written, also one the game goes on after.
    #[test]
    fn a_pipe_nobody_reads_takes_nothing_from_the_file() {
        let there = Arc::new(Mutex::new(Vec::new()));
        let file = Behind::new(Slow(there.clone(), Duration::from_millis(1)), AT_THE_END);
        let pipe = Behind::new(Slow(Arc::default(), Duration::from_secs(3)), Duration::ZERO);
        pipe.goes.store(true, Relaxed);
        std::thread::spawn(move || pipe.work());
        Line { to: pipe, waited: false }.write_all(b"a").unwrap();
        std::thread::sleep(Duration::from_millis(50));
        written();
        assert_eq!([file, pipe].map(|of| of.at_the_end.load(Relaxed)), [AT_THE_END.as_millis() as u64, 0]);
    }
}
