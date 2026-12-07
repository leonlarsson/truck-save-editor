//! Live's timings, written to a file, to find where the map falls behind while driving: the
//! snapshots arriving from the plugin, the editor picking them up, and each Live map drawing
//! them. Off unless the player turns it on in Settings (Live log), for a report.
//!
//! The logs go in a folder of their own next to the settings (`Live logs`), one file for each run
//! of the editor, named by when it started (`2026-12-07 20-41-05.txt`, local time, as backups are
//! named), so the drive a report is about is easy to find. A file stops at `FILE_LIMIT` and the
//! log goes on in a new one, named by when it went on; the newest `KEPT` files stay and older
//! ones are deleted. Never more than a few hundred megabytes, then, even left on for days; a
//! drive writes about a megabyte an hour.
//!
//! While anything happens, one line a second says how many of each there were and the longest
//! wait between two, so a stall shows as a long gap on the stage where it starts. The connection
//! to the game ending (the plugin quiet for two seconds, say) gets a line of its own, as it
//! happens. English only: it's for finding a problem, not part of the app's interface. Nothing
//! from a save goes in it.
//!
//! A map that stops while the editor's own work stays quick (each frame laid out and drawn in a
//! few milliseconds) is held up outside the editor: in a test drive, Windows taking a frame while
//! the game kept the graphics card busy.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::APP_NAME;

/// The open log, or `None` while it's off. A `Mutex` because the plugin's snapshots arrive on a
/// thread of their own.
static LOG: Mutex<Option<Log>> = Mutex::new(None);

/// Whether the line a second has started: the first time the log is turned on. It then writes only
/// while the log is on.
static IS_WRITING_SECONDS: AtomicBool = AtomicBool::new(false);

/// How many times something happened since the last line, and the longest wait between two
/// (counting from the one before the line, so a stall across lines still shows).
#[derive(Default)]
struct Tally {
    count: u32,
    longest_gap: Duration,
    last: Option<Instant>,
    /// The longest one took, for what takes time of its own (drawing a frame).
    longest_took: Duration,
}

impl Tally {
    fn note(&mut self, now: Instant) {
        if let Some(last) = self.last {
            self.longest_gap = self.longest_gap.max(now - last);
        }
        self.last = Some(now);
        self.count += 1;
    }

    /// Ready for the next line: the counts start over, the last time is kept.
    fn start_over(&mut self) {
        *self = Tally {
            last: self.last,
            ..Tally::default()
        };
    }
}

/// One map's frames: when they were laid out (the roads worked out) and drawn.
struct MapTally {
    name: &'static str,
    laid_out: Tally,
    drawn: Tally,
    /// Frames drawn while their window wasn't the active one.
    drawn_inactive: u32,
}

/// How big one file gets before the log goes on in a new one: about eight hours of driving.
const FILE_LIMIT: u64 = 10 * 1024 * 1024;
/// How many files are kept: the newest, as the log starts or goes on in a new one.
const KEPT: usize = 10;

struct Log {
    /// Where the lines go: the file (anything written to, in tests).
    file: Box<dyn std::io::Write + Send>,
    /// The folder the files are in, to go on in a new one there (`None` in tests: no files).
    dir: Option<PathBuf>,
    /// How much was written to this file, to go on in a new one at `FILE_LIMIT`.
    written: u64,
    started: Instant,
    /// Snapshots read from the plugin (on the thread that listens for it).
    received: Tally,
    /// Snapshots the editor took in (its look every 15 ms), and the longest one waited for it.
    shown: Tally,
    longest_wait: Duration,
    maps: Vec<MapTally>,
}

/// The folder the logs are in: next to the settings. `None` in tests, which never write one.
pub fn folder() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    Some(dirs::config_dir()?.join(APP_NAME).join("Live logs"))
}

/// The log, locked. A lock poisoned by a panic elsewhere still holds a usable log.
fn lock() -> MutexGuard<'static, Option<Log>> {
    LOG.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts or stops the log as Settings says (called when the editor starts and whenever the
/// settings change).
pub fn follow_settings(cx: &mut gpui_kit::App) {
    let is_wanted = crate::settings::get(cx).writes_live_log;
    if is_wanted == is_on() {
        return;
    }
    if !is_wanted {
        if let Some(mut log) = lock().take() {
            let line = format!("{}  Log turned off.", log.stamp());
            log.write(&line);
        }
        return;
    }
    let Some(dir) = folder() else {
        return;
    };
    match open(&dir, Instant::now(), "started") {
        Ok(log) => *lock() = Some(log),
        Err(error) => eprintln!("Couldn't start the Live log ({error})"),
    }
    if !IS_WRITING_SECONDS.swap(true, Ordering::SeqCst) {
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                write_second();
            }
        })
        .detach();
    }
}

/// Opens a new file in `dir`, named by the time now, for a log that `started` (now, or earlier
/// when it goes on from a full file), and deletes all but the newest `KEPT`. `how`: "started", or
/// "continued" from a full file.
fn open(dir: &Path, started: Instant, how: &str) -> std::io::Result<Log> {
    std::fs::create_dir_all(dir)?;
    let now = chrono::Local::now();
    let name = now.format("%Y-%m-%d %H-%M-%S").to_string();
    // Two in one second (turned off and on again): the next gets the number after the highest
    // there, never one freed by a deleted file, so the order stays the order they started in.
    let highest = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| order(&entry.path()))
                .filter(|(time, _)| *time == name)
                .map(|(_, number)| number)
                .max()
        })
        .unwrap_or(None);
    let path = match highest {
        None => dir.join(format!("{name}.txt")),
        Some(number) => dir.join(format!("{name} ({}).txt", number + 1)),
    };
    let mut file = File::create(&path)?;
    let header = format!(
        "{} {} Live log, {how} {}. Times are this PC's.\n\
         Each line: snapshots received from the plugin, snapshots the editor took in, and each \
         Live map's frames (laid out: the roads worked out; drawn: painted on screen). \"gap\" is \
         the longest wait between two, \"took\" the longest one took.\n",
        APP_NAME,
        env!("CARGO_PKG_VERSION"),
        now.format("%Y-%m-%d %H:%M:%S"),
    );
    file.write_all(header.as_bytes())?;
    file.flush()?;
    delete_all_but_newest(dir);
    Ok(Log {
        file: Box::new(file),
        dir: Some(dir.to_path_buf()),
        written: header.len() as u64,
        started,
        received: Tally::default(),
        shown: Tally::default(),
        longest_wait: Duration::ZERO,
        maps: Vec::new(),
    })
}

/// Deletes the logs in `dir` past the newest `KEPT`. Only the log's own files: named by a date
/// (they start with a digit) and ending in `.txt`, so nothing else put there goes.
fn delete_all_but_newest(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut logs: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            name.starts_with(|first: char| first.is_ascii_digit()) && name.ends_with(".txt")
        })
        .collect();
    logs.sort_by_key(|path| order(path));
    let too_many = logs.len().saturating_sub(KEPT);
    for old in &logs[..too_many] {
        let _ = std::fs::remove_file(old);
    }
}

/// Whether the log is on (turned on in Settings, and its file could be made).
pub fn is_on() -> bool {
    lock().is_some()
}

/// Changes the log, when it's on.
fn with_log(change: impl FnOnce(&mut Log)) {
    if let Some(log) = lock().as_mut() {
        change(log);
    }
}

/// A snapshot arrived from the plugin.
pub fn received() {
    with_log(|log| log.received.note(Instant::now()));
}

/// The connection to the game ended (it quit, or the plugin was quiet too long): said at once.
pub fn lost() {
    with_log(|log| {
        let line = format!("{}  The connection to the game ended.", log.stamp());
        log.write(&line);
    });
}

/// The editor took in a snapshot that arrived `waited` ago.
pub fn shown(waited: Duration) {
    with_log(|log| {
        log.shown.note(Instant::now());
        log.longest_wait = log.longest_wait.max(waited);
    });
}

/// A map laid out a frame (worked out what to draw), which took `took`.
pub fn laid_out(map: &'static str, took: Duration) {
    with_log(|log| {
        let tally = log.map(map);
        tally.laid_out.note(Instant::now());
        tally.laid_out.longest_took = tally.laid_out.longest_took.max(took);
    });
}

/// A map drew a frame, which took `took`, in a window that was (or wasn't) the active one.
pub fn drawn(map: &'static str, took: Duration, is_window_active: bool) {
    with_log(|log| {
        let tally = log.map(map);
        tally.drawn.note(Instant::now());
        tally.drawn.longest_took = tally.drawn.longest_took.max(took);
        if !is_window_active {
            tally.drawn_inactive += 1;
        }
    });
}

/// Writes the last second's line, if anything happened in it (called once a second).
fn write_second() {
    with_log(|log| {
        let anything = log.received.count > 0
            || log.shown.count > 0
            || log.maps.iter().any(|map| map.drawn.count > 0);
        if anything {
            let line = log.line();
            log.write(&line);
        }
        log.received.start_over();
        log.shown.start_over();
        log.longest_wait = Duration::ZERO;
        for map in &mut log.maps {
            map.laid_out.start_over();
            map.drawn.start_over();
            map.drawn_inactive = 0;
        }
    });
}

impl Log {
    fn map(&mut self, name: &'static str) -> &mut MapTally {
        // A few maps at most: a search is as quick as anything.
        let index = match self.maps.iter().position(|map| map.name == name) {
            Some(index) => index,
            None => {
                self.maps.push(MapTally {
                    name,
                    laid_out: Tally::default(),
                    drawn: Tally::default(),
                    drawn_inactive: 0,
                });
                self.maps.len() - 1
            }
        };
        &mut self.maps[index]
    }

    /// The time of day and the time since the log started: `14:02:31.004 (+123.4 s)`.
    fn stamp(&self) -> String {
        format!(
            "{} (+{:.1} s)",
            clock(),
            self.started.elapsed().as_secs_f32()
        )
    }

    fn line(&self) -> String {
        let mut line = format!(
            "{}  received {}{} | took in {}{}, longest wait {}",
            self.stamp(),
            self.received.count,
            gap(&self.received),
            self.shown.count,
            gap(&self.shown),
            seconds(self.longest_wait),
        );
        for map in &self.maps {
            line.push_str(&format!(
                " | {}: laid out {}{}, took {}; drawn {}{}, took {}",
                map.name,
                map.laid_out.count,
                gap(&map.laid_out),
                milliseconds(map.laid_out.longest_took),
                map.drawn.count,
                gap(&map.drawn),
                milliseconds(map.drawn.longest_took),
            ));
            if map.drawn_inactive > 0 {
                line.push_str(&format!(
                    " ({} while its window wasn't active)",
                    map.drawn_inactive
                ));
            }
        }
        line
    }

    /// Writes a line, straight to the disk (the editor may be closed, or crash, at any time).
    /// Past `FILE_LIMIT`, the log goes on in a new file.
    fn write(&mut self, line: &str) {
        let _ = writeln!(self.file, "{line}");
        let _ = self.file.flush();
        self.written += line.len() as u64 + 1;
        if self.written >= FILE_LIMIT
            && let Some(dir) = self.dir.clone()
            && let Ok(next) = open(&dir, self.started, "continued")
        {
            // The new file, and the counts so far: a line a second goes on as before.
            self.file = next.file;
            self.written = next.written;
        }
    }
}

/// ` (gap 0.10 s)`, or nothing before there are two to wait between.
fn gap(tally: &Tally) -> String {
    if tally.longest_gap.is_zero() {
        String::new()
    } else {
        format!(" (gap {})", seconds(tally.longest_gap))
    }
}

fn seconds(duration: Duration) -> String {
    format!("{:.2} s", duration.as_secs_f32())
}

fn milliseconds(duration: Duration) -> String {
    format!("{:.1} ms", duration.as_secs_f32() * 1000.0)
}

/// Where a log goes among the others, oldest first: by its time, then by its number when two
/// started in one second (`20-41-05.txt` before `20-41-05 (2).txt`, which a plain sort of the
/// names would turn round).
fn order(path: &Path) -> (String, u32) {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("");
    if let Some((time, rest)) = stem.split_once(" (")
        && let Some(number) = rest
            .strip_suffix(')')
            .and_then(|number| number.parse().ok())
    {
        return (time.to_string(), number);
    }
    (stem.to_string(), 1)
}

/// The time of day on this PC, to the millisecond: `14:02:31.004`.
fn clock() -> String {
    chrono::Local::now().format("%H:%M:%S%.3f").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each test, gone when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("tse-test-live-logs-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            Folder(dir)
        }

        /// The files in it, oldest first.
        fn files(&self) -> Vec<PathBuf> {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&self.0)
                .map(|entries| {
                    entries
                        .filter_map(|entry| entry.ok().map(|e| e.path()))
                        .collect()
                })
                .unwrap_or_default();
            files.sort_by_key(|path| order(path));
            files
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn each_run_has_a_file_and_only_the_newest_stay() {
        let folder = Folder::new("runs");
        std::fs::create_dir_all(&folder.0).expect("makes the folder");
        // Something of the player's own in the folder stays, whatever happens to the logs.
        let own = folder.0.join("notes.txt");
        std::fs::write(&own, "mine").expect("writes a file");
        for run in 0..KEPT + 3 {
            let mut log = open(&folder.0, Instant::now(), "started").expect("opens a log");
            log.write(&format!("run {run}"));
        }
        let files = folder.files();
        assert!(own.exists());
        let logs: Vec<String> = files
            .iter()
            .filter(|path| **path != own)
            .map(|path| std::fs::read_to_string(path).expect("reads a log"))
            .collect();
        assert_eq!(logs.len(), KEPT);
        // The oldest three went; the newest are there, in order.
        assert!(logs[0].contains("run 3"), "{}", logs[0]);
        assert!(logs[KEPT - 1].contains(&format!("run {}", KEPT + 2)));
    }

    #[test]
    fn a_full_file_goes_on_in_a_new_one() {
        let folder = Folder::new("full");
        let mut log = open(&folder.0, Instant::now(), "started").expect("opens a log");
        log.write(&"x".repeat(FILE_LIMIT as usize));
        log.write("after");
        let files = folder.files();
        assert_eq!(files.len(), 2);
        let next = std::fs::read_to_string(&files[1]).expect("reads the new file");
        assert!(next.contains("Live log, continued"), "{next}");
        assert!(next.contains("after"));
    }

    #[test]
    fn a_tally_keeps_the_longest_gap_across_lines() {
        let start = Instant::now();
        let mut tally = Tally::default();
        tally.note(start);
        tally.note(start + Duration::from_millis(100));
        assert_eq!(tally.count, 2);
        assert_eq!(tally.longest_gap, Duration::from_millis(100));
        // A new line: the count starts over, but a stall from the last one on still counts.
        tally.start_over();
        tally.note(start + Duration::from_millis(5100));
        assert_eq!(tally.count, 1);
        assert_eq!(tally.longest_gap, Duration::from_millis(5000));
    }

    #[test]
    fn a_line_says_each_stage_and_each_map() {
        let mut log = Log {
            file: Box::new(std::io::sink()),
            dir: None,
            written: 0,
            started: Instant::now(),
            received: Tally::default(),
            shown: Tally::default(),
            longest_wait: Duration::from_millis(12),
            maps: Vec::new(),
        };
        let start = Instant::now();
        log.received.note(start);
        log.received.note(start + Duration::from_millis(110));
        log.map("Live page").drawn.note(start);
        log.map("Live page").drawn_inactive = 3;
        let line = log.line();
        assert!(line.contains("received 2 (gap 0.11 s)"), "{line}");
        assert!(line.contains("took in 0, longest wait 0.01 s"), "{line}");
        assert!(line.contains("Live page: laid out 0"), "{line}");
        assert!(
            line.contains("drawn 1, took 0.0 ms (3 while its window wasn't active)"),
            "{line}"
        );
    }
}
