//! How many processors this process may use.
//!
//! `std::thread::available_parallelism` counts all of the PC's on Windows, also where the process is held to some of them: by its affinity (a player's
//! tool, a launcher, a test of ours for a smaller processor) or by a wish for processor sets (the same tools, and the menu's row `cores`). Whoever decides how
//! many threads there are to be, or how high they stand, asks here.
use std::ffi::c_void;

/// A processor as Windows counts them: the name its wishes go by, where it is, and how fast its kind is (the higher the faster).
#[derive(Clone, Copy, Debug, PartialEq)]
struct One {
    id: u32,
    group: u16,
    number: u8,
    core: u8,
    class: u8,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessAffinityMask(process: *mut c_void, own: *mut usize, whole: *mut usize) -> i32;
    fn GetProcessDefaultCpuSets(process: *mut c_void, ids: *mut u32, room: u32, count: *mut u32) -> i32;
    fn GetSystemCpuSetInformation(at: *mut c_void, room: u32, bytes: *mut u32, process: *mut c_void, flags: u32) -> i32;
}

/// All that this process may use. At least one. (Not remembered here: a process may be held later.)
pub fn usable() -> usize {
    now()[0]
}

/// Those of them of the fastest kind there is among them: all, but for a processor with two kinds of cores.
pub fn fast() -> usize {
    now()[1]
}

/// On how many cores the fast ones are: half as many where each has two threads.
pub fn fast_cores() -> usize {
    now()[2]
}

/// Windows' names of the fast ones, for a wish of a thread's ("run there"); none where all that this process may use are of one kind.
pub fn fast_ones() -> Vec<u32> {
    fast_among(&every(), held(), &wished())
}

fn now() -> [usize; 3] {
    let all = std::thread::available_parallelism().map_or(1, |n| n.get());
    count(all, &every(), held(), &wished())
}

/// The mask of a process that is held to some of a group's processors; none if it is not.
fn held() -> Option<usize> {
    let (mut own, mut whole) = (0usize, 0usize);
    // SAFETY: this process, and room for both answers.
    let said = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut own, &mut whole) } != 0;
    (said && own != 0 && own != whole).then_some(own)
}

/// The names of the processors this process keeps to by a wish; none without one.
fn wished() -> Vec<u32> {
    let mut count = 0u32;
    // SAFETY: this process, and as much room as is said. (Without room the call only says how many there are.)
    unsafe {
        GetProcessDefaultCpuSets(GetCurrentProcess(), std::ptr::null_mut(), 0, &mut count);
        let mut ids = vec![0u32; count as usize];
        if count == 0 || GetProcessDefaultCpuSets(GetCurrentProcess(), ids.as_mut_ptr(), count, &mut count) == 0 {
            return Vec::new();
        }
        ids.truncate(count as usize);
        ids
    }
}

/// This PC's processors; none if Windows does not say.
fn every() -> Vec<One> {
    let mut bytes = 0u32;
    // SAFETY: this process, and as much room as is said, in whole words of eight bytes.
    let words = unsafe {
        GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut bytes, GetCurrentProcess(), 0);
        let mut words = vec![0u64; (bytes as usize).div_ceil(8)];
        if bytes == 0 || GetSystemCpuSetInformation(words.as_mut_ptr().cast(), bytes, &mut bytes, GetCurrentProcess(), 0) == 0 {
            return Vec::new();
        }
        words
    };
    let text: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).take(bytes as usize).collect();
    entries(&text)
}

/// `SYSTEM_CPU_SET_INFORMATION`, one after the other: its size, its kind (0), and then its name, group, number, core, last cache, node and class.
fn entries(mut text: &[u8]) -> Vec<One> {
    let word = |at: &[u8]| u32::from_le_bytes([at[0], at[1], at[2], at[3]]);
    let mut all = Vec::new();
    while text.len() >= 20 {
        let size = word(text) as usize;
        if !(20..=text.len()).contains(&size) {
            break;
        }
        if word(&text[4..]) == 0 {
            all.push(One { id: word(&text[8..]), group: u16::from_le_bytes([text[12], text[13]]), number: text[14], core: text[15], class: text[18] });
        }
        text = &text[size..];
    }
    all
}

/// Of `every` one, those in the mask and among the wished.
fn may_use<'a>(every: &'a [One], mask: Option<usize>, wished: &[u32]) -> Vec<&'a One> {
    let masked = |one: &&One| mask.is_none_or(|mask| one.group == 0 && one.number < 64 && mask >> one.number & 1 != 0);
    every.iter().filter(masked).filter(|one| wished.is_empty() || wished.contains(&one.id)).collect()
}

/// The names of the fast ones of these; none if there are no others beside them.
fn fast_among(every: &[One], mask: Option<usize>, wished: &[u32]) -> Vec<u32> {
    let may = may_use(every, mask, wished);
    let best = may.iter().map(|one| one.class).max();
    let fast: Vec<u32> = may.iter().filter(|one| Some(one.class) == best).map(|one| one.id).collect();
    if fast.len() == may.len() { Vec::new() } else { fast }
}

/// Of `every` one, `all` in number, those in the mask and among the wished; of these the fast ones; and the cores these are on.
fn count(all: usize, every: &[One], mask: Option<usize>, wished: &[u32]) -> [usize; 3] {
    let may = may_use(every, mask, wished);
    if may.is_empty() {
        // (Windows says nothing of them, or a wish that no longer fits: then it goes by the mask.)
        let n = mask.map_or(all, |mask| (mask.count_ones() as usize).min(all)).max(1);
        // (Of its cores nobody knows then. Two threads on each is what most have.)
        return [n, n, n.div_ceil(2)];
    }
    let best = may.iter().map(|one| one.class).max();
    let fast: Vec<_> = may.iter().filter(|one| Some(one.class) == best).collect();
    let cores: std::collections::BTreeSet<_> = fast.iter().map(|one| (one.group, one.core)).collect();
    [may.len(), fast.len(), cores.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many of the fast kind, two on each core, then so many of the other with a core each. (Windows names a core by its first processor.)
    fn pc(fast: usize, slow: usize) -> Vec<One> {
        (0..fast + slow).map(|n| One { id: 256 + n as u32, group: 0, number: n as u8, core: (if n < fast { n & !1 } else { n }) as u8, class: u8::from(n < fast && slow > 0) }).collect()
    }

    #[test]
    fn a_process_that_is_held_has_fewer() {
        let of = |mask, wished: &[u32]| count(16, &pc(16, 0), mask, wished);
        assert_eq!([of(None, &[]), of(Some(0xFFF), &[]), of(Some(0x5555), &[])], [[16, 16, 8], [12, 12, 6], [8; 3]]);
        // By a wish, by both, and by a wish for what the mask does not have.
        let first: Vec<u32> = (256..264).collect();
        assert_eq!([of(None, &first), of(Some(0xFF0), &first), of(Some(0xF000), &first)], [[8, 8, 4], [4, 4, 2], [4, 4, 2]]);
    }

    #[test]
    fn where_windows_says_nothing_it_goes_by_the_mask() {
        assert_eq!([count(16, &[], None, &[]), count(16, &[], Some(0xFFF), &[]), count(0, &[], None, &[])], [[16, 16, 8], [12, 12, 6], [1; 3]]);
    }

    #[test]
    fn slow_cores_count_and_are_no_fast_ones() {
        // Six fast cores of two threads with four, and with eight, slow ones.
        assert_eq!([count(16, &pc(12, 4), None, &[]), count(20, &pc(12, 8), None, &[])], [[16, 12, 6], [20, 12, 6]]);
        // Held to the slow ones alone: these are its best.
        assert_eq!(count(16, &pc(12, 4), Some(0xF000), &[]), [4; 3]);
    }

    #[test]
    fn the_fast_ones_have_names_only_beside_slow_ones() {
        // Eight fast cores of one thread each, not in a row, among sixteen slow ones.
        let is_fast = |n: u32| matches!(n, 0..2 | 10..14 | 22..24);
        let mixed: Vec<One> = (0..24).map(|n| One { id: 256 + n, group: 0, number: n as u8, core: n as u8, class: u8::from(is_fast(n)) }).collect();
        assert_eq!(fast_among(&mixed, None, &[]), [256, 257, 266, 267, 268, 269, 278, 279]);
        assert_eq!(count(24, &mixed, None, &[]), [24, 8, 8]);
        // Held to some of both, by a mask and by a wish; and to one kind alone, where there is nothing to choose.
        assert_eq!(fast_among(&mixed, Some(0xF), &[]), [256, 257]);
        assert_eq!(fast_among(&mixed, None, &[257, 258]), [257]);
        assert!(fast_among(&mixed, Some(0b11), &[]).is_empty() && fast_among(&mixed, Some(0xFC), &[]).is_empty());
        assert!(fast_among(&pc(16, 0), None, &[]).is_empty() && fast_among(&[], None, &[]).is_empty());
    }

    #[test]
    fn entries_are_read_by_their_own_length() {
        let one = |id: u32, kind: u32, number: u8, class: u8| {
            let mut e = vec![0u8; 32];
            e[..4].copy_from_slice(&32u32.to_le_bytes());
            e[4..8].copy_from_slice(&kind.to_le_bytes());
            e[8..12].copy_from_slice(&id.to_le_bytes());
            (e[14], e[15], e[18]) = (number, number & !1, class);
            e
        };
        // One of another kind is passed over, and one that is cut short ends it.
        let text = [one(256, 0, 0, 1), one(9, 5, 7, 7), one(257, 0, 3, 0), one(258, 0, 2, 0)[..30].to_vec()].concat();
        assert_eq!(entries(&text), [One { id: 256, group: 0, number: 0, core: 0, class: 1 }, One { id: 257, group: 0, number: 3, core: 2, class: 0 }]);
    }

    #[test]
    fn this_pc_has_some() {
        let [all, fast, cores] = now();
        assert!(1 <= cores && cores <= fast && fast <= all && all <= std::thread::available_parallelism().unwrap().get());
    }
}
