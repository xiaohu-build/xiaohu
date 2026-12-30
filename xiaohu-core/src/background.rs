//! One budget for the work that runs beside the game and that no frame waits
//! for (`XIAOHU_BACKGROUND_BUDGET`, off by default): making pipelines, and
//! unpacking what the title streams. It has two parts, and acts with [`FEW`] logical
//! processors or fewer.
//!
//! **What may run at the priority of the frame's threads** (`pipelines`, and `auto`).
//! The pipelines draws ask for and go without until they are there, up to four
//! threads make at that priority: half of a processor with four cores, for as long as
//! new things come into sight. With the budget [`drops_at_once`] do, two or one; the
//! background threads make the others one step below normal, as many together as
//! before. And all threads that make pipelines work during the start again, also those
//! the launcher leaves out for the sake of play.
//!
//! Tried in a model, not in the game: a frame held by the processor, four such
//! threads all the time, this very rule in it, on a PC other programs filled. On four
//! cores the slowest hundredth of the frames went from 22.3 to 18.2 ms and the mean
//! frame from 17.6 to 16.6, with 18 instead of 29 pipelines a second; on six from 17.7
//! to 17.0 and the same mean, with 28 instead of 33. A limit on those below normal
//! as well gained nothing more and cost pipelines, so there is none. In a player's
//! logs (Ryzen 5 5500, 94 stretches of 5 s of 2,300) the usual frame beside pipelines
//! being made took 6.7 ms longer, at equal draws.
//!
//! **What may run below normal at once** (`auto` alone): pipelines nobody has asked
//! for, and reads being unpacked. None of it stands before a frame's thread. But it
//! gets every processor that is free for a moment, the other half of that thread's
//! core among them: a burst of 500 reads is 150 ms of work. Counted in players' logs
//! (Ryzen 5 5600X and 5500, 3,100 stretches of 5 s in the world, at equal draws):
//! with every 100 streamed textures a second the slowest hundredth of the frames
//! took 4.3 and 6.0 ms longer, the usual frame 0.2 and 2.2. How much of that is the
//! frame's own work on what is new nobody has measured, and in the model, where the
//! other halves were taken anyway, holding the reads back gained nothing. A run on a
//! quiet PC has to show whether this part is worth anything.
//!
//! Its rule goes by the processors and by how the frames come ([`Pace`]):
//!
//! | | 12 | 8 | 6 | 4 |
//! |---|---|---|---|---|
//! | frames as long as usual: at once, of them pipelines | 3, 2 | 2, 1 | 2, 1 | 1, 1 |
//! | the usual frame takes over [`BEHIND_US`] | 2, 1 | 1, 1 | 1, 1 | 1, 1 |
//! | this frame or the last one is late | 1, 0 | 1, 0 | 1, 0 | 1, 0 |
//! | loading screen, menu, pause, the title waits for files | all | all | all | all |
//!
//! One read is always unpacked, whatever else runs, so nothing stands still. It
//! cannot hold up a frame, or a load: a frame that takes [`STANDS_US`] waits for
//! something, perhaps for this very work, and from then on there is no limit. No
//! thread waits longer than [`PATIENCE_US`] for its place, and none does while it
//! holds a lock. A pipeline a thread of the title stands for is not in the budget, nor
//! is a read the title wants in real time (the highest of its four classes; the log
//! counts them).

use std::cell::Cell;
use std::ffi::OsStr;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::few_cores::FEW;

const SWITCH: &str = "XIAOHU_BACKGROUND_BUDGET";
const ALIAS: &str = "VICTORY_BACKGROUND_BUDGET";

/// The usual frame is longer than this: the PC does not keep up with the 30
/// frames a second the title was made for.
const BEHIND_US: u32 = 36_000;
/// A frame under way for so long waits for something.
const STANDS_US: u64 = 120_000;
/// The longest a read waits for its place.
const PATIENCE_US: u64 = 40_000;
/// While frames come late no pipeline is begun that nobody asked for, but one
/// after so long: some PCs are always late.
const STARVED_US: u64 = 500_000;
/// The title asked for its files in a blocking load: it asks again after a nap
/// of 0.5 to 2.5 ms, so after so long it goes on with something else.
const WAITS_US: u64 = 20_000;
/// Frames the usual one is taken from, and those needed to call one usual.
const KEPT: usize = 64;
const ENOUGH: usize = 16;
/// Between two lines in the log.
const TELL_US: u64 = 60_000_000;

/// How the frames come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pace {
    /// Nobody sees a frame come late, or the title waits for its files.
    Free = 0,
    /// Frames of the world, as long as usual.
    Steady = 1,
    /// Likewise, but the usual one takes over [`BEHIND_US`].
    Behind = 2,
    /// This frame or the last one takes longer than usual.
    Late = 3,
}

impl Pace {
    fn of(word: u8) -> Pace {
        match word {
            1 => Pace::Steady,
            2 => Pace::Behind,
            3 => Pace::Late,
            _ => Pace::Free,
        }
    }
}

/// Places at once with `processors`, of both kinds together.
fn places(processors: usize, pace: Pace) -> usize {
    let steady = processors.div_ceil(4).max(1);
    match pace {
        Pace::Free => usize::MAX,
        Pace::Steady => steady,
        Pace::Behind => (steady - 1).max(1),
        Pace::Late => 1,
    }
}

/// Of them, for pipelines nobody asked for.
fn for_pipelines(processors: usize, pace: Pace) -> usize {
    match pace {
        Pace::Free => usize::MAX,
        Pace::Late => 0,
        _ => (places(processors, pace) - 1).max(1),
    }
}

/// Reads unpacked at once beside `making` such pipelines: what they leave, and
/// always one.
fn for_reads(processors: usize, pace: Pace, making: usize) -> usize {
    places(processors, pace).saturating_sub(making).max(1)
}

/// See [`drops_at_once`].
fn for_drops(processors: usize) -> u64 {
    if processors <= 8 { 1 } else { 2 }
}

/// How long the last frames of the world took.
struct Frames {
    took: [u32; KEPT],
    count: usize,
    late: bool,
}

impl Frames {
    const fn new() -> Self {
        Self { took: [0; KEPT], count: 0, late: false }
    }

    /// No frame of the world: the next ones are of another scene.
    fn forget(&mut self) {
        (self.count, self.late) = (0, false);
    }

    /// A frame of the world took `us`. How the next one begins, and from when on
    /// it is late (0: not known yet).
    fn step(&mut self, us: u32) -> (Pace, u32) {
        let usual = self.usual();
        self.took[self.count % KEPT] = us;
        self.count += 1;
        let Some(usual) = usual else { return (Pace::Steady, 0) };
        // Late over the usual by a seventh, 4 ms at least; over with it within
        // half of that. In between it stays what it was.
        let slack = (usual / 7).max(4_000);
        self.late = us > usual + if self.late { slack / 2 } else { slack };
        let pace = if self.late {
            Pace::Late
        } else if usual > BEHIND_US {
            Pace::Behind
        } else {
            Pace::Steady
        };
        (pace, usual + slack)
    }

    /// The median.
    fn usual(&self) -> Option<u32> {
        let n = self.count.min(KEPT);
        (n >= ENOUGH).then(|| {
            let mut sorted = self.took;
            *sorted[..n].select_nth_unstable(n / 2).1
        })
    }
}

/// What the presenting thread says, and what the workers read of it.
struct Now {
    pace: AtomicU8,
    /// When the frame under way began, and from what length on it is late.
    began: AtomicU64,
    late_from: AtomicU64,
    /// When the title last asked for files it waits for, plus one (0: never).
    asked: AtomicU64,
}

impl Now {
    const fn new() -> Self {
        Self {
            pace: AtomicU8::new(Pace::Free as u8),
            began: AtomicU64::new(0),
            late_from: AtomicU64::new(0),
            asked: AtomicU64::new(0),
        }
    }

    fn at(&self, now: u64) -> Pace {
        let pace = Pace::of(self.pace.load(Relaxed));
        if pace == Pace::Free {
            return pace;
        }
        let under_way = now.saturating_sub(self.began.load(Relaxed));
        let asked = self.asked.load(Relaxed);
        if under_way >= STANDS_US || (asked != 0 && (now + 1).saturating_sub(asked) < WAITS_US) {
            return Pace::Free;
        }
        let late_from = self.late_from.load(Relaxed);
        if late_from != 0 && under_way > late_from { Pace::Late } else { pace }
    }
}

/// Reads being unpacked in a place of the budget. No frame's thread comes here.
struct Gate {
    at_work: Mutex<usize>,
    left: Condvar,
}

impl Gate {
    const fn new() -> Self {
        Self { at_work: Mutex::new(0), left: Condvar::new() }
    }

    /// Goes in once fewer than `room` (at that moment) are at work, or after
    /// [`PATIENCE_US`]. How long that took, in microseconds.
    fn enter(&self, room: impl Fn(u64) -> usize) -> u64 {
        let began = now_us();
        let mut waited = 0;
        let mut at_work = self.at_work.lock().unwrap_or_else(|e| e.into_inner());
        while *at_work >= room(began + waited) && waited < PATIENCE_US {
            let rest = Duration::from_micros(PATIENCE_US - waited);
            at_work = self.left.wait_timeout(at_work, rest).unwrap_or_else(|e| e.into_inner()).0;
            waited = now_us().saturating_sub(began).max(1);
        }
        *at_work += 1;
        waited
    }

    fn leave(&self) {
        *self.at_work.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        self.left.notify_one();
    }
}

static NOW: Now = Now::new();
/// Pipelines nobody asked for that are being made, and when one was begun last.
static MAKING: AtomicUsize = AtomicUsize::new(0);
static BEGUN: AtomicU64 = AtomicU64::new(0);
static GATE: Gate = Gate::new();

/// For the log: frames by [`Pace`], reads that waited for a place, their time and
/// the longest, those that went without one, and how often a thread found no
/// place for a pipeline.
static FRAMES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static READS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static NO_PLACE: AtomicU64 = AtomicU64::new(0);
/// Reads begun in play, by the title's class: low, normal, high, real time.
static CLASSES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn now_us() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// Which parts are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    /// What may run at the priority of the frame's threads.
    Pipelines,
    /// What may run below it at once, too.
    All,
}

fn asked(value: Option<&OsStr>) -> Option<Scope> {
    let word = value.and_then(OsStr::to_str).map(crate::switch::unquoted).unwrap_or("");
    match crate::switch::match_word(word, &["auto", "pipelines"]) {
        Some("pipelines") => Some(Scope::Pipelines),
        Some(_) => Some(Scope::All),
        None => crate::switch::value_on(SWITCH, value).then_some(Scope::All),
    }
}

/// The processors the budget goes by, and what it is for; `None`: no budget,
/// everything as before.
fn found() -> Option<(usize, Scope)> {
    static FOUND: OnceLock<Option<(usize, Scope)>> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let value = [SWITCH, ALIAS].iter().filter_map(std::env::var_os).find(|v| !v.is_empty());
        let scope = asked(value.as_deref())?;
        let processors = crate::few_cores::usable();
        let acts = (1..=FEW).contains(&processors);
        tracing::info!(
            processors,
            acts,
            ?scope,
            at_once = places(processors.max(1), Pace::Steady),
            of_them_pipelines = for_pipelines(processors.max(1), Pace::Steady),
            "background budget: on ({SWITCH}; with more than {FEW} processors it changes nothing)"
        );
        acts.then_some((processors, scope))
    })
}

fn processors() -> Option<usize> {
    found().map(|(processors, _)| processors)
}

/// The same where the work below normal has places too.
fn processors_with_places() -> Option<usize> {
    found().and_then(|(processors, scope)| (scope == Scope::All).then_some(processors))
}

/// Whether there is a budget in this run.
pub fn on() -> bool {
    processors().is_some()
}

/// The title presented a frame that took `took_us`. `free`: nobody sees it come
/// late (no world on the screen, a menu, a pause, or the title holds the game for
/// its streaming). On the presenting thread alone.
pub fn presented(took_us: u64, free: bool) {
    static STATE: Mutex<(Frames, u64)> = Mutex::new((Frames::new(), 0));
    if !on() {
        return;
    }
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let (frames, told) = &mut *state;
    let now = now_us();
    let (pace, late_from) = if free {
        frames.forget();
        (Pace::Free, 0)
    } else {
        frames.step(took_us.min(u64::from(u32::MAX)) as u32)
    };
    NOW.began.store(now, Relaxed);
    NOW.late_from.store(u64::from(late_from), Relaxed);
    NOW.pace.store(pace as u8, Relaxed);
    FRAMES[pace as usize].fetch_add(1, Relaxed);
    if now.saturating_sub(*told) >= TELL_US {
        *told = now;
        tell(frames.usual());
    }
}

fn tell(usual: Option<u32>) {
    let [free, steady, behind, late] = [0, 1, 2, 3].map(|i| FRAMES[i].load(Relaxed));
    let [reads, us, longest, without] = [0, 1, 2, 3].map(|i| READS[i].load(Relaxed));
    let classes = [0, 1, 2, 3].map(|i| CLASSES[i].load(Relaxed));
    tracing::info!(
        usual_ms = usual.unwrap_or(0) / 1_000,
        frames_free = free,
        frames_steady = steady,
        frames_behind = behind,
        frames_late = late,
        reads_in_play_by_class = ?classes,
        reads_that_waited = reads,
        waited_ms = us / 1_000,
        longest_us = longest,
        went_without_a_place = without,
        no_place_for_a_pipeline = NO_PLACE.load(Relaxed),
        "background budget: since the start"
    );
}

/// The title asks for files and does nothing else until they are there.
pub fn title_waits() {
    if on() {
        NOW.asked.store(now_us() + 1, Relaxed);
    }
}

/// So many pipelines are under way in places of the budget. Under their queue's
/// lock, whenever that has changed.
pub fn pipelines_under_way(making: usize) {
    if on() {
        MAKING.store(making, Relaxed);
    }
}

/// The most that may be. Under the same lock.
pub fn pipelines_at_once(making: usize) -> usize {
    let Some(processors) = processors_with_places() else { return usize::MAX };
    let now = now_us();
    let most = for_pipelines(processors, NOW.at(now));
    if most == 0 && making == 0 && now.saturating_sub(BEGUN.load(Relaxed)) >= STARVED_US {
        return 1;
    }
    most
}

/// One was begun, and `making` are under way now. Under the same lock.
pub fn pipeline_begun(making: usize) {
    if on() {
        BEGUN.store(now_us(), Relaxed);
        pipelines_under_way(making);
    }
}

/// A thread wanted to begin one and found no place: when it looks again.
pub fn no_place(making: usize) -> Duration {
    NO_PLACE.fetch_add(1, Relaxed);
    // Whoever makes one takes the next itself.
    Duration::from_millis(if making == 0 { 15 } else { 50 })
}

/// How many pipelines whose draws go without them may be made at once in play at the
/// priority of the frame's threads; `None`: as many as there are threads for it.
pub fn drops_at_once() -> Option<u64> {
    processors().map(for_drops)
}

/// The title's highest class of reads: it wants them in real time.
const REAL_TIME: usize = 3;

thread_local! {
    /// The title wants the read of this thread in real time.
    static FIRST: Cell<bool> = const { Cell::new(false) };
    /// Microseconds this read has waited for a place so far.
    static WAITED: Cell<u64> = const { Cell::new(0) };
}

/// From here on this thread works at a read of the title's `class`.
pub fn read_begins(class: usize) {
    if on() {
        FIRST.set(class >= REAL_TIME);
        WAITED.set(0);
        if NOW.at(now_us()) != Pace::Free {
            CLASSES[class.min(REAL_TIME)].fetch_add(1, Relaxed);
        }
    }
}

/// How long the read of this thread has waited for a place: no work of its own.
pub fn read_waited() -> Duration {
    Duration::from_micros(WAITED.get())
}

/// A place for the time a read is unpacked, until it is dropped.
#[must_use = "the place is given back when this is dropped"]
pub struct Place {
    counted: bool,
}

impl Drop for Place {
    fn drop(&mut self) {
        if self.counted {
            GATE.leave();
        }
    }
}

/// Waits for a place to unpack a read in, [`PATIENCE_US`] at most. Never call it
/// with a lock held, nor with a place in hand.
pub fn unpack() -> Place {
    let Some(processors) = processors_with_places().filter(|_| !FIRST.get()) else {
        return Place { counted: false };
    };
    if NOW.at(now_us()) == Pace::Free {
        return Place { counted: false };
    }
    let waited = GATE.enter(|now| for_reads(processors, NOW.at(now), MAKING.load(Relaxed)));
    if waited > 0 {
        note_wait(waited);
    }
    Place { counted: true }
}

fn note_wait(waited: u64) {
    WAITED.set(WAITED.get() + waited);
    READS[0].fetch_add(1, Relaxed);
    READS[1].fetch_add(waited, Relaxed);
    READS[2].fetch_max(waited, Relaxed);
    READS[3].fetch_add(u64::from(waited >= PATIENCE_US), Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACES: [Pace; 4] = [Pace::Free, Pace::Steady, Pace::Behind, Pace::Late];

    #[test]
    fn the_table_of_the_module() {
        let row = |pace| [12, 8, 6, 4].map(|p| (places(p, pace), for_pipelines(p, pace)));
        assert_eq!(row(Pace::Steady), [(3, 2), (2, 1), (2, 1), (1, 1)]);
        assert_eq!(row(Pace::Behind), [(2, 1), (1, 1), (1, 1), (1, 1)]);
        assert_eq!(row(Pace::Late), [(1, 0); 4]);
        assert_eq!(row(Pace::Free), [(usize::MAX, usize::MAX); 4]);
    }

    #[test]
    fn a_read_always_has_a_place_and_less_the_worse_the_frames_come() {
        for processors in 1..=FEW {
            for making in 0..=16 {
                let of = |pace| for_reads(processors, pace, making);
                for pace in PACES {
                    assert!(of(pace) >= 1, "{processors} {pace:?} {making}");
                }
                assert!(of(Pace::Free) > 1_000);
                assert!(of(Pace::Steady) >= of(Pace::Behind) && of(Pace::Behind) >= of(Pace::Late));
            }
            assert!(for_pipelines(processors, Pace::Behind) >= 1, "they are made in the end");
            assert!((1..=2).contains(&for_drops(processors)));
        }
    }

    /// `n` frames of `ms`; what the last one said.
    fn play(frames: &mut Frames, n: usize, ms: f64) -> (Pace, u32) {
        let mut last = (Pace::Steady, 0);
        for _ in 0..n {
            last = frames.step((ms * 1e3) as u32);
        }
        last
    }

    #[test]
    fn a_frame_is_late_against_the_usual_one() {
        let mut frames = Frames::new();
        assert_eq!(play(&mut frames, ENOUGH, 22.0), (Pace::Steady, 0), "nothing is usual yet");
        assert_eq!(play(&mut frames, 1, 22.0), (Pace::Steady, 26_000));
        assert_eq!(play(&mut frames, 1, 25.9).0, Pace::Steady);
        assert_eq!(play(&mut frames, 1, 26.1).0, Pace::Late);
        assert_eq!(play(&mut frames, 1, 24.5).0, Pace::Late, "not over with it");
        assert_eq!(play(&mut frames, 1, 23.9).0, Pace::Steady);
        assert_eq!(play(&mut frames, 1, 24.5).0, Pace::Steady);
        // A slower scene is the usual one after half a second or two.
        play(&mut frames, KEPT, 43.0);
        assert_eq!(play(&mut frames, 1, 43.0), (Pace::Behind, 49_142));
        assert_eq!(play(&mut frames, 1, 49.2).0, Pace::Late);
        frames.forget();
        assert_eq!(play(&mut frames, 1, 90.0), (Pace::Steady, 0), "another scene");
    }

    #[test]
    fn a_frame_under_way_is_late_before_it_ends_and_free_once_it_stands() {
        let now = Now::new();
        assert_eq!(now.at(5_000_000), Pace::Free, "before the first world");
        now.pace.store(Pace::Steady as u8, Relaxed);
        now.began.store(1_000_000, Relaxed);
        assert_eq!(now.at(1_000_000 + STANDS_US - 1), Pace::Steady, "nothing is usual yet");
        now.late_from.store(26_000, Relaxed);
        assert_eq!(now.at(1_026_000), Pace::Steady);
        assert_eq!(now.at(1_026_001), Pace::Late);
        assert_eq!(now.at(1_000_000 + STANDS_US - 1), Pace::Late);
        assert_eq!(now.at(1_000_000 + STANDS_US), Pace::Free, "it waits for something");
        // The title asks for files in a blocking load: nothing is held back.
        now.asked.store(1_010_001, Relaxed);
        assert_eq!(now.at(1_029_999), Pace::Free);
        assert_eq!(now.at(1_030_000), Pace::Late);
        now.pace.store(Pace::Late as u8, Relaxed);
        assert_eq!(now.at(1_000_500), Pace::Free, "asked a moment ago, by another clock");
        now.asked.store(0, Relaxed);
        assert_eq!(now.at(1_000_500), Pace::Late);
    }

    /// `threads` readers with `items` reads of `work` each, `room` at once: the most at
    /// work together, and the longest wait.
    fn burst(threads: usize, items: usize, work: Duration, room: usize) -> (usize, u64) {
        let gate = Gate::new();
        let (at_work, most, longest) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicU64::new(0));
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    for _ in 0..items {
                        longest.fetch_max(gate.enter(|_| room), Relaxed);
                        most.fetch_max(at_work.fetch_add(1, Relaxed) + 1, Relaxed);
                        std::thread::sleep(work);
                        at_work.fetch_sub(1, Relaxed);
                        gate.leave();
                    }
                });
            }
        });
        assert_eq!(*gate.at_work.lock().unwrap(), 0);
        (most.into_inner(), longest.into_inner())
    }

    #[test]
    fn no_more_than_there_is_room_for_and_nobody_waits_past_their_patience() {
        assert!(burst(12, 1, Duration::from_micros(200), usize::MAX).1 == 0, "nobody waits");
        for room in [1, 2, 3] {
            // Short reads: the line is through long before anybody loses patience.
            let (most, longest) = burst(6, 2, Duration::from_micros(300), room);
            assert!(most <= room || longest >= PATIENCE_US, "{room}: {most} at once");
        }
        // Reads that do not end before all have begun: the others go on without a place.
        let gate = Gate::new();
        let (inside, longest) = (AtomicUsize::new(0), AtomicU64::new(0));
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    longest.fetch_max(gate.enter(|_| 1), Relaxed);
                    inside.fetch_add(1, Relaxed);
                    while inside.load(Relaxed) < 4 {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    gate.leave();
                });
            }
        });
        assert!(longest.into_inner() >= PATIENCE_US);
        assert_eq!(*gate.at_work.lock().unwrap(), 0);
    }

    #[test]
    fn a_reader_goes_on_as_soon_as_there_is_no_limit_any_more() {
        let gate = Gate::new();
        gate.enter(|_| 1);
        // The second one waits; while it does, the title comes to a loading screen.
        let began = now_us();
        let waited = gate.enter(|now| if now >= began + PATIENCE_US / 2 { usize::MAX } else { 1 });
        assert!(waited > 0 && waited < 20 * PATIENCE_US, "{waited}");
        assert_eq!(*gate.at_work.lock().unwrap(), 2);
    }

    #[test]
    fn the_word_is_auto_or_pipelines_and_off_words_are_off() {
        let of = |word: &str| asked(Some(OsStr::new(word)));
        for on in ["auto", " AUTO ", "\"auto\"", "1", "on"] {
            assert_eq!(of(on), Some(Scope::All), "{on:?}");
        }
        assert_eq!(of(" Pipelines"), Some(Scope::Pipelines));
        for off in ["", "0", "off", "no", "\"0\""] {
            assert_eq!(of(off), None, "{off:?}");
        }
        assert_eq!(asked(None), None);
        assert_eq!(SWITCH.strip_prefix("XIAOHU_"), ALIAS.strip_prefix("VICTORY_"));
    }
}
