//! Loading a slot, and writing it back safely.
//!
//! Writing never happens without a backup: before a slot's files are replaced, the current ones
//! are copied to `<backups>/<profile>/<slot>/<time>/`. Backups live outside the game's folders
//! (with Steam Cloud on, anything in the profile folder is uploaded). New files are written next
//! to the old ones and then moved into place, so a crash mid-write can't leave half a save.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sii::Document;

use crate::error::{Error, Result, io};
use crate::game::Game;

/// A slot read into memory.
#[derive(Clone)]
pub struct LoadedSlot {
    pub dir: PathBuf,
    pub game: Document,
    /// `info.sii`, if the slot has a readable one.
    pub info: Option<Document>,
    /// When `game.sii` was last written, as it was read (or as the editor wrote it). Writing
    /// refuses when the file on disk has changed since: the game saved over it, and writing would
    /// throw that save away. `None` checks nothing (a slot made in memory, for tests).
    pub modified: Option<SystemTime>,
}

pub fn load(slot_dir: &Path) -> Result<LoadedSlot> {
    let game_path = slot_dir.join("game.sii");
    if !game_path.is_file() {
        return Err(Error::NotASlot(slot_dir.to_path_buf()));
    }
    // Before reading: a save made while it's read then shows as a change, never the other way.
    let modified = modified(&game_path);
    let bytes = std::fs::read(&game_path).map_err(io("couldn't read", &game_path))?;
    let game = sii::read(&bytes)?;
    let info = std::fs::read(slot_dir.join("info.sii"))
        .ok()
        .and_then(|bytes| sii::read(&bytes).ok());
    Ok(LoadedSlot {
        dir: slot_dir.to_path_buf(),
        game,
        info,
        modified,
    })
}

/// When a file was last written, if that can be read.
fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

/// Whether the slot's `game.sii` has changed on disk since it was read (or last written by the
/// editor): the game saved over it.
pub fn changed_on_disk(slot: &LoadedSlot) -> bool {
    slot.modified
        .is_some_and(|read| modified(&slot.dir.join("game.sii")) != Some(read))
}

/// Refuses to write over a slot whose `game.sii` changed since it was read.
fn refuse_if_changed(slot: &LoadedSlot) -> Result<()> {
    if changed_on_disk(slot) {
        Err(Error::ChangedOnDisk)
    } else {
        Ok(())
    }
}

/// Whether the game is running. (Under WSL this only sees Linux processes, so it can't tell.)
pub fn is_game_running(game: Game) -> bool {
    crate::running::game_started(game).is_some()
}

/// Whether the running game would write over this slot by itself (an autosave, the quicksave):
/// see `SlotKind::is_written_by_game`. Any other slot can be written while the game runs, as long
/// as the game hasn't loaded it since it last saved it (`running::game_has_loaded`).
pub fn game_writes_slot(slot_dir: &Path) -> bool {
    let folder = slot_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    crate::profiles::SlotKind::from_folder(&folder).is_written_by_game()
}

/// Refuses to write a slot while the game runs when the game writes that slot by itself
/// (`game_writes_slot`), or has it loaded and wouldn't see the change (`game_has_loaded`).
fn refuse_while_running(game: Game, slot_dir: &Path) -> Result<()> {
    let Some(started) = crate::running::game_started(game) else {
        return Ok(());
    };
    refusal(
        game_writes_slot(slot_dir),
        crate::running::game_has_loaded(slot_dir, started),
    )
}

/// Which refusal, if any, kept apart so tests can check it without a running game.
fn refusal(game_writes_slot: bool, game_has_loaded: bool) -> Result<()> {
    if game_writes_slot {
        Err(Error::GameRunning)
    } else if game_has_loaded {
        Err(Error::GameHasSaveLoaded)
    } else {
        Ok(())
    }
}

/// A backup of a slot, made before writing it.
#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    pub dir: PathBuf,
    /// When it was made: the folder's name (`2026-11-21 18-30-12`, UTC).
    pub made_at: String,
}

/// Writes a slot's save (and summary) as text SII, after backing up what's there.
///
/// `backups_root` is where backups go (the app's own data folder); `profile` names the
/// profile's folder in it.
///
/// On success `slot.modified` is the time of the file just written, so saving again from the same
/// slot doesn't take the editor's own write for a save the game made.
pub fn save(
    game: Game,
    slot: &mut LoadedSlot,
    backups_root: &Path,
    profile: &str,
) -> Result<Backup> {
    refuse_if_changed(slot)?;
    refuse_while_running(game, &slot.dir)?;
    let backup = back_up(&slot.dir, backups_root, profile)?;
    let written = write_slot(&slot.dir, &slot.game, slot.info.as_ref())
        .and_then(|()| verify(&slot.dir, &slot.game, slot.info.as_ref()));
    if let Err(error) = written {
        // Put the slot back as it was before saving; the backup is still there either way.
        copy_files(&backup.dir, &slot.dir)?;
        return Err(error);
    }
    slot.modified = modified(&slot.dir.join("game.sii"));
    Ok(backup)
}

fn write_slot(dir: &Path, game: &sii::Document, info: Option<&sii::Document>) -> Result<()> {
    write_atomically(&dir.join("game.sii"), sii::to_text(game).as_bytes())?;
    if let Some(info) = info {
        write_atomically(&dir.join("info.sii"), sii::to_text(info).as_bytes())?;
    }
    Ok(())
}

/// Reads a slot back from disk and checks it's exactly what was meant to be written: a disk that
/// lies, an antivirus that interferes or a bug in writing shows up here, not in the game.
///
/// It compares the two as the text they write to, not as documents: in the text format an empty
/// array (`loans: 0`) reads back as a single value, and only the game's own schema knows which it
/// is, but both write the same text, which is what the game reads.
pub fn verify(dir: &Path, game: &sii::Document, info: Option<&sii::Document>) -> Result<()> {
    let read_back = load(dir).map_err(|error| Error::NotVerified(error.to_string()))?;
    if sii::to_text(&read_back.game) != sii::to_text(game) {
        return Err(Error::NotVerified("game.sii differs".into()));
    }
    if let Some(info) = info {
        let same = read_back
            .info
            .as_ref()
            .is_some_and(|read| sii::to_text(read) == sii::to_text(info));
        if !same {
            return Err(Error::NotVerified("info.sii differs".into()));
        }
    }
    Ok(())
}

/// Writes a slot's save into a new slot next to it (the next free number in the profile's `save`
/// folder), named `name`, leaving the original untouched. The original's other files (the preview
/// pictures) are copied along. Returns the new slot's folder.
pub fn save_as_new_slot(game: Game, slot: &LoadedSlot, name: &str) -> Result<PathBuf> {
    // Not while the game runs, unlike writing a slot it already has: whether a running game
    // lists a save folder that appeared after it started isn't known (docs/decisions.md,
    // 2026-12-02).
    if is_game_running(game) {
        return Err(Error::GameRunning);
    }
    let saves = slot
        .dir
        .parent()
        .ok_or_else(|| Error::NotASlot(slot.dir.clone()))?;
    let next = std::fs::read_dir(saves)
        .map_err(io("couldn't read", saves))?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    let dir = saves.join(next.to_string());
    std::fs::create_dir(&dir).map_err(io("couldn't create the new slot", &dir))?;

    // The pictures and anything else the slot has; the save and its summary are written below.
    let entries = std::fs::read_dir(&slot.dir).map_err(io("couldn't read", &slot.dir))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        if path.is_file() && file_name != "game.sii" && file_name != "info.sii" {
            std::fs::copy(&path, dir.join(&file_name)).map_err(io("couldn't copy", &path))?;
        }
    }

    let info = slot.info.clone().map(|mut info| {
        crate::info::set_name(&mut info, name);
        info
    });
    let written = write_slot(&dir, &slot.game, info.as_ref())
        .and_then(|()| verify(&dir, &slot.game, info.as_ref()));
    if let Err(error) = written {
        // A new slot that didn't come out right isn't left behind for the game to find.
        let _ = std::fs::remove_dir_all(&dir);
        return Err(error);
    }
    Ok(dir)
}

/// Writes a slot's save over another slot of the same profile (`target`, a folder the game
/// already has), after backing that one up, leaving the original untouched. The target keeps its
/// name in the game's list; the original's pictures replace its own, so the list shows the right
/// truck. For Steam Cloud profiles this is how to keep an edited copy: the game lists only files
/// Steam knows, and a slot the game made is one.
pub fn save_over(
    game: Game,
    slot: &LoadedSlot,
    target: &Path,
    backups_root: &Path,
    profile: &str,
) -> Result<Backup> {
    refuse_while_running(game, target)?;
    if !target.join("game.sii").is_file() {
        return Err(Error::NotASlot(target.to_path_buf()));
    }
    // The target's name, so the slot the player picked is still found by it.
    let target_name = load(target)
        .ok()
        .and_then(|loaded| loaded.info)
        .and_then(|info| crate::info::SlotInfo::read(&info).name);
    let backup = back_up(target, backups_root, profile)?;

    let info = slot.info.clone().map(|mut info| {
        if let Some(name) = &target_name {
            crate::info::set_name(&mut info, name);
        }
        info
    });
    let written = copy_pictures(&slot.dir, target)
        .and_then(|()| write_slot(target, &slot.game, info.as_ref()))
        .and_then(|()| verify(target, &slot.game, info.as_ref()));
    if let Err(error) = written {
        // Put the target back as it was; the backup is still there either way.
        copy_files(&backup.dir, target)?;
        return Err(error);
    }
    Ok(backup)
}

/// Copies a slot's other files (its pictures: everything but `game.sii` and `info.sii`) over
/// another slot's, each replaced atomically.
fn copy_pictures(from: &Path, to: &Path) -> Result<()> {
    for path in files_by_name(from)? {
        let file_name = path.file_name().unwrap_or_default();
        if file_name != "game.sii" && file_name != "info.sii" {
            let bytes = std::fs::read(&path).map_err(io("couldn't read", &path))?;
            write_atomically(&to.join(file_name), &bytes)?;
        }
    }
    Ok(())
}

/// The files in a folder (not its folders), by name. A folder lists its files in whatever order
/// its disk keeps them, which differs between disks: going by name makes copying them happen the
/// same way everywhere, so what a test sees is what a player's PC does.
fn files_by_name(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir).map_err(io("couldn't read", dir))?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    Ok(files)
}

/// Copies a slot's files into a new, timestamped backup folder.
pub fn back_up(slot_dir: &Path, backups_root: &Path, profile: &str) -> Result<Backup> {
    let slot_name = slot_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "slot".to_string());
    let made_at = crate::time::utc_timestamp(std::time::SystemTime::now());
    let mut dir = backups_root.join(profile).join(&slot_name).join(&made_at);
    // Two saves in the same second get separate folders.
    let mut attempt = 1;
    while dir.exists() {
        attempt += 1;
        dir = backups_root
            .join(profile)
            .join(&slot_name)
            .join(format!("{made_at} ({attempt})"));
    }
    std::fs::create_dir_all(&dir).map_err(io("couldn't create the backup folder", &dir))?;

    let entries = std::fs::read_dir(slot_dir).map_err(io("couldn't read", slot_dir))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            let target = dir.join(entry.file_name());
            std::fs::copy(&path, &target).map_err(io("couldn't back up", &path))?;
        }
    }
    Ok(Backup { dir, made_at })
}

/// A slot's backups, newest first.
pub fn backups(backups_root: &Path, profile: &str, slot_name: &str) -> Vec<Backup> {
    let Ok(entries) = std::fs::read_dir(backups_root.join(profile).join(slot_name)) else {
        return Vec::new();
    };
    let mut found: Vec<Backup> = entries
        .flatten()
        .filter(|entry| entry.path().join("game.sii").is_file())
        .map(|entry| Backup {
            dir: entry.path(),
            made_at: entry.file_name().to_string_lossy().into_owned(),
        })
        .collect();
    found.sort_by(|a, b| b.made_at.cmp(&a.made_at));
    found
}

/// Puts a backup back into its slot. What's in the slot now is backed up first, so restoring
/// can be undone too.
pub fn restore(
    game: Game,
    backup: &Backup,
    slot_dir: &Path,
    backups_root: &Path,
    profile: &str,
) -> Result<Backup> {
    refuse_while_running(game, slot_dir)?;
    let before = back_up(slot_dir, backups_root, profile)?;
    copy_files(&backup.dir, slot_dir)?;
    Ok(before)
}

/// Copies every file of one folder into another, by name, each replaced atomically.
fn copy_files(from: &Path, to: &Path) -> Result<()> {
    for path in files_by_name(from)? {
        let bytes = std::fs::read(&path).map_err(io("couldn't read", &path))?;
        write_atomically(&to.join(path.file_name().unwrap_or_default()), &bytes)?;
    }
    Ok(())
}

/// Writes a file by writing a temporary one beside it and moving it into place, so the file is
/// only ever the old one or the whole new one: the bytes are all there before anything is
/// replaced, and they're on the disk (flushed) before the move, so a crash or a power cut right
/// after it can't leave an empty file where the save was.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write as _;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tse-writing");
    let temporary = PathBuf::from(temporary);
    let written = std::fs::File::create(&temporary).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    if let Err(error) = written {
        // Half a temporary file is no use to anyone.
        let _ = std::fs::remove_file(&temporary);
        return Err(io("couldn't write", &temporary)(error));
    }
    std::fs::rename(&temporary, path).map_err(|error| {
        // The old file is still there, whole; the new one isn't wanted lying beside it.
        let _ = std::fs::remove_file(&temporary);
        io("couldn't replace", path)(error)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::Career;

    #[test]
    fn the_running_game_keeps_only_its_own_slots() {
        for folder in [
            "autosave",
            "autosave_drive",
            "autosave_job_3",
            "quicksave",
            "multiplayer_backup",
        ] {
            assert!(
                game_writes_slot(Path::new("save").join(folder).as_path()),
                "{folder}"
            );
        }
        for folder in ["1", "12", "my copy"] {
            assert!(
                !game_writes_slot(Path::new("save").join(folder).as_path()),
                "{folder}"
            );
        }
    }

    #[test]
    fn a_refusal_says_why() {
        assert!(matches!(refusal(true, false), Err(Error::GameRunning)));
        assert!(matches!(refusal(true, true), Err(Error::GameRunning)));
        assert!(matches!(
            refusal(false, true),
            Err(Error::GameHasSaveLoaded)
        ));
        assert!(refusal(false, false).is_ok());
    }

    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n experience_points: 10\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 100\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: berlin\r\n}\r\n\r\n}\r\n";

    /// A scratch folder for one test, removed when it ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("tse-test-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("creates the scratch folder");
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn saves_with_a_backup_and_restores_it() {
        let scratch = Scratch::new("save");
        let slot_dir = scratch.0.join("profile/save/9");
        let backups_root = scratch.0.join("backups");
        std::fs::create_dir_all(&slot_dir).expect("creates the slot");
        std::fs::write(slot_dir.join("game.sii"), SAVE).expect("writes the save");
        std::fs::write(slot_dir.join("preview.tga"), b"picture").expect("writes the preview");

        let mut slot = load(&slot_dir).expect("loads");
        let mut career = Career::read(&slot.game).expect("reads the career");
        career.money = 5_000;
        career.write(&mut slot.game).expect("changes it");
        let backup = save(Game::Ets2, &mut slot, &backups_root, "John").expect("saves");

        // The slot has the change; the backup has the original, and every other file too.
        let saved = load(&slot_dir).expect("loads again");
        assert_eq!(Career::read(&saved.game).expect("reads").money, 5_000);
        assert_eq!(
            std::fs::read_to_string(backup.dir.join("game.sii")).expect("backup"),
            SAVE
        );
        assert!(backup.dir.join("preview.tga").is_file());
        assert!(!slot_dir.join("game.sii.tse-writing").exists());
        assert_eq!(backups(&backups_root, "John", "9"), vec![backup.clone()]);

        // Restoring puts the original back, and backs up the changed one first.
        let before_restore =
            restore(Game::Ets2, &backup, &slot_dir, &backups_root, "John").expect("restores");
        let restored = load(&slot_dir).expect("loads the restored save");
        assert_eq!(Career::read(&restored.game).expect("reads").money, 100);
        assert!(before_restore.dir.join("game.sii").is_file());
        assert_eq!(backups(&backups_root, "John", "9").len(), 2);
    }

    #[test]
    fn refuses_to_write_over_a_save_made_since_it_was_read() {
        let scratch = Scratch::new("changed-on-disk");
        let slot_dir = scratch.0.join("profile/save/4");
        let backups_root = scratch.0.join("backups");
        std::fs::create_dir_all(&slot_dir).expect("creates the slot");
        std::fs::write(slot_dir.join("game.sii"), SAVE).expect("writes the save");

        // Saving twice from the same slot: the editor's own write isn't a change on disk.
        let mut slot = load(&slot_dir).expect("loads");
        assert!(!changed_on_disk(&slot));
        save(Game::Ets2, &mut slot, &backups_root, "John").expect("saves");
        assert!(!changed_on_disk(&slot));
        save(Game::Ets2, &mut slot, &backups_root, "John").expect("saves again");

        // The game saves over it (a later time, set outright: two writes can share a tick).
        let file = std::fs::File::options()
            .write(true)
            .open(slot_dir.join("game.sii"))
            .expect("opens the save");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        file.set_modified(later).expect("sets its time");
        drop(file);
        assert!(changed_on_disk(&slot));
        assert!(matches!(
            save(Game::Ets2, &mut slot, &backups_root, "John"),
            Err(Error::ChangedOnDisk)
        ));
        // Nothing was written, not even a backup.
        assert_eq!(backups(&backups_root, "John", "4").len(), 2);
    }

    #[test]
    fn verifying_catches_a_save_that_reads_back_different() {
        let scratch = Scratch::new("verify");
        std::fs::write(scratch.0.join("game.sii"), SAVE).expect("writes the save");
        let slot = load(&scratch.0).expect("loads");
        assert!(verify(&scratch.0, &slot.game, None).is_ok());

        let mut other = slot.game.clone();
        let mut career = Career::read(&other).expect("reads the career");
        career.money = 1;
        career.write(&mut other).expect("changes it");
        assert!(matches!(
            verify(&scratch.0, &other, None),
            Err(Error::NotVerified(_))
        ));
    }

    #[test]
    fn saves_as_a_new_slot_leaving_the_original_alone() {
        let scratch = Scratch::new("new-slot");
        let saves = scratch.0.join("profile/save");
        let original = saves.join("3");
        std::fs::create_dir_all(&original).expect("creates the slot");
        std::fs::create_dir_all(saves.join("autosave")).expect("creates another slot");
        std::fs::write(original.join("game.sii"), SAVE).expect("writes the save");
        std::fs::write(
            original.join("info.sii"),
            "SiiNunit\r\n{\r\nsave_container : _nameless.9 {\r\n name: \"Old\"\r\n}\r\n\r\n}\r\n",
        )
        .expect("writes the summary");
        std::fs::write(original.join("preview.tga"), b"picture").expect("writes the preview");

        let mut slot = load(&original).expect("loads");
        let mut career = Career::read(&slot.game).expect("reads");
        career.money = 9_000;
        career.write(&mut slot.game).expect("changes it");
        let dir = save_as_new_slot(Game::Ets2, &slot, "Old (edited)").expect("saves");

        assert_eq!(dir, saves.join("4"));
        assert_eq!(
            std::fs::read_to_string(original.join("game.sii")).expect("original"),
            SAVE
        );
        let copy = load(&dir).expect("loads the copy");
        assert_eq!(Career::read(&copy.game).expect("reads").money, 9_000);
        let info = crate::info::SlotInfo::read(copy.info.as_ref().expect("has a summary"));
        assert_eq!(info.name.as_deref(), Some("Old (edited)"));
        assert!(dir.join("preview.tga").is_file());
    }

    #[test]
    fn saves_over_another_slot_keeping_its_name() {
        let scratch = Scratch::new("save-over");
        let saves = scratch.0.join("profile/save");
        let (original, target) = (saves.join("3"), saves.join("5"));
        let summary = |name: &str| {
            format!(
                "SiiNunit\r\n{{\r\nsave_container : _nameless.9 {{\r\n name: \"{name}\"\r\n}}\r\n\r\n}}\r\n"
            )
        };
        for (dir, name) in [(&original, "Main"), (&target, "Spare")] {
            std::fs::create_dir_all(dir).expect("creates the slot");
            std::fs::write(dir.join("game.sii"), SAVE).expect("writes the save");
            std::fs::write(dir.join("info.sii"), summary(name)).expect("writes the summary");
        }
        std::fs::write(original.join("preview.tga"), b"main picture").expect("writes the preview");
        std::fs::write(target.join("preview.tga"), b"spare picture").expect("writes the preview");

        let mut slot = load(&original).expect("loads");
        let mut career = Career::read(&slot.game).expect("reads");
        career.money = 7_000;
        career.write(&mut slot.game).expect("changes it");
        let backups_root = scratch.0.join("backups");
        save_over(Game::Ets2, &slot, &target, &backups_root, "John").expect("saves");

        assert_eq!(
            std::fs::read_to_string(original.join("game.sii")).expect("original"),
            SAVE,
            "the original is untouched"
        );
        let written = load(&target).expect("loads the target");
        assert_eq!(Career::read(&written.game).expect("reads").money, 7_000);
        let info = crate::info::SlotInfo::read(written.info.as_ref().expect("has a summary"));
        assert_eq!(info.name.as_deref(), Some("Spare"), "it keeps its name");
        assert_eq!(
            std::fs::read(target.join("preview.tga")).expect("reads"),
            b"main picture"
        );
        assert_eq!(
            backups(&backups_root, "John", "5").len(),
            1,
            "the target was backed up"
        );
    }

    /// The files in a folder whose name ends in `.tse-writing`: temporary files left behind.
    fn left_behind(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .expect("reads the folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tse-writing"))
            .collect()
    }

    #[test]
    fn a_write_that_fails_leaves_the_old_file_whole() {
        let scratch = Scratch::new("write-fails");
        let file = scratch.0.join("game.sii");
        std::fs::write(&file, SAVE).expect("writes the save");

        // The temporary file can't be made (a folder has its name): the save is untouched.
        let blocker = scratch.0.join("game.sii.tse-writing");
        std::fs::create_dir(&blocker).expect("creates the blocker");
        assert!(write_atomically(&file, b"new").is_err());
        assert_eq!(std::fs::read_to_string(&file).expect("reads"), SAVE);
        std::fs::remove_dir(&blocker).expect("removes the blocker");

        // It can't be moved into place (the place is a folder with something in it): nothing
        // is replaced, and the temporary file is cleaned up.
        let busy = scratch.0.join("busy");
        std::fs::create_dir_all(busy.join("inside")).expect("creates the folder");
        assert!(write_atomically(&busy, b"new").is_err());
        assert!(busy.join("inside").is_dir());
        assert!(left_behind(&scratch.0).is_empty());

        // And a write that works replaces the file whole, with nothing left beside it.
        write_atomically(&file, b"new").expect("writes");
        assert_eq!(std::fs::read(&file).expect("reads"), b"new");
        assert!(left_behind(&scratch.0).is_empty());
    }

    #[test]
    fn save_over_that_fails_puts_the_target_back() {
        let scratch = Scratch::new("save-over-fails");
        let saves = scratch.0.join("profile/save");
        let (original, target) = (saves.join("3"), saves.join("5"));
        for dir in [&original, &target] {
            std::fs::create_dir_all(dir).expect("creates the slot");
            std::fs::write(dir.join("game.sii"), SAVE).expect("writes the save");
        }
        // Pictures are copied by name: `photo.tga` is replaced first, then `preview.tga` can't be
        // (a folder, with something in it, has its name), so the target must be put back.
        std::fs::write(original.join("photo.tga"), b"main photo").expect("writes a picture");
        std::fs::write(original.join("preview.tga"), b"main picture").expect("writes a picture");
        std::fs::write(target.join("photo.tga"), b"spare photo").expect("writes a picture");
        std::fs::create_dir_all(target.join("preview.tga").join("inside")).expect("blocks it");

        let mut slot = load(&original).expect("loads");
        let mut career = Career::read(&slot.game).expect("reads");
        career.money = 7_000;
        career.write(&mut slot.game).expect("changes it");
        let backups_root = scratch.0.join("backups");
        assert!(save_over(Game::Ets2, &slot, &target, &backups_root, "John").is_err());

        // Everything in the target is as it was: the photo replaced first is the target's again.
        assert_eq!(
            std::fs::read_to_string(target.join("game.sii")).expect("reads"),
            SAVE
        );
        assert_eq!(
            std::fs::read(target.join("photo.tga")).expect("reads"),
            b"spare photo"
        );
        assert!(left_behind(&target).is_empty());
        assert_eq!(backups(&backups_root, "John", "5").len(), 1);
    }

    #[test]
    fn refuses_a_folder_that_isnt_a_slot() {
        let scratch = Scratch::new("not-a-slot");
        assert!(matches!(load(&scratch.0), Err(Error::NotASlot(_))));
    }
}
