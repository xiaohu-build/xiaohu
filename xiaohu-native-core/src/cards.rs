//! Which of a PC's graphics cards is asked first, for all who ask: `xiaohu-native.exe`, which looks whether one can draw the game and makes the programs
//! for it, the process that compiles, and the game itself.
//!
//! This version is for NVIDIA's cards, and a laptop has another one beside: the small one in its processor, which Windows, the maker's power plan or the
//! player's own choice for this program may put first. It can do all that is asked of it on newer ones, and was taken then, and the start ended with "not
//! ready for Radeon cards yet" on a PC with an NVIDIA card; and what is asked once for a whole run was asked of the wrong one. So NVIDIA's come first
//! wherever they stand, and nothing is asked of the others unless there is none.

/// Lets any card in, for those who try it: they stand as Windows has them then.
pub const ANY: &str = "XIAOHU_NATIVE_ANY_CARD";

/// Whether [`ANY`] is on.
pub fn any() -> bool {
    crate::switch::on(ANY)
}

/// Lets a card be chosen that has next to nothing of its own beside a real one: the small one in the processor, for our own tries on it. In no player's
/// file, and alone it chooses nothing: the card has to be named as well.
pub const SMALL: &str = "XIAOHU_NATIVE_SMALL_CARD";

/// The memory a card has to have of its own to be chosen beside others that have as much.
pub fn enough() -> u64 {
    enough_with(crate::switch::on(SMALL))
}

fn enough_with(small: bool) -> u64 {
    if small { 0 } else { 2 << 30 }
}

/// Puts the cards this version is for before the others; among both the order stays as it was, Windows' own.
pub fn ours_first<T>(cards: &mut [T], any: bool, is_ours: impl Fn(&T) -> bool) {
    if !any {
        cards.sort_by_key(|card| !is_ours(card));
    }
}

/// Whether NVIDIA's card of this name is of a kind for which there is no Resizable BAR, so that nobody looks for it in the BIOS: NVIDIA gives it from the
/// RTX 30 on. (By whole numbers: an RTX 2050 is one of the later kind, and so is an RTX 2000 Ada.)
pub fn never_has_resizable_bar(name: &str) -> bool {
    const KINDS: [&str; 6] = ["GTX 16", "RTX 2060", "RTX 2070", "RTX 2080", "TITAN RTX", "Quadro RTX"];
    KINDS.iter().any(|kind| name.contains(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic::card_place;

    #[test]
    fn who_has_no_resizable_bar_is_told_by_the_whole_number() {
        for name in ["NVIDIA GeForce RTX 2060", "NVIDIA GeForce RTX 2070 SUPER", "NVIDIA GeForce RTX 2080 Ti", "NVIDIA GeForce GTX 1660 Ti", "NVIDIA TITAN RTX"] {
            assert!(never_has_resizable_bar(name), "{name}");
        }
        for name in ["NVIDIA GeForce RTX 2050", "NVIDIA RTX 2000 Ada Generation", "NVIDIA GeForce RTX 3060 Laptop GPU", "NVIDIA GeForce RTX 4070", "NVIDIA GeForce RTX 5080", "AMD Radeon RX 6600"] {
            assert!(!never_has_resizable_bar(name), "{name}");
        }
    }

    const NVIDIA: u32 = 0x10de;
    const AMD: u32 = 0x1002;
    const INTEL: u32 = 0x8086;

    fn of(cards: &[(&'static str, u32)], any: bool) -> Vec<&'static str> {
        let mut all = cards.to_vec();
        ours_first(&mut all, any, |card| card.1 == NVIDIA);
        all.into_iter().map(|(name, _)| name).collect()
    }

    #[test]
    fn nvidias_card_comes_first_wherever_windows_has_it() {
        for (cards, first) in [
            // A laptop whose processor's own card stands first, and this PC as it is and turned round.
            (vec![("AMD Radeon 780M Graphics", AMD), ("NVIDIA GeForce RTX 4060 Laptop GPU", NVIDIA)], "NVIDIA GeForce RTX 4060 Laptop GPU"),
            (vec![("Intel(R) Arc(TM) Graphics", INTEL), ("NVIDIA GeForce RTX 5070 Laptop GPU", NVIDIA)], "NVIDIA GeForce RTX 5070 Laptop GPU"),
            (vec![("Intel(R) UHD Graphics", INTEL), ("a screen by cable", 0x17e9), ("NVIDIA GeForce RTX 3060 Laptop GPU", NVIDIA)], "NVIDIA GeForce RTX 3060 Laptop GPU"),
            (vec![("NVIDIA GeForce RTX 4070", NVIDIA), ("AMD Radeon(TM) Graphics", AMD)], "NVIDIA GeForce RTX 4070"),
            (vec![("AMD Radeon(TM) Graphics", AMD), ("NVIDIA GeForce RTX 4070", NVIDIA)], "NVIDIA GeForce RTX 4070"),
            // Two of NVIDIA's: as Windows has them.
            (vec![("AMD Radeon(TM) Graphics", AMD), ("NVIDIA GeForce RTX 5080", NVIDIA), ("NVIDIA GeForce RTX 3060", NVIDIA)], "NVIDIA GeForce RTX 5080"),
        ] {
            let order = of(&cards, false);
            assert_eq!((order[0], order.len()), (first, cards.len()), "{cards:?}");
            // (The player's number and a part of the name count in that order for everybody.)
            assert_eq!((card_place(&order, "#1"), card_place(&order, "geforce")), (Some(0), Some(0)));
        }
    }

    #[test]
    fn a_small_card_is_chosen_with_its_switch_alone() {
        assert_eq!((enough_with(false), enough_with(true)), (2 << 30, 0));
    }

    #[test]
    fn without_one_or_for_those_who_try_others_windows_order_stays() {
        let two = [("AMD Radeon RX 9070 XT", AMD), ("AMD Radeon(TM) Graphics", AMD)];
        assert_eq!(of(&two, false), ["AMD Radeon RX 9070 XT", "AMD Radeon(TM) Graphics"]);
        let mixed = [("AMD Radeon(TM) Graphics", AMD), ("NVIDIA GeForce RTX 4070", NVIDIA)];
        assert_eq!(of(&mixed, true), ["AMD Radeon(TM) Graphics", "NVIDIA GeForce RTX 4070"]);
        assert!(of(&[], false).is_empty());
    }
}
