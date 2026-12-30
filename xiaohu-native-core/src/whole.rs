//! A file of the player's, written whole or not at all.
use std::io::{Result as Io, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

use crate::patience::Patience;

/// Puts `bytes` in the place of what `file` holds: written beside it under a name of its own, on the disk, then renamed. A crash or a power cut leaves
/// the old one or the new one. Its folder is made.
pub fn put(file: &Path, bytes: &[u8]) -> Io<()> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    if let Some(folder) = file.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        std::fs::create_dir_all(folder)?;
    }
    let mut new = file.as_os_str().to_owned();
    new.push(format!(".{}.{}.new", std::process::id(), NEXT.fetch_add(1, Relaxed)));
    let new = std::path::PathBuf::from(new);
    let written = (|| {
        let mut to = std::fs::File::create(&new)?;
        to.write_all(bytes)?;
        to.sync_all()?;
        drop(to);
        Patience::of(Duration::from_secs(1)).with(|| std::fs::rename(&new, file))
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scratch;

    #[test]
    fn a_file_is_replaced_and_nothing_stays_beside_it() {
        let at = Scratch::new("whole");
        let file = at.0.join("in").join("list.txt");
        put(&file, b"one").unwrap();
        put(&file, b"two").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
        // What cannot be written leaves no half of it either.
        let folder = at.0.join("a folder");
        std::fs::create_dir_all(folder.join("with something")).unwrap();
        assert!(put(&folder, b"three").is_err());
        assert_eq!(std::fs::read_dir(&at.0).unwrap().count(), 2);
    }
}
