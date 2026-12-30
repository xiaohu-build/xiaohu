//! Where the user's files live: each from its environment variable, else
//! the default.
//!
//! Classic's saves look the same as ours, and Native would write there what Classic has to read and take older saves away. So [`Config::load`] refuses
//! every folder of ours that is one of Classic's, lies in one or has one in it, whichever way it is named, and every name that leaves a doubt.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};

use crate::patience::Patience;
use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title (`XIAOHU_NATIVE_GAME_DIR`).
    pub game_dir: Option<PathBuf>,
    /// Root for all derived data (`XIAOHU_NATIVE_CACHE_DIR`). Always outside the
    /// repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep, persistent local storage
    /// (`XIAOHU_NATIVE_DATA_DIR`). Never inside the cache, which may be deleted at
    /// any time.
    pub data_dir: PathBuf,
}

/// The variables that name a folder of ours or of Classic's.
const NAMES: [&str; 7] =
    ["XIAOHU_NATIVE_DATA_DIR", "XIAOHU_NATIVE_CACHE_DIR", "XIAOHU_NATIVE_HOME", "XIAOHU_DATA_DIR", "VICTORY_DATA_DIR", "XIAOHU_HOME", "VICTORY_HOME"];

/// The title's folder in a data folder, and the one it had in Classic's before its number was known.
const TITLES: [&str; 2] = ["7952987A", "00000000"];

impl Config {
    /// Loads configuration from the environment. An error is for the player: no game may start then.
    pub fn load() -> Result<Self> {
        lines_now().as_ref().map_err(|why| anyhow!("{why}"))?;
        Self::load_with(&Named::now())
    }

    fn load_with(var: &Named) -> Result<Self> {
        for key in NAMES {
            // (From which folder on? Ours are handed on to a program that runs in another one, and Classic takes its own from that of the launcher.)
            if let Some(folder) = (var.vars)(key).and_then(cleaned).filter(|folder| !folder.is_absolute()) {
                bail!("{key} names a folder without its drive ({}), so nobody can say which one is meant. Native does not start, so that no save is lost: name the whole path", folder.display());
            }
        }
        let nowhere = "cannot determine a user directory; set XIAOHU_NATIVE_CACHE_DIR and XIAOHU_NATIVE_DATA_DIR";
        let cache_dir = whole(named_in(var, "XIAOHU_NATIVE_CACHE_DIR").or_else(|| cache_from(var)).context(nowhere)?);
        let data_dir = whole(named_in(var, "XIAOHU_NATIVE_DATA_DIR").or_else(|| home_from(var)).context(nowhere)?);
        apart(var, &data_dir, &cache_dir, home_from(var).map(whole).as_deref())?;
        Ok(Config { game_dir: named_in(var, "XIAOHU_NATIVE_GAME_DIR"), cache_dir, data_dir })
    }

    /// Returns `<cache>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

// ---- Apart from Classic ------------------------------------------------------------------------------------------------------------------

/// Whether all of ours lies apart from all of Classic's.
fn apart(var: &Named, data: &Path, cache: &Path, home: Option<&Path>) -> Result<()> {
    let refused = |what: &str, own: &Path, theirs: &Path| -> Result<()> {
        bail!("Native's folder for {what} ({}) and Classic's ({}) are not apart. Native does not start, so that your saves stay safe: give it a folder of its own", own.display(), theirs.display())
    };
    let theirs: Vec<PathBuf> = classics_data(var).into_iter().chain(classics_caches(var)).collect();
    let homes = homes(var);
    for (what, own) in [("saves", Some(data)), ("what can be made again", Some(cache)), ("keys and logs", home)] {
        let Some(own) = own else { continue };
        if let Some(theirs) = theirs.iter().find(|theirs| touch(own, theirs)) {
            return refused(what, own, theirs);
        }
        // (In Classic's home it may lie, as it does if nobody says otherwise, but it may not be that: there are Classic's keys and settings.)
        if let Some(theirs) = homes.iter().find(|theirs| lies_in(theirs, own)) {
            return refused(what, own, theirs);
        }
        // (By a name nobody gave us: Classic leaves these wherever it has played.)
        if let Some(theirs) = is_classics(own) {
            return refused(what, own, &theirs);
        }
    }
    // (And so can one deeper in ours, which somebody made: a player, a save, a profile.)
    if let Some((link, there)) = links_in(data, 9).into_iter().find(|(_, there)| theirs.iter().any(|theirs| touch(there, theirs)) || is_classics(there).is_some()) {
        return refused("saves", &link, &there);
    }
    // (No slot is written through a link: `system/saves.rs`. Better said now than when the player saves. The folder `saves` itself may be one.)
    for title in TITLES.map(|title| data.join(title)) {
        let profiles = std::fs::read_dir(title.join("profiles")).into_iter().flatten().flatten().map(|profile| profile.path());
        for saves in std::iter::once(title.clone()).chain(profiles).map(|of| of.join("saves")) {
            if let Some((link, there)) = links_in(&saves, 8).into_iter().next() {
                bail!(
                    "{}, among Native's saves, leads to another folder ({}), and no game would be saved there. Native does not start: take that link away (the folder \"saves\" as a whole may lie elsewhere)",
                    link.display(),
                    there.display()
                );
            }
        }
    }
    // (A folder in ours can lead there as well.)
    for title in TITLES {
        for part in ["", "saves", "storage"] {
            let own = data.join(title).join(part);
            if let Some(theirs) = theirs.iter().find(|theirs| touch(&own, theirs)) {
                return refused("saves", &own, theirs);
            }
        }
    }
    if lies_in(data, cache) {
        bail!("the saves ({}) would lie in the folder for what can be made again ({}), which may be deleted at any time", data.display(), cache.display());
    }
    Ok(())
}

/// What in a folder leads elsewhere, so many folders deep, and where to.
fn links_in(folder: &Path, deep: u32) -> Vec<(PathBuf, PathBuf)> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_symlink() {
            // (One that leads to what is not there is made by whoever writes there.)
            let there = std::fs::canonicalize(&path).or_else(|_| std::fs::read_link(&path).map(|to| path.parent().unwrap_or(&path).join(to)));
            all.extend(there.ok().map(|there| (path, there)));
        } else if kind.is_dir() && deep > 0 {
            all.extend(links_in(&path, deep - 1));
        }
    }
    all
}

/// Whether a folder of ours that nobody looked at yet, as a profile's, leads to Classic. An error is for the player.
pub fn is_apart(folder: &Path) -> Result<()> {
    let theirs = classics_data(&Named::now());
    for own in ["", "saves", "storage", "import-pending", "save-backups"].map(|part| folder.join(part)) {
        if let Some(theirs) = theirs.iter().find(|theirs| touch(&own, theirs)).cloned().or_else(|| is_classics(&own)) {
            bail!("the folder {} leads to Classic's saves ({}). Native does not start, so that they stay safe: take that folder away", own.display(), theirs.display());
        }
    }
    Ok(())
}

/// Whether Classic has this folder for its data, or one it lies in, by what Classic leaves there: the folder that says so.
fn is_classics(folder: &Path) -> Option<PathBuf> {
    fn there(at: &Path, name: &str) -> bool {
        at.join(name).symlink_metadata().is_ok()
    }
    fn locks(at: &Path) -> bool {
        there(at, ".saves-in-use") || TITLES.iter().any(|title| there(at, &format!(".game-{title}-in-use")))
    }
    let folder = real(folder);
    if let Some(at) = folder.ancestors().find(|at| locks(at)) {
        return Some(at.to_owned());
    }
    let own = TITLES.iter().any(|title| ["playtime.txt", "playthroughs"].iter().any(|name| there(&folder.join(title), name)));
    own.then_some(folder)
}

/// Whether one of the two is the other or lies in it.
fn touch(one: &Path, other: &Path) -> bool {
    lies_in(one, other) || lies_in(other, one)
}

/// Whether `folder` is `other` or lies in it, by whatever way each is named, there or not there yet.
fn lies_in(folder: &Path, other: &Path) -> bool {
    let (folder, other) = (real(folder), real(other));
    let mut parts = folder.components();
    other.components().all(|part| parts.next().is_some_and(|own| same(own.as_os_str(), part.as_os_str())))
}

/// (Windows' own look at a name does not tell small letters from capitals, in any language.)
fn same(one: &OsStr, other: &OsStr) -> bool {
    one == other || one.to_string_lossy().to_lowercase() == other.to_string_lossy().to_lowercase()
}

/// The path without links and in Windows' own spelling, as far as it is there, and the rest of it as it stands.
fn real(path: &Path) -> PathBuf {
    let path = whole(path.to_owned());
    path.ancestors().find_map(|there| Some(std::fs::canonicalize(there).ok()?.join(path.strip_prefix(there).ok()?))).unwrap_or(path)
}

/// From its drive on, without `..` and with one kind of separator.
fn whole(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

// ---- By their names ----------------------------------------------------------------------------------------------------------------------

/// The folder of Native's data in the one both engines share, and that of what it can make again. (Classic's are `data` and `cache-v3`.)
const DATA: &str = "data-native";
const CACHE: &str = "cache-native";

/// The folder with all that is Native's own: saves, settings, keys, screenshots, trophies, logs. `XIAOHU_NATIVE_HOME`, else the one for the saves if
/// somebody named that (`XIAOHU_NATIVE_DATA_DIR`), else [`usual_home`].
pub fn home() -> Option<PathBuf> {
    home_from(&Named::now())
}

/// The same where nobody named another one: `data-native` in the folder of both engines (`%LOCALAPPDATA%\victory`).
pub fn usual_home() -> Option<PathBuf> {
    shared_from(&Named::now()).map(|both| both.join(DATA))
}

/// The folder for what can be made again, if `XIAOHU_NATIVE_CACHE_DIR` names none.
pub fn cache() -> Option<PathBuf> {
    cache_from(&Named::now())
}

/// Classic's data folders: the one it plays in now, then others that may be its own. For the locks that keep both from playing at once, and to look
/// whether there is anything; nothing of ours is written there.
pub fn classics() -> Vec<PathBuf> {
    classics_data(&Named::now())
}

/// What names a folder: the variables, and the lines of Classic's `victory-settings.txt`. Classic's launcher sets the one from the other; whoever starts
/// Native without it has the lines alone.
struct Named {
    vars: Box<dyn Fn(&str) -> Option<OsString>>,
    /// Whole paths by the names of [`IN_LINES`], in the order the files count.
    lines: Vec<(&'static str, PathBuf)>,
}

const IN_LINES: [&str; 4] = ["XIAOHU_DATA_DIR", "VICTORY_DATA_DIR", "XIAOHU_HOME", "VICTORY_HOME"];

impl Named {
    fn now() -> Named {
        Named { vars: Box::new(|key: &str| std::env::var_os(key)), lines: lines_now().as_ref().map_or_else(|_| Vec::new(), Clone::clone) }
    }

    /// Every folder these names stand for: by the variables, then by the lines.
    fn all(&self, names: [&'static str; 2]) -> impl Iterator<Item = PathBuf> {
        let vars = names.into_iter().filter_map(move |key| (self.vars)(key).and_then(cleaned));
        vars.chain(names.into_iter().flat_map(move |key| self.lines.iter().filter(move |(name, _)| *name == key).map(|(_, folder)| folder.clone())))
    }
}

/// The lines, read once. An error: there is such a file and nobody can say what stands in it.
fn lines_now() -> &'static Result<Vec<(&'static str, PathBuf)>, String> {
    static LINES: OnceLock<Result<Vec<(&'static str, PathBuf)>, String>> = OnceLock::new();
    LINES.get_or_init(|| {
        let own = std::env::current_exe().ok();
        lines_in(&files_of_lines(|key| std::env::var_os(key), own.as_deref().and_then(Path::parent)))
    })
}

/// Where Classic and its launcher may have their lines. (All of them count here: one folder too many is only looked at.)
fn files_of_lines(var: impl Fn(&str) -> Option<OsString>, beside: Option<&Path>) -> Vec<PathBuf> {
    const NAME: &str = "victory-settings.txt";
    let named = |key: &str| var(key).and_then(cleaned).filter(|path| path.is_absolute());
    let said = [crate::classic::LINES, "XIAOHU_SETTINGS_FILE", "VICTORY_SETTINGS_FILE", "VICTORY_MENU_FILE"].into_iter().filter_map(&named);
    // (The program is some folders below the launcher's.)
    let above = beside.into_iter().flat_map(up_to_xiaohus).map(|folder| folder.join(NAME));
    let homes = [named("XIAOHU_HOME"), named("VICTORY_HOME"), named("LOCALAPPDATA").map(|local| local.join("victory"))].into_iter().flatten().map(|home| home.join(NAME));
    said.chain(above).chain(homes).collect()
}

/// From the program's folder up to Xiaohu's own, and not above it: that is the one with `target` in it, `target\native` being where the program lies (and
/// the game's below that, in `native`). Elsewhere it lies in Xiaohu's folder itself.
fn up_to_xiaohus(folder: &Path) -> impl Iterator<Item = &Path> {
    let named = |folder: &Path, name: &str| folder.file_name().is_some_and(|is| is.eq_ignore_ascii_case(name));
    let target = folder.ancestors().take(3).position(|folder| named(folder, "target"));
    let folders = target.map_or(1 + usize::from(named(folder, "native")), |at| at + 2);
    folder.ancestors().take(folders)
}

/// The folders those files name. A name that stands empty in one is as nobody's choice, whatever a farther one still says. One without its drive is from where the file is on, as the launcher takes it.
fn lines_in(files: &[PathBuf]) -> Result<Vec<(&'static str, PathBuf)>, String> {
    let (mut all, mut empty, mut read) = (Vec::new(), Vec::new(), false);
    for file in files.iter().filter(|file| file.exists()) {
        let text = Patience::of(Duration::from_secs(5)).with(|| crate::text::read(file));
        let text = match text {
            Ok(text) => text,
            // (Classic takes the nearest one alone.)
            Err(e) if read => {
                tracing::warn!("{}: {e}; a nearer one says where Classic's saves are", file.display());
                continue;
            }
            Err(e) => return Err(format!("Classic's settings, {}, cannot be read ({e}), so nobody can say where its saves are. Native does not start, so that they stay safe", file.display())),
        };
        read = true;
        let lines = crate::classic::lines_of(&text);
        for name in IN_LINES {
            match lines.get(name).map(|value| cleaned(value.into())) {
                Some(None) => empty.push(name),
                Some(Some(folder)) if !empty.contains(&name) => all.push((name, whole(file.parent().unwrap_or(Path::new("")).join(folder)))),
                _ => {}
            }
        }
    }
    Ok(all)
}

/// The folder for a name: its variable, else the first line that says it.
fn named_in(var: &Named, key: &str) -> Option<PathBuf> {
    (var.vars)(key).and_then(cleaned).or_else(|| Some(var.lines.iter().find(|(name, _)| *name == key)?.1.clone()))
}

/// A folder as somebody named it. Spaces and quotation marks around it go, as with Classic: cmd keeps them (`set XIAOHU_DATA_DIR="D:\my saves"`). `D:` alone
/// is the drive, not the folder Windows happens to be in there. Nothing left is as if nobody had set it.
fn cleaned(value: OsString) -> Option<PathBuf> {
    let Some(text) = value.to_str() else { return Some(PathBuf::from(value)) };
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '"');
    match text.as_bytes() {
        [] => None,
        [_, b':'] => Some(PathBuf::from(format!("{text}\\"))),
        _ => Some(PathBuf::from(text)),
    }
}

/// `%LOCALAPPDATA%\victory`.
fn usual(var: &Named) -> Option<PathBuf> {
    Some(named_in(var, "LOCALAPPDATA").filter(|folder| folder.is_absolute())?.join("victory"))
}

/// Every folder that may be Classic's home.
fn homes(var: &Named) -> Vec<PathBuf> {
    var.all(["XIAOHU_HOME", "VICTORY_HOME"]).chain(usual(var)).collect()
}

/// The folder of both engines, as Classic's launcher finds it (`Resolve-AppHome`): until 3.5.3 Classic took no notice of `XIAOHU_HOME`, so where it has
/// never played in the folder that names, and the older one has saves, the older one goes on.
fn shared_from(var: &Named) -> Option<PathBuf> {
    match (named_in(var, "XIAOHU_HOME"), named_in(var, "VICTORY_HOME").or_else(|| usual(var))) {
        (Some(new), Some(old)) => {
            let in_use = [r"data\7952987A\saves", r"data\00000000\saves", r"cache\pipelines"].iter().any(|part| has_a_file(&old.join(part)));
            Some(if in_use && !played(&new.join("data")) { old } else { new })
        }
        (new, old) => new.or(old),
    }
}

/// Whether there is a file in a folder, however deep. (One that cannot be read may have one.)
fn has_a_file(folder: &Path) -> bool {
    match std::fs::read_dir(folder) {
        Ok(entries) => entries.flatten().any(|entry| entry.file_type().map_or(true, |kind| !kind.is_dir() || has_a_file(&entry.path()))),
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// Whether Classic was ever started on this data folder: each start leaves a lock's file, and mostly a copy of the saves.
fn played(data: &Path) -> bool {
    fn names(folder: &Path) -> Vec<String> {
        std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().to_lowercase()).collect()
    }
    fn is_copy(name: &str) -> bool {
        let Some(when) = name.strip_prefix("saves-") else { return false };
        when.len() >= 15 && when.bytes().take(15).enumerate().all(|(i, b)| if i == 8 { b == b'-' } else { b.is_ascii_digit() })
    }
    names(data).iter().any(|name| name.starts_with(".game-") && name.ends_with("-in-use"))
        || TITLES.iter().any(|title| names(&data.join(title).join("save-backups")).iter().any(|name| is_copy(name)))
}

fn home_from(var: &Named) -> Option<PathBuf> {
    named_in(var, "XIAOHU_NATIVE_HOME").or_else(|| named_in(var, "XIAOHU_NATIVE_DATA_DIR")).or_else(|| Some(shared_from(var)?.join(DATA)))
}

fn cache_from(var: &Named) -> Option<PathBuf> {
    named_in(var, "XIAOHU_NATIVE_HOME").or_else(|| shared_from(var)).map(|folder| folder.join(CACHE))
}

/// Every folder in which Classic has or may have its data, the one it plays in now first.
fn classics_data(var: &Named) -> Vec<PathBuf> {
    let named = var.all(["XIAOHU_DATA_DIR", "VICTORY_DATA_DIR"]);
    let mut all: Vec<PathBuf> = Vec::new();
    for folder in named.chain(shared_from(var).into_iter().chain(homes(var)).map(|home| home.join("data"))) {
        if !all.contains(&folder) {
            all.push(folder);
        }
    }
    all
}

/// The same for what Classic can make again, today's name and the one before.
fn classics_caches(var: &Named) -> Vec<PathBuf> {
    let named = ["XIAOHU_CACHE_DIR", "VICTORY_CACHE_DIR"].into_iter().filter_map(|key| named_in(var, key)).filter(|folder| folder.is_absolute());
    named.chain(homes(var).iter().flat_map(|home| [home.join("cache-v3"), home.join("cache")])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Scratch;

    /// Variables of a made-up PC, whose folders lie in a folder of the test's.
    struct Pc(Scratch);

    impl Pc {
        fn new(name: &str) -> Pc {
            let at = Scratch::new(name);
            std::fs::create_dir(at.0.join("local")).unwrap();
            Pc(at)
        }
        fn at(&self, place: &str) -> PathBuf {
            self.0.0.join(place)
        }
        /// `{}` in a value is the test's folder.
        fn vars(&self, more: &[(&str, &str)]) -> Vec<(String, OsString)> {
            let root = self.0.0.display().to_string();
            more.iter().chain(&[("LOCALAPPDATA", r"{}\local")]).map(|(name, value)| ((*name).to_owned(), value.replace("{}", &root).into())).collect()
        }
        fn load(&self, more: &[(&str, &str)]) -> Result<Config> {
            Config::load_with(&self.named(more, &[]))
        }
        fn named(&self, more: &[(&str, &str)], files: &[&str]) -> Named {
            let all = self.vars(more);
            let files: Vec<_> = files.iter().map(|file| self.at(file)).collect();
            Named { vars: Box::new(move |key: &str| of(&all, key)), lines: lines_in(&files).unwrap() }
        }
        fn put(&self, place: &str) {
            let file = self.at(place);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "x").unwrap();
        }
    }

    fn of(all: &[(String, OsString)], key: &str) -> Option<OsString> {
        all.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone())
    }

    const OURS: &str = "XIAOHU_NATIVE_DATA_DIR";

    #[test]
    fn the_folders_are_our_own_and_never_classics() {
        let pc = Pc::new("folders");
        let of = |more: &[(&str, &str)]| pc.load(more).map(|c| (c.data_dir, c.cache_dir)).unwrap();
        let both = |data: &str, cache: &str| (pc.at(data), pc.at(cache));
        assert_eq!(of(&[]), both(r"local\victory\data-native", r"local\victory\cache-native"));
        assert_eq!(of(&[("VICTORY_HOME", r"{}\V")]), both(r"V\data-native", r"V\cache-native"));
        assert_eq!(of(&[("VICTORY_HOME", r"{}\V"), ("XIAOHU_HOME", r"{}\X")]), both(r"X\data-native", r"X\cache-native"));
        assert_eq!(of(&[("XIAOHU_HOME", r"{}\X"), ("XIAOHU_NATIVE_HOME", r"{}\N")]), both("N", r"N\cache-native"));
        assert_eq!(of(&[(OURS, r"{}\D"), ("XIAOHU_NATIVE_CACHE_DIR", r"{}\C")]), both("D", "C"));
        // Nothing, or an empty one: no folder in the one the program was started in.
        let nobody = |vars: fn(&str) -> Option<OsString>| Config::load_with(&Named { vars: Box::new(vars), lines: Vec::new() });
        assert!(nobody(|_| None).is_err());
        assert!(nobody(|key| (key == "LOCALAPPDATA").then(OsString::new)).is_err());
    }

    #[test]
    fn keys_and_logs_go_where_the_saves_go() {
        let pc = Pc::new("home");
        let home = |more: &[(&str, &str)]| home_from(&pc.named(more, &[])).unwrap();
        assert_eq!(home(&[]), pc.at(r"local\victory\data-native"));
        assert_eq!(home(&[(OURS, r#""{}\D""#)]), pc.at("D"));
        assert_eq!(home(&[("XIAOHU_NATIVE_HOME", r"{}\N"), (OURS, r"{}\D")]), pc.at("N"));
        assert!(pc.load(&[(OURS, r"{}\local\victory\data")]).is_err());
        assert!(pc.load(&[("XIAOHU_NATIVE_HOME", r"{}\N"), (OURS, r"{}\local\victory\data")]).is_err());
    }

    /// (The worst that could happen: a second writer among Classic's saves.)
    #[test]
    fn classics_folder_is_refused_however_it_is_named() {
        let pc = Pc::new("refused");
        std::fs::create_dir_all(pc.at(r"my saves\7952987A\saves")).unwrap();
        let theirs = r"{}\my saves";
        let quoted = r#" "{}\my saves" "#;
        for classic in ["XIAOHU_DATA_DIR", "VICTORY_DATA_DIR"] {
            for named in [theirs, quoted, r#""{}\my saves\""#, r"{}/MY SAVES/", r"{}\my saves\.\x\.."] {
                for ours in [theirs, quoted, r"{}\My Saves", r"{}\my saves\7952987A", r"{}\my saves\native", r"{}\other\..\my saves", "{}", r"\\?\{}\my saves"] {
                    let why = pc.load(&[(classic, named), (OURS, ours)]).expect_err(&format!("{classic}={named}, ours {ours}"));
                    assert!(why.to_string().contains("does not start"), "{why}");
                }
                assert!(pc.load(&[(classic, named), (OURS, r"{}\my saves of native")]).is_ok(), "{named}");
            }
            // What can be made again, and keys and logs, go there no more than saves do.
            for ours in ["XIAOHU_NATIVE_CACHE_DIR", "XIAOHU_NATIVE_HOME"] {
                assert!(pc.load(&[(classic, quoted), (ours, r"{}\my saves\x")]).is_err(), "{ours}");
            }
        }
        // Classic's usual folders, those of any home it may have, and its homes themselves.
        for ours in [r"{}\local\victory\data", r"{}\local\victory", r"{}\local", r"{}\local\victory\cache-v3", r"{}\V\data\x", r"{}\X", r#""{}\X\data""#] {
            for name in [OURS, "XIAOHU_NATIVE_HOME", "XIAOHU_NATIVE_CACHE_DIR"] {
                assert!(pc.load(&[("XIAOHU_HOME", r#""{}\X""#), ("VICTORY_HOME", r"{}\V"), (name, ours)]).is_err(), "{name}={ours}");
            }
        }
        // Saves in what may be deleted.
        assert!(pc.load(&[(OURS, r"{}\C\data"), ("XIAOHU_NATIVE_CACHE_DIR", r"{}\C")]).is_err());
    }

    #[test]
    fn a_name_without_its_drive_is_refused() {
        let pc = Pc::new("relative");
        for name in NAMES {
            for value in ["saves", r"..\saves", r"\saves", "E:saves", r#""saves""#, "."] {
                let why = pc.load(&[(name, value)]).expect_err(&format!("{name}={value}"));
                assert!(why.to_string().starts_with(name), "{why}");
            }
            // Empty is as if nobody had set it.
            for value in ["", " ", "\"\""] {
                assert_eq!(pc.load(&[(name, value)]).unwrap().data_dir, pc.at(r"local\victory\data-native"));
            }
        }
        assert_eq!(cleaned(OsString::from("E:")), Some(PathBuf::from(r"E:\")));
    }

    #[test]
    fn classics_folder_is_known_by_what_lies_in_it() {
        for (n, mark) in [".saves-in-use", ".game-7952987A-in-use", ".game-00000000-in-use", r"7952987A\playtime.txt", r"7952987A\playthroughs\chosen.txt"].iter().enumerate() {
            let pc = Pc::new(&format!("marks-{n}"));
            // (Nobody says that Classic is there.)
            pc.put(&format!(r"somewhere\{mark}"));
            assert!(pc.load(&[(OURS, r"{}\somewhere")]).is_err(), "{mark}");
            assert!(pc.load(&[(OURS, r"{}\elsewhere")]).is_ok(), "{mark}");
            if !mark.contains('\\') {
                assert!(pc.load(&[(OURS, r"{}\somewhere\7952987A")]).is_err(), "{mark}");
            }
        }
        // What the launcher copies, and what we make, is none of that.
        let pc = Pc::new("marks-ours");
        for own in ["seeded-from.txt", "achievements.txt", "achievements.lock", "playing", "settings.ini", r"saves\0009000000000001\x\v1\0", r"save-backups\saves-20261228-100000\saves\0"] {
            pc.put(&format!(r"local\victory\data-native\7952987A\{own}"));
        }
        assert!(pc.load(&[]).is_ok());
    }

    /// A junction, which anybody may make.
    fn junction(link: &Path, to: &Path) {
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        let done = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output().unwrap();
        assert!(done.status.success(), "{done:?}");
    }

    #[test]
    fn a_link_to_classics_folder_is_refused() {
        let pc = Pc::new("links");
        std::fs::create_dir_all(pc.at(r"local\victory\data\7952987A\saves")).unwrap();
        junction(&pc.at("link"), &pc.at(r"local\victory\data"));
        junction(&pc.at(r"own\7952987A"), &pc.at(r"local\victory\data\7952987A"));
        junction(&pc.at(r"own2\7952987A\saves"), &pc.at(r"local\victory\data\7952987A\saves"));
        // Classic's may be the one that is a link.
        std::fs::create_dir(pc.at("real")).unwrap();
        junction(&pc.at("theirs"), &pc.at("real"));
        let refused = [r"{}\link", r"{}\link\new", r"{}\own", r"{}\own2"].map(|ours| pc.load(&[(OURS, ours)]).is_err());
        let [same, other] = [r"{}\real", r"{}\real2"].map(|ours| pc.load(&[("XIAOHU_DATA_DIR", r"{}\theirs"), (OURS, ours)]).is_ok());
        // (The links go first, so that nothing is deleted through them.)
        for link in ["link", r"own\7952987A", r"own2\7952987A\saves", "theirs"] {
            std::fs::remove_dir(pc.at(link)).unwrap();
        }
        assert_eq!((refused, same, other), ([true; 4], false, true));
    }

    /// Without the launcher nobody sets the variables: Classic's folder stands in its settings alone, and nothing in it says whose it is.
    #[test]
    fn a_folder_named_in_classics_settings_is_classics() {
        let pc = Pc::new("lines");
        let say = |file: &str, text: &str| {
            pc.put(file);
            std::fs::write(pc.at(file), text.replace("{}", &pc.0.0.display().to_string())).unwrap();
        };
        say(r"app\victory-settings.txt", "\u{feff}# mine\r\nVICTORY_FPS=60\r\nXIAOHU_DATA_DIR=\"{}\\my saves\"\r\nVICTORY_DATA_DIR=old\r\nXIAOHU_HOME=\r\n");
        say(r"local\victory\victory-settings.txt", "victory_home = '{}\\V'\n");
        let files = [r"app\victory-settings.txt", r"local\victory\victory-settings.txt", "not there.txt"];
        let load = |more: &[(&str, &str)]| Config::load_with(&pc.named(more, &files));
        for ours in [r"{}\my saves", r"{}\MY SAVES\7952987A", r"{}\app\old", r"{}\V\data", r"{}\V"] {
            assert!(load(&[(OURS, ours)]).is_err(), "{ours}");
            assert!(pc.load(&[(OURS, ours)]).is_ok(), "{ours}: only the lines tell");
        }
        assert!(load(&[(OURS, r"{}\D")]).is_ok());
        // What a variable names comes first, and the lines' stay Classic's.
        let named = pc.named(&[("XIAOHU_DATA_DIR", r"{}\by the launcher")], &files);
        let all = classics_data(&named);
        assert_eq!(all, [r"by the launcher", "my saves", r"app\old", r"V\data", r"local\victory\data"].map(|place| pc.at(place)));
        assert_eq!(home_from(&named), Some(pc.at(r"V\data-native")));
        // The files are looked for beside the launcher, some folders above the program, and in every home.
        let found = files_of_lines(|key| of(&pc.vars(&[]), key), Some(&pc.at(r"app\target\native\native")));
        assert!(files[..2].iter().all(|file| found.contains(&pc.at(file))), "{found:?}");
        // Nothing above Xiaohu's own folder is anybody's of ours.
        for (program, folders) in [
            (r"app\target\native\native", &["app", r"app\target", r"app\target\native", r"app\target\native\native"][..]),
            (r"app\target\native", &["app", r"app\target", r"app\target\native"][..]),
            (r"program\native", &["program", r"program\native"][..]),
            ("program", &["program"][..]),
        ] {
            let mut is: Vec<_> = up_to_xiaohus(&pc.at(program)).map(Path::to_owned).collect();
            is.reverse();
            assert_eq!(is, folders.iter().map(|folder| pc.at(folder)).collect::<Vec<_>>(), "{program}");
        }
        // One nobody can read leaves a doubt, but not where a nearer one was read.
        std::fs::create_dir(pc.at("a folder")).unwrap();
        assert!(lines_in(&[pc.at("a folder")]).unwrap_err().contains("does not start"));
        assert_eq!(lines_in(&[pc.at(files[0]), pc.at("a folder")]), lines_in(&[pc.at(files[0])]));
        // What the nearer one takes back, the farther one does not bring again; its other names stay.
        say(r"near\victory-settings.txt", "XIAOHU_DATA_DIR=\r\nVICTORY_HOME=\"\"\r\n");
        let all = lines_in(&[pc.at(r"near\victory-settings.txt"), pc.at(files[0]), pc.at(files[1])]).unwrap();
        assert_eq!(all, [("VICTORY_DATA_DIR", pc.at(r"app\old"))]);
    }

    #[test]
    fn a_link_deep_in_our_saves_to_classics_is_refused() {
        let theirs = r"local\victory\data\7952987A\saves\0009000000000001\scid\Player~333dc56ddffd8ea0";
        let ours = [
            (r"saves\0009000000000001", r"local\victory\data\7952987A\saves\0009000000000001"),
            (r"saves\0009000000000001\scid", r"local\victory\data\7952987A\saves\0009000000000001\scid"),
            (r"saves\0009000000000001\scid\Player~333dc56ddffd8ea0", theirs),
            (r"profiles\p2", r"local\victory\data\7952987A"),
            (r"profiles\p2\saves\0009000000000001", r"local\victory\data\7952987A\saves\0009000000000001"),
        ];
        for (n, (link, to)) in ours.into_iter().enumerate() {
            let pc = Pc::new(&format!("deep-{n}"));
            std::fs::create_dir_all(pc.at(theirs)).unwrap();
            let link = pc.at(r"local\victory\data-native\7952987A").join(link);
            junction(&link, &pc.at(to));
            let refused = pc.load(&[]).is_err();
            std::fs::remove_dir(&link).unwrap();
            assert!(refused && pc.load(&[]).is_ok(), "{}", link.display());
            // Another place of the player's own is their affair, but not below the folder of the saves: nothing would be saved there.
            std::fs::create_dir(pc.at("elsewhere")).unwrap();
            junction(&link, &pc.at("elsewhere"));
            let taken = pc.load(&[]).is_ok();
            std::fs::remove_dir(&link).unwrap();
            assert_eq!(taken, link.ends_with("p2"), "{}", link.display());
        }
    }

    #[test]
    fn the_older_home_goes_on_until_classic_has_played_in_the_new_one() {
        let pc = Pc::new("older");
        let var = pc.named(&[("XIAOHU_HOME", r#""{}\X""#)], &[]);
        let (first, home) = (|| classics_data(&var).remove(0), || home_from(&var).unwrap());
        // Nobody has saves: the new one.
        assert_eq!((first(), home()), (pc.at(r"X\data"), pc.at(r"X\data-native")));
        pc.put(r"local\victory\data\7952987A\saves\a\0");
        assert_eq!((first(), home()), (pc.at(r"local\victory\data"), pc.at(r"local\victory\data-native")));
        // A new one with saves in it alone does not tell: they may be an import nobody has played.
        pc.put(r"X\data\7952987A\saves\a\0");
        pc.put(r"X\data\7952987A\save-backups\saves-mine\0");
        assert_eq!(first(), pc.at(r"local\victory\data"));
        pc.put(r"X\data\7952987A\save-backups\saves-20261228-101112-1\0");
        assert_eq!((first(), home()), (pc.at(r"X\data"), pc.at(r"X\data-native")));
        std::fs::remove_dir_all(pc.at(r"X\data\7952987A\save-backups")).unwrap();
        pc.put(r"X\data\.game-7952987A-in-use");
        assert_eq!(first(), pc.at(r"X\data"));
        // All of them are Classic's all the same, and one named outright comes first.
        let all = pc.named(&[("XIAOHU_HOME", r"{}\X"), ("VICTORY_DATA_DIR", r"{}\D")], &[]);
        assert_eq!(classics_data(&all), [pc.at("D"), pc.at(r"X\data"), pc.at(r"local\victory\data")]);
    }
}
