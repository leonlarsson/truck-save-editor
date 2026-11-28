//! Pictures on disk: a slide as a PNG, and a whole story as a film.
//!
//! A film is made by ffmpeg, which isn't part of this program: it has to be installed, and is
//! looked for on the PATH (or named by `TSE_FFMPEG`). Each frame is drawn here and handed to
//! ffmpeg as raw pixels through its standard input, so nothing but the film is written.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tiny_skia::Pixmap;

use crate::story::{Renderer, Story};

/// Names an ffmpeg to use instead of the one on the PATH.
pub const FFMPEG_VARIABLE: &str = "TSE_FFMPEG";

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("ffmpeg wasn't found: it makes the film, and has to be installed")]
    NoFfmpeg,
    #[error("the picture couldn't be drawn at {width} pixels wide")]
    NoPicture { width: u32 },
    #[error("couldn't write {path}: {message}")]
    Write { path: PathBuf, message: String },
    #[error("couldn't start ffmpeg ({path}): {source}")]
    Start {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("ffmpeg stopped before the film was finished: {message}")]
    Ffmpeg { message: String },
}

/// The kinds of film.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Film {
    /// H.264 in an MP4: plays everywhere, and is what a social app wants.
    Mp4,
    /// VP9 in a WebM.
    WebM,
    /// A GIF, at half the size and 15 pictures a second: GIFs grow large quickly.
    Gif,
}

impl Film {
    pub fn extension(self) -> &'static str {
        match self {
            Film::Mp4 => "mp4",
            Film::WebM => "webm",
            Film::Gif => "gif",
        }
    }

    /// What ffmpeg is told after its input.
    fn arguments(self) -> Vec<&'static str> {
        match self {
            // yuv420p is the pixel layout every player reads.
            Film::Mp4 => vec![
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                "18",
                "-movflags",
                "+faststart",
            ],
            Film::WebM => vec![
                "-c:v",
                "libvpx-vp9",
                "-pix_fmt",
                "yuv420p",
                "-b:v",
                "0",
                "-crf",
                "32",
            ],
            // A GIF has 256 colours: take them from the film itself, which has few and flat ones.
            Film::Gif => vec![
                "-filter_complex",
                "fps=15,scale=iw/2:-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=none",
            ],
        }
    }
}

/// Where ffmpeg is: the one `TSE_FFMPEG` names, or the first on the PATH, or the one winget
/// installed.
pub fn find_ffmpeg() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(FFMPEG_VARIABLE) {
        let path = PathBuf::from(named);
        return path.is_file().then_some(path);
    }
    let on_path = std::env::var_os("PATH").and_then(|folders| {
        std::env::split_paths(&folders)
            .flat_map(|folder| [folder.join("ffmpeg"), folder.join("ffmpeg.exe")])
            .find(|path| path.is_file())
    });
    on_path.or_else(|| {
        let local = std::env::var_os("LOCALAPPDATA")?;
        winget_ffmpeg(&PathBuf::from(local).join("Microsoft").join("WinGet"))
    })
}

/// The ffmpeg winget installed, in winget's own folder (`%LOCALAPPDATA%\Microsoft\WinGet`). A
/// program that was already running when winget finished doesn't see the PATH winget changed,
/// so the two places winget puts a portable program are looked in directly: a link in `Links`,
/// or the package's folder under `Packages` (`Gyan.FFmpeg…\ffmpeg-…\bin\ffmpeg.exe`).
fn winget_ffmpeg(winget: &Path) -> Option<PathBuf> {
    let link = winget.join("Links").join("ffmpeg.exe");
    if link.is_file() {
        return Some(link);
    }
    let packages = std::fs::read_dir(winget.join("Packages")).ok()?;
    for package in packages.flatten() {
        let is_ffmpeg = package
            .file_name()
            .to_string_lossy()
            .starts_with("Gyan.FFmpeg");
        if !is_ffmpeg {
            continue;
        }
        let Ok(builds) = std::fs::read_dir(package.path()) else {
            continue;
        };
        for build in builds.flatten() {
            let program = build.path().join("bin").join("ffmpeg.exe");
            if program.is_file() {
                return Some(program);
            }
        }
    }
    None
}

/// ffmpeg is a console program: started from a windowed one on Windows, it gets a console
/// window of its own, empty, over the desktop, unless it's started with Windows' flag for none.
#[cfg(windows)]
fn without_a_console(command: &mut Command) {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn without_a_console(_: &mut Command) {}

/// Writes a picture as a PNG.
pub fn write_png(picture: &Pixmap, path: &Path) -> Result<(), ExportError> {
    picture.save_png(path).map_err(|error| ExportError::Write {
        path: path.to_path_buf(),
        message: error.to_string(),
    })
}

/// Writes the whole story as a film, `width` pixels wide at `frames_per_second`. `on_progress`
/// hears how far along it is (0 to 1) after each frame, and stops the film by answering `false`
/// (what was written so far is removed).
pub fn write_film(
    story: &Story,
    width: u32,
    frames_per_second: u32,
    film: Film,
    ffmpeg: &Path,
    path: &Path,
    mut on_progress: impl FnMut(f32) -> bool,
) -> Result<(), ExportError> {
    let mut renderer = Renderer::new(width);
    let (width, height) = renderer.size();
    let size = format!("{width}x{height}");
    let rate = frames_per_second.max(1).to_string();
    let mut command = Command::new(ffmpeg);
    command
        .args(["-loglevel", "error", "-y"])
        .args(["-f", "rawvideo", "-pixel_format", "rgba"])
        .args(["-video_size", &size, "-framerate", &rate, "-i", "-"])
        .args(film.arguments())
        .arg(path);
    without_a_console(&mut command);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| ExportError::Start {
            path: ffmpeg.to_path_buf(),
            source,
        })?;
    // What ffmpeg complains about is read on a thread of its own: left unread, a full pipe
    // would stop ffmpeg while this side waits to hand it the next frame.
    let complaints = child.stderr.take().map(|mut stderr| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text);
            text
        })
    });

    let frames = (story.seconds() * frames_per_second.max(1) as f32).ceil() as u32;
    let mut failure: Option<ExportError> = None;
    let mut was_stopped = false;
    if let Some(mut input) = child.stdin.take() {
        for frame in 0..frames {
            let (index, seconds) = story.at(frame as f32 / frames_per_second.max(1) as f32);
            let Some(picture) = renderer.frame(story, index, seconds) else {
                failure = Some(ExportError::NoPicture { width });
                break;
            };
            // The slides are opaque, so the pixels are plain RGBA as ffmpeg expects them.
            if input.write_all(picture.data()).is_err() {
                // ffmpeg has gone: why is in its complaints, read below.
                break;
            }
            if !on_progress((frame + 1) as f32 / frames as f32) {
                was_stopped = true;
                break;
            }
        }
        // Dropping the input closes it, which tells ffmpeg the film is complete.
    }

    let status = child.wait();
    let complaints = complaints
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default();
    if was_stopped || failure.is_some() {
        let _ = std::fs::remove_file(path);
    }
    if let Some(failure) = failure {
        return Err(failure);
    }
    if was_stopped {
        return Ok(());
    }
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(ExportError::Ffmpeg {
            message: complaints.trim().to_string(),
        }),
        Err(error) => Err(ExportError::Ffmpeg {
            message: error.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_without_ffmpeg_says_so() {
        let story = Story {
            slides: Vec::new(),
            roads: crate::Roads::default(),
            home: None,
            thousands: ",".to_string(),
            colours: crate::Colours::default(),
        };
        let missing = Path::new("/nowhere/ffmpeg");
        let out = std::env::temp_dir().join("wrapped-no-ffmpeg.mp4");
        let result = write_film(&story, 90, 10, Film::Mp4, missing, &out, |_| true);
        assert!(matches!(result, Err(ExportError::Start { .. })));
    }

    #[test]
    fn finds_the_ffmpeg_winget_installed() {
        let winget = std::env::temp_dir().join(format!("wrapped-winget-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&winget);
        assert_eq!(winget_ffmpeg(&winget), None);
        // In the package's own folder, as winget unpacks it.
        let bin = winget
            .join("Packages")
            .join("Gyan.FFmpeg.Essentials_Example")
            .join("ffmpeg-1.0-essentials_build")
            .join("bin");
        std::fs::create_dir_all(&bin).expect("a folder to try in");
        std::fs::create_dir_all(winget.join("Packages").join("Other.Program")).expect("a folder");
        std::fs::write(bin.join("ffmpeg.exe"), b"").expect("a file to find");
        assert_eq!(winget_ffmpeg(&winget), Some(bin.join("ffmpeg.exe")));
        // A link in Links comes first.
        let links = winget.join("Links");
        std::fs::create_dir_all(&links).expect("a folder to try in");
        std::fs::write(links.join("ffmpeg.exe"), b"").expect("a file to find");
        assert_eq!(winget_ffmpeg(&winget), Some(links.join("ffmpeg.exe")));
        let _ = std::fs::remove_dir_all(&winget);
    }

    #[test]
    fn every_film_has_its_extension() {
        assert_eq!(Film::Mp4.extension(), "mp4");
        assert_eq!(Film::WebM.extension(), "webm");
        assert_eq!(Film::Gif.extension(), "gif");
    }
}
