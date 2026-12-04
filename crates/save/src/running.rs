//! What the running game makes of a slot written while it runs.
//!
//! Since 1.50 the game keeps every file it reads in a cache, by its path, until it restarts (SCS
//! said so on their forum; tried in the game, docs/decisions.md 2026-12-02). Loading a save it
//! has read before gives the copy it kept, not what's on disk now. Saving over a slot in the game
//! clears that copy, so the next load reads the file again.
//!
//! So a slot written while the game runs reaches the game only when the game hasn't loaded it
//! since it last saved it. The game's log says when it loaded what (`game.log.txt`, beside the
//! `profiles` folder, written afresh every time the game starts):
//!
//! ```text
//! 00:06:30.321 : Loading save. Type: 5, slot: 2, path: <MEMFILE><UFS>/home/profiles/<profile>/save/2/game.sii
//! ```
//!
//! The time is since the game started. When the game last saved a slot, its preview picture says
//! (`preview.tga`): the game writes it with every save, and the editor never does.

use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::game::Game;

/// How much later than a load a save must be to count as after it. The log's times count from
/// when the game wrote its first line, and the game's start time is known to the second: the
/// two may be a few seconds apart, and this always leans towards "the game has it loaded".
const SLACK: Duration = Duration::from_secs(10);

/// When the game was started, if it's running. (Under WSL this only sees Linux processes, so it
/// never finds the game.)
pub fn game_started(game: Game) -> Option<SystemTime> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let Ok(mut system) = System::new() else {
        return None;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    game.process_names()
        .iter()
        .flat_map(|name| system.processes_by_exact_name(std::ffi::OsStr::new(name)))
        .map(|process| SystemTime::UNIX_EPOCH + Duration::from_secs(process.start_time()))
        // The newest, if there are ever two: it's the one that will load the save.
        .max()
}

/// Whether the game, running since `started`, has this slot loaded from before it last saved it,
/// so loading it again would give the game's own copy and not what's on disk. When that can't be
/// told (no log, or not this run's), it says it has: a write it wouldn't see is the one to avoid.
pub fn game_has_loaded(slot_dir: &Path, started: SystemTime) -> bool {
    let Some((log_path, slot_path)) = log_and_slot_path(slot_dir) else {
        return true;
    };
    let is_this_runs_log = std::fs::metadata(&log_path)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|written| written + SLACK >= started);
    if !is_this_runs_log {
        return true;
    }
    let Ok(bytes) = std::fs::read(&log_path) else {
        return true;
    };
    let log = String::from_utf8_lossy(&bytes);
    loaded_since_saved(&log, &slot_path, started, last_saved_by_game(slot_dir))
}

/// The game's log for this slot's profile folder, and the slot's `game.sii` as the log names it
/// (`/home/profiles/<profile>/save/<slot>/game.sii`). The slot is
/// `<game's folder>/<profiles>/<profile>/save/<slot>`, and the log is in the game's folder.
fn log_and_slot_path(slot_dir: &Path) -> Option<(std::path::PathBuf, String)> {
    let slot = slot_dir.file_name()?.to_str()?;
    let save = slot_dir.parent()?;
    let profile_dir = save.parent()?;
    let profile = profile_dir.file_name()?.to_str()?;
    let profiles_dir = profile_dir.parent()?;
    let profiles = profiles_dir.file_name()?.to_str()?;
    let game_dir = profiles_dir.parent()?;
    Some((
        game_dir.join("game.log.txt"),
        format!("/home/{profiles}/{profile}/save/{slot}/game.sii"),
    ))
}

/// When the game last saved this slot: its newest preview file (`preview.tga`, and `preview.mat`
/// and `preview.tobj` where there are those).
fn last_saved_by_game(slot_dir: &Path) -> Option<SystemTime> {
    std::fs::read_dir(slot_dir)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("preview"))
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .max()
}

/// The decision, apart from the disk so it can be tested: whether the game's log shows the slot
/// loaded (`slot_path`, as `log_and_slot_path` gives it) with no save by the game after it.
fn loaded_since_saved(
    log: &str,
    slot_path: &str,
    started: SystemTime,
    saved: Option<SystemTime>,
) -> bool {
    let Some(loaded_after) = last_load(log, slot_path) else {
        // Not loaded since the game started: the first load reads the file.
        return false;
    };
    let loaded = started + loaded_after;
    match saved {
        Some(saved) => saved < loaded + SLACK,
        None => true,
    }
}

/// How long after the game started it last loaded `slot_path`, if it has.
fn last_load(log: &str, slot_path: &str) -> Option<Duration> {
    // Windows paths don't care about case, and the profile's folder name is hex in either.
    let slot_path = slot_path.to_ascii_lowercase();
    // From the end: the newest load is the one that counts.
    log.lines()
        .rev()
        .filter(|line| line.contains("Loading save."))
        .filter(|line| line.trim_end().to_ascii_lowercase().ends_with(&slot_path))
        .find_map(line_time)
}

/// A log line's time (`00:06:30.321 : …`), as time since the game started.
fn line_time(line: &str) -> Option<Duration> {
    let (time, _) = line.split_once(" : ")?;
    let mut parts = time.trim().split(':');
    let hours: u64 = parts.next()?.parse().ok()?;
    let minutes: u64 = parts.next()?.parse().ok()?;
    let seconds: f64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    Some(Duration::from_secs(hours * 3600 + minutes * 60) + Duration::from_secs_f64(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: &str = "/home/profiles/4A6F62/save/3/game.sii";

    /// A made-up log: the game started, loaded slot 3 after 6 minutes, and slot 7 after 8.
    const LOG: &str = "************ : log created on : Monday January 05 2026 @ 10:00:00\r\n\
        00:00:00.000 : [sys] running\r\n\
        00:06:00.500 : Loading save. Type: 5, slot: 3, path: <MEMFILE><UFS>/home/profiles/4a6f62/save/3/game.sii\r\n\
        00:07:00.000 : Current profile saved.\r\n\
        00:08:00.000 : Loading save. Type: 5, slot: 7, path: <MEMFILE><UFS>/home/profiles/4a6f62/save/7/game.sii\r\n";

    fn started() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_607_200)
    }

    fn after(seconds: u64) -> Option<SystemTime> {
        Some(started() + Duration::from_secs(seconds))
    }

    #[test]
    fn reads_the_time_of_a_line() {
        assert_eq!(
            line_time("01:02:03.250 : Loading save."),
            Some(Duration::from_millis(3_723_250))
        );
        assert_eq!(line_time("************ : log created on"), None);
        assert_eq!(line_time("no time here"), None);
    }

    #[test]
    fn finds_the_last_load_of_the_slot_whatever_the_case() {
        assert_eq!(last_load(LOG, SLOT), Some(Duration::from_millis(360_500)));
        assert_eq!(
            last_load(LOG, "/home/profiles/4A6F62/save/1/game.sii"),
            None
        );
        // Another folder of profiles isn't this one.
        assert_eq!(
            last_load(LOG, "/home/steam_profiles/4A6F62/save/3/game.sii"),
            None
        );
    }

    #[test]
    fn a_slot_not_loaded_since_the_game_started_will_be_read() {
        let other = "/home/profiles/4A6F62/save/1/game.sii";
        assert!(!loaded_since_saved(LOG, other, started(), None));
        assert!(!loaded_since_saved(LOG, other, started(), after(30)));
    }

    #[test]
    fn a_slot_loaded_and_not_saved_since_is_the_games_copy() {
        // Saved before it was loaded (or never by the game): the game has it.
        assert!(loaded_since_saved(LOG, SLOT, started(), after(100)));
        assert!(loaded_since_saved(LOG, SLOT, started(), None));
        // Saved a moment after loading: too close to tell apart, so the game has it.
        assert!(loaded_since_saved(LOG, SLOT, started(), after(362)));
    }

    #[test]
    fn a_slot_saved_by_the_game_after_loading_will_be_read() {
        assert!(!loaded_since_saved(LOG, SLOT, started(), after(600)));
    }

    #[test]
    fn the_log_and_slot_path_come_from_the_slot_folder() {
        let slot = Path::new("Documents")
            .join("Euro Truck Simulator 2")
            .join("profiles")
            .join("4A6F62")
            .join("save")
            .join("3");
        let (log, slot_path) = log_and_slot_path(&slot).expect("a slot in a profile");
        assert_eq!(
            log,
            Path::new("Documents")
                .join("Euro Truck Simulator 2")
                .join("game.log.txt")
        );
        assert_eq!(slot_path, SLOT);
    }

    #[test]
    fn without_a_log_the_game_has_it() {
        let slot = std::env::temp_dir()
            .join("tse-no-log")
            .join("profiles")
            .join("4A6F62")
            .join("save")
            .join("3");
        assert!(game_has_loaded(&slot, started()));
    }
}
