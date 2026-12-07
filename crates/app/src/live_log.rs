//! Live's timings, written to a file, to find where the map falls behind while driving: the
//! snapshots arriving from the plugin, the editor picking them up, and each Live map drawing
//! them. Off unless the player turns
//! it on in Settings (Live log), for a report: it goes to `live-log.txt` next to the settings, and
//! the run before's log is kept beside it (`live-log.old.txt`), so a file never holds more than
//! one run.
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
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

struct Log {
    /// Where the lines go: the file (anything written to, in tests).
    file: Box<dyn std::io::Write + Send>,
    started: Instant,
    /// Snapshots read from the plugin (on the thread that listens for it).
    received: Tally,
    /// Snapshots the editor took in (its look every 15 ms), and the longest one waited for it.
    shown: Tally,
    longest_wait: Duration,
    maps: Vec<MapTally>,
}

/// Where the log is written: next to the settings. `None` in tests, which never write one.
pub fn file() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    Some(dirs::config_dir()?.join(APP_NAME).join("live-log.txt"))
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
    let Some(path) = file() else {
        return;
    };
    match open(&path) {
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

/// Opens a new log at `path`, keeping the one before as `live-log.old.txt`.
fn open(path: &std::path::Path) -> std::io::Result<Log> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.exists() {
        // The run before's log, kept for a report about it; the one before that goes.
        let _ = std::fs::rename(path, path.with_extension("old.txt"));
    }
    let mut file = File::create(path)?;
    writeln!(
        file,
        "{} {} Live log, started {}. Times are UTC.",
        APP_NAME,
        env!("CARGO_PKG_VERSION"),
        clock()
    )?;
    writeln!(
        file,
        "Each line: snapshots received from the plugin, snapshots the editor took in, and each \
         Live map's frames (laid out: the roads worked out; drawn: painted on screen). \"gap\" is \
         the longest wait between two, \"took\" the longest one took."
    )?;
    file.flush()?;
    Ok(Log {
        file: Box::new(file),
        started: Instant::now(),
        received: Tally::default(),
        shown: Tally::default(),
        longest_wait: Duration::ZERO,
        maps: Vec::new(),
    })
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
    fn write(&mut self, line: &str) {
        let _ = writeln!(self.file, "{line}");
        let _ = self.file.flush();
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

/// The time of day in UTC, to the millisecond: `14:02:31.004`. Worked out by hand, since a
/// clock that knows time zones would be a dependency for one line.
fn clock() -> String {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let of_day = since_epoch.as_secs() % 86_400;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60,
        since_epoch.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_log_keeps_the_run_before_and_no_more() {
        let root = std::env::temp_dir().join(format!("tse-test-live-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let path = root.join("live-log.txt");
        let old = root.join("live-log.old.txt");
        let read = |path: &std::path::Path| std::fs::read_to_string(path).unwrap_or_default();
        // The first run: the folder is made, and there's nothing before it.
        let mut first = open(&path).expect("opens the first log");
        first.write("the first run");
        drop(first);
        assert!(read(&path).contains("the first run"));
        assert!(!old.exists());
        // The second run keeps the first beside it, the third keeps only the second.
        let mut second = open(&path).expect("opens the second log");
        second.write("the second run");
        drop(second);
        assert!(read(&old).contains("the first run"));
        drop(open(&path).expect("opens the third log"));
        assert!(read(&old).contains("the second run"));
        assert!(!read(&path).contains("run"));
        let _ = std::fs::remove_dir_all(&root);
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
