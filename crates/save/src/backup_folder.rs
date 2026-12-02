//! Where backups may go, and moving them when the player chooses another folder.
//!
//! Backups are kept outside the game's own folders: Steam Cloud uploads whatever is in a
//! profile's cloud folder, and the game reads every folder in its `profiles` folder as a profile.
//! So a folder inside any place the game or Steam keeps saves is refused, as is one that can't be
//! written. Moving copies every file first and deletes the originals only once all of them are
//! copied: a move that fails part way leaves the backups where they were.

use std::path::{Path, PathBuf};

use crate::{Error, Game, Result};

/// Why a folder can't hold backups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackupFolderProblem {
    /// It's inside a folder the game or Steam Cloud keeps saves in (that folder).
    InsideSaves(PathBuf),
    /// Nothing can be written there (no access, a read-only drive, gone).
    NotWritable,
}

/// The folders the game and Steam keep saves in, for both games: each Steam account's cloud
/// folder (`…\userdata\<id>\<app id>\remote`), the game's folder in Documents (its `profiles` and
/// more), and the folders of profiles the player added (`added`, as the start screen keeps them).
pub fn save_folders(added: &[PathBuf]) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    for game in Game::ALL {
        for folder in crate::search(game, added).folders {
            let dir = match folder.source {
                // `…\remote\profiles` → `…\remote`: Steam uploads all of `remote`.
                crate::Source::Steam => folder.dir.parent().map(Path::to_path_buf),
                // `…\Documents\<game>\profiles` → the game's folder: it keeps more than saves.
                crate::Source::Documents => folder.dir.parent().map(Path::to_path_buf),
                crate::Source::Added => Some(folder.dir),
            };
            folders.extend(dir);
        }
    }
    folders
}

/// Whether `dir` is `folder` or inside it, by their parts, in any letter case on Windows (where
/// `C:\Users` and `c:/users` are one folder). No disk is read: resolve links first if they
/// matter.
pub fn is_within(dir: &Path, folder: &Path) -> bool {
    let parts = |path: &Path| -> Vec<String> {
        path.components()
            .map(|part| {
                let text = part.as_os_str().to_string_lossy();
                if cfg!(windows) {
                    text.to_lowercase()
                } else {
                    text.into_owned()
                }
            })
            .collect()
    };
    let (dir, folder) = (parts(dir), parts(folder));
    !folder.is_empty() && dir.len() >= folder.len() && dir[..folder.len()] == folder[..]
}

/// Why `dir` can't hold backups, if it can't: inside one of `save_folders` (compared as they
/// are and resolved on disk, so a link or a drive written two ways is caught), or not writable.
/// Leaves no folder behind that wasn't there: the first backup makes it.
pub fn backup_folder_problem(dir: &Path, save_folders: &[PathBuf]) -> Option<BackupFolderProblem> {
    let resolved = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    for folder in save_folders {
        if is_within(dir, folder) || is_within(&resolved(dir), &resolved(folder)) {
            return Some(BackupFolderProblem::InsideSaves(folder.clone()));
        }
    }
    if !is_writable(dir) {
        return Some(BackupFolderProblem::NotWritable);
    }
    None
}

/// Whether a file can be made in `dir`, tried with a small one that's deleted again. A folder
/// made for the try is deleted again too (only `dir` itself: the folder it's in was picked, so
/// it's there).
fn is_writable(dir: &Path) -> bool {
    let was_there = dir.is_dir();
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".truck-save-editor-write-test");
    let is_written = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    if !was_there {
        let _ = std::fs::remove_dir(dir);
    }
    is_written
}

/// Whether there's anything in a backups folder to move.
pub fn has_backups(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some())
}

/// Moves everything in the backups folder `from` into `to` (made if it isn't there), keeping its
/// layout. Every file is copied first; only when all of them are copied are the originals
/// deleted. If a copy fails, the copies made so far are deleted again and the originals stay, so
/// a backup is never lost. A file already in `to` under the same name is kept, not replaced, and
/// its original is kept too. Returns how many files moved.
pub fn move_backups(from: &Path, to: &Path) -> Result<usize> {
    if is_within(to, from) || is_within(from, to) {
        return Err(Error::Io {
            action: "moving backups to",
            path: to.to_path_buf(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "one backups folder is inside the other",
            ),
        });
    }
    let mut files = Vec::new();
    list_files(from, Path::new(""), &mut files).map_err(|source| Error::Io {
        action: "reading the backups in",
        path: from.to_path_buf(),
        source,
    })?;

    // Copy, remembering what was made, to take it back if something fails.
    let mut copied: Vec<PathBuf> = Vec::new();
    let mut kept: Vec<PathBuf> = Vec::new();
    for relative in &files {
        let (source, target) = (from.join(relative), to.join(relative));
        if target.exists() {
            kept.push(relative.clone());
            continue;
        }
        let result = target
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| copy_checked(&source, &target));
        if let Err(source) = result {
            for made in &copied {
                let _ = std::fs::remove_file(made);
            }
            return Err(Error::Io {
                action: "copying a backup to",
                path: target,
                source,
            });
        }
        copied.push(target);
    }

    // Everything is in the new folder: the originals can go (those not copied stay).
    for relative in files.iter().filter(|relative| !kept.contains(relative)) {
        let _ = std::fs::remove_file(from.join(relative));
    }
    remove_empty_folders(from);
    Ok(copied.len())
}

/// Every file under `dir`, as paths relative to it.
fn list_files(dir: &Path, relative: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir.join(relative))? {
        let entry = entry?;
        let path = relative.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            list_files(dir, &path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Copies a file and checks the copy is as long as the original.
fn copy_checked(source: &Path, target: &Path) -> std::io::Result<()> {
    let written = std::fs::copy(source, target)?;
    let length = std::fs::metadata(source)?.len();
    if written != length {
        return Err(std::io::Error::other("a copy came out shorter"));
    }
    Ok(())
}

/// Deletes the folders under `dir` (and `dir`) that are left empty. One that still holds a file
/// stays.
fn remove_empty_folders(dir: &Path) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                remove_empty_folders(&entry.path());
            }
        }
    }
    // Fails, as it should, while anything is left in it.
    let _ = std::fs::remove_dir(dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own under the system's temporary folder, deleted when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("tse-backup-folder-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("scratch folder");
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("has a parent")).expect("folder");
        std::fs::write(path, text).expect("file");
    }

    #[test]
    fn a_folder_inside_another_is_within_it() {
        let saves = Path::new("/home/someone/Documents/Euro Truck Simulator 2");
        assert!(is_within(saves, saves));
        assert!(is_within(&saves.join("profiles").join("4A6F686E"), saves));
        assert!(!is_within(Path::new("/home/someone/Documents"), saves));
        // A name that only starts the same is another folder.
        assert!(!is_within(
            Path::new("/home/someone/Documents/Euro Truck Simulator 2 backups"),
            saves
        ));
        assert!(!is_within(Path::new("/elsewhere"), Path::new("")));
    }

    #[test]
    fn a_folder_inside_the_saves_is_refused_and_another_taken() {
        let scratch = Scratch::new("refuse");
        let saves = scratch.0.join("Euro Truck Simulator 2");
        let inside = saves.join("profiles").join("backups");
        assert_eq!(
            backup_folder_problem(&inside, std::slice::from_ref(&saves)),
            Some(BackupFolderProblem::InsideSaves(saves.clone()))
        );
        let elsewhere = scratch.0.join("Backups");
        assert_eq!(
            backup_folder_problem(&elsewhere, std::slice::from_ref(&saves)),
            None
        );
        assert!(
            !elsewhere.exists(),
            "the folder made for the try is gone again"
        );
        // One that's there already stays, without the test file.
        std::fs::create_dir_all(&elsewhere).expect("makes the folder");
        assert_eq!(backup_folder_problem(&elsewhere, &[saves]), None);
        assert!(elsewhere.is_dir() && !has_backups(&elsewhere));
    }

    #[test]
    fn backups_move_with_their_layout() {
        let scratch = Scratch::new("move");
        let (from, to) = (scratch.0.join("old"), scratch.0.join("new"));
        write(&from.join("4A6F686E/1/2026-01-02 03-04-05/game.sii"), "one");
        write(&from.join("4A6F686E/1/2026-01-02 03-04-05/info.sii"), "two");
        write(
            &from.join("4A6F686E/profile/2026-01-03 00-00-00/profile.sii"),
            "three",
        );
        // Already in the new folder: kept as it is, and its original isn't deleted.
        write(
            &to.join("4A6F686E/1/2026-01-02 03-04-05/info.sii"),
            "there first",
        );

        assert_eq!(move_backups(&from, &to).expect("moves"), 2);
        let read = |path: &str| std::fs::read_to_string(to.join(path)).expect("moved");
        assert_eq!(read("4A6F686E/1/2026-01-02 03-04-05/game.sii"), "one");
        assert_eq!(
            read("4A6F686E/1/2026-01-02 03-04-05/info.sii"),
            "there first"
        );
        assert_eq!(
            read("4A6F686E/profile/2026-01-03 00-00-00/profile.sii"),
            "three"
        );
        assert!(
            !from
                .join("4A6F686E/1/2026-01-02 03-04-05/game.sii")
                .exists()
        );
        assert!(
            from.join("4A6F686E/1/2026-01-02 03-04-05/info.sii")
                .is_file()
        );
        assert!(
            !from.join("4A6F686E/profile").exists(),
            "emptied folders go"
        );
    }

    #[test]
    fn a_move_into_itself_changes_nothing() {
        let scratch = Scratch::new("inside");
        let from = scratch.0.join("old");
        write(&from.join("a/b/game.sii"), "one");
        assert!(move_backups(&from, &from.join("a")).is_err());
        assert!(from.join("a/b/game.sii").is_file());
    }

    #[test]
    fn a_failed_move_keeps_the_originals_and_takes_back_its_copies() {
        let scratch = Scratch::new("fail");
        let (from, to) = (scratch.0.join("old"), scratch.0.join("new"));
        write(&from.join("p/1/a/game.sii"), "one");
        write(&from.join("p/2/b/game.sii"), "two");
        // A file where a folder must go: copying under it fails.
        write(&to.join("p/2"), "in the way");

        assert!(move_backups(&from, &to).is_err());
        assert!(from.join("p/1/a/game.sii").is_file());
        assert!(from.join("p/2/b/game.sii").is_file());
        assert!(!to.join("p/1/a/game.sii").exists(), "copies taken back");
    }
}
