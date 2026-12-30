//! Shared plumbing for every crate here and tool.
//!
//! * [`cards`]: which of a PC's graphics cards is asked first.
//! * [`awake`]: a clock that stands while the PC sleeps.
//! * [`classic`]: what a player set in Classic, in Native's words.
//! * [`broken`]: the end when something of ours cannot go on.
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`few`]: what a PC with few cores does otherwise.
//! * [`i18n`]: Xiaohu Native's texts in the player's language (`locales/` of the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`patience`]: files somebody else has open for a moment.
//! * [`processors`]: how many of them this process may use.
//! * [`refused`]: memory for our own code that Windows has none for at the moment.
//! * [`text`]: text files players write in.
//! * [`whole`]: files that are there as they were or as they are to be, whatever happens.

pub mod cards;
pub mod awake;
pub mod classic;
pub mod broken;
pub mod config;
pub mod few;
pub mod i18n;
mod log_behind;
pub mod logging;
#[path = "../../../shared/masked.rs"]
pub mod masked;
pub mod pad;
pub mod patience;
pub mod policy;
pub mod processors;
pub mod refused;
pub mod switch;
pub mod text;
pub mod whole;

pub use awake::Awake;
pub use config::Config;
pub use patience::Patience;
pub use policy::{PolicyError, ensure_outside_repo};

/// Temporary test directory. Never remove a pre-existing folder.
#[cfg(test)]
struct Scratch(std::path::PathBuf);

#[cfg(test)]
impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("xiaohu-native-core-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

#[cfg(test)]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
