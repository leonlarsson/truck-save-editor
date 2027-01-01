//! Wrapped: the career as a story of slides (`crates/wrapped`), playing, with Previous, Play and
//! Next, and Export as pictures (a PNG per slide) or as a film (through ffmpeg, when it's
//! installed). Read-only: it changes nothing in the save.
//!
//! The story is made from the session's preview of the save, so it follows pending changes. The
//! slow part (joining the driven roads into trips) and every frame are drawn in the background;
//! the page shows the newest finished frame.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _,
    button::ButtonVariants as _,
    checkbox::Checkbox,
    h_flex,
    input::{InputEvent, InputState},
    menu::{DropdownMenu as _, PopupMenuItem},
    progress::Progress,
    spinner::Spinner,
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, PathPromptOptions, Render, RenderImage, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, Subscription, Task, Window,
    div, img, prelude::FluentBuilder as _, relative, rems,
};
use save::Game;
use wrapped::{
    Caption, ClassFacts, Colour, Colours, DriverClass, Film, Label, Names, OffenceKind, Renderer,
    Roads, SlideKind, Story, Summary, Words,
};

use crate::format::NumberStyle;

gpui_kit::actions!(
    wrapped,
    [
        /// The left arrow on Wrapped: Previous.
        PreviousSlide,
        /// The right arrow on Wrapped: Next.
        NextSlide,
    ]
);
use crate::game_data;
use crate::i18n::t;
use crate::i18n::{Arg, Language, Strings};
use crate::session::Session;
use crate::ui::{FocusRoom as _, Tip as _};

/// Where a story sends whoever sees it: written at every slide's foot, short enough to read and
/// type. It redirects to the project's page (a rule on the owner's domain, which can be pointed
/// elsewhere later without changing a picture already posted).
const STORY_LINK: &str = "tse.leonlarsson.com";

/// How wide the page draws the story, in pixels: sharp at the size it's shown, and quick enough
/// to draw as it plays.
const PREVIEW_WIDTH: u32 = 720;
/// How wide exports are: 1080 by 1920, what phones and social apps show full screen.
const EXPORT_WIDTH: u32 = 1080;
const FILM_FRAMES_PER_SECOND: u32 = 30;
/// How often the page looks at the clock while the story plays: often enough that a frame is
/// asked for as soon as it's due.
const TICK: Duration = Duration::from_millis(4);
/// The least time between two frames: 60 a second. Each frame is drawn on the CPU and handed
/// to the window as a new picture, which takes most of that time on an ordinary PC; asking for
/// more would keep a core busy for frames that arrive no sooner.
const FRAME: Duration = Duration::from_micros(16_600);
/// Without a render for this long, the page isn't on screen and the story waits.
const UNSEEN_AFTER: Duration = Duration::from_millis(400);
const KM_PER_MILE: f64 = 1.609_344;
const LITRES_PER_GALLON: f64 = 3.785_41;

/// The accents a story can have: the name the settings keep, and the colour. All bright enough
/// to point on the dark slides and to carry dark ink on the slides that are all accent. The first
/// is the usual one. Each is named in words too (`accent_name`), for whoever can't tell them
/// apart by colour.
const ACCENTS: [(&str, Colour); 7] = [
    ("amber", Colour(246, 182, 42)),
    ("orange", Colour(255, 122, 26)),
    ("pink", Colour(255, 111, 174)),
    ("violet", Colour(167, 139, 250)),
    ("sky", Colour(76, 184, 255)),
    ("mint", Colour(61, 220, 151)),
    ("lime", Colour(182, 226, 58)),
];

/// An accent's name, in the app's language, by its name in the settings.
fn accent_name(code: &str, cx: &App) -> SharedString {
    match code {
        "orange" => t!(cx, "wrapped-accent-orange"),
        "pink" => t!(cx, "wrapped-accent-pink"),
        "violet" => t!(cx, "wrapped-accent-violet"),
        "sky" => t!(cx, "wrapped-accent-sky"),
        "mint" => t!(cx, "wrapped-accent-mint"),
        "lime" => t!(cx, "wrapped-accent-lime"),
        _ => t!(cx, "wrapped-accent-amber"),
    }
}

/// Development builds only: `TSE_WRAPPED_PAUSED=1` opens the story paused on its cover as it
/// ends, with the whole map drawn, so a picture of the page is the same every time it's taken
/// (`scripts/screenshots.sh`).
fn starts_paused() -> bool {
    cfg!(debug_assertions) && std::env::var_os("TSE_WRAPPED_PAUSED").is_some()
}

/// Puts the story's settings back as on the first start, and leaves the editor's others alone.
fn reset_story_settings(settings: &mut crate::settings::Settings) {
    let first = crate::settings::Settings::default();
    settings.wrapped_accent = first.wrapped_accent;
    settings.wrapped_hidden = first.wrapped_hidden;
    settings.wrapped_light = first.wrapped_light;
    settings.wrapped_title = first.wrapped_title;
    settings.wrapped_language = first.wrapped_language;
    settings.wrapped_hide_bank = first.wrapped_hide_bank;
}

/// Whether there's nothing for Reset to do.
fn story_settings_are_as_first(settings: &crate::settings::Settings) -> bool {
    let mut reset = settings.clone();
    reset_story_settings(&mut reset);
    reset == *settings
}

/// A slide's name in the settings file.
fn slide_code(kind: SlideKind) -> &'static str {
    match kind {
        SlideKind::Cover => "cover",
        SlideKind::Distance => "distance",
        SlideKind::Trucks => "trucks",
        SlideKind::Time => "time",
        SlideKind::Cargo => "cargo",
        SlideKind::Borders => "borders",
        SlideKind::LongestHaul => "haul",
        SlideKind::Fines => "fines",
        SlideKind::OnTheWay => "road",
        SlideKind::Business => "business",
        SlideKind::DriverClass => "class",
        SlideKind::Card => "card",
    }
}

/// The accent the settings name (the usual one for a name they don't know).
fn chosen_accent(cx: &App) -> (&'static str, Colour) {
    let name = crate::settings::get(cx).wrapped_accent;
    ACCENTS
        .iter()
        .find(|(code, _)| *code == name)
        .map_or((ACCENTS[0].0, ACCENTS[0].1), |(code, colour)| {
            (*code, *colour)
        })
}

/// What a story is written from: read once for a save, and kept for writing the story again
/// when its colour or its slides are chosen anew.
struct Material {
    summary: Summary,
    roads: Roads,
    game: Game,
    save_name: String,
}

/// What the page has to show.
enum Stage {
    /// The roads are being joined into trips.
    Reading,
    Ready(Arc<Story>),
}

/// An export under way: how far along it is (in thousandths), and the flag that stops it.
struct Export {
    done: Arc<AtomicU32>,
    is_stopped: Arc<AtomicBool>,
}

/// Getting ffmpeg for the player (see `install_ffmpeg`).
enum FfmpegInstall {
    NotAsked,
    Running,
    Failed(String),
}

/// Whether the editor can get ffmpeg itself: through winget, which is Windows'.
const CAN_INSTALL_FFMPEG: bool = cfg!(windows);
/// The ffmpeg winget is asked for: the smaller of the two builds it has, with every encoder a
/// film here uses.
const FFMPEG_PACKAGE: &str = "Gyan.FFmpeg.Essentials";

/// How the last export ended.
enum Outcome {
    Picture { file: PathBuf },
    Pictures { count: usize, folder: PathBuf },
    Film { file: PathBuf },
    Failed(String),
}

pub struct WrappedPage {
    session: Entity<Session>,
    stage: Stage,
    material: Option<Material>,
    /// Every slide this save's story can have, with its name: for choosing among them.
    all_slides: Vec<(SlideKind, SharedString)>,
    /// A title of the player's own, in place of the save's name.
    title: Entity<InputState>,
    /// Counts the stories made: a frame or a story that arrives for an older one is dropped.
    story_number: u64,
    /// Draws the frames. Away while a frame is being drawn in the background.
    renderer: Option<Renderer>,
    picture: Option<Arc<RenderImage>>,
    slide: usize,
    /// How far into the slide the story is.
    seconds: f32,
    is_playing: bool,
    /// The picture shown is older than `slide` and `seconds`.
    needs_drawing: bool,
    last_tick: Instant,
    /// When the last frame was asked for: see `FRAME`.
    last_frame: Instant,
    /// When the page was last rendered: see `UNSEEN_AFTER`.
    last_seen: Instant,
    export: Option<Export>,
    outcome: Option<Outcome>,
    /// Where ffmpeg is: looked for when the page is made, and again after installing it.
    ffmpeg: Option<PathBuf>,
    ffmpeg_install: FfmpegInstall,
    _subscriptions: Vec<Subscription>,
    _clock: Task<()>,
}

impl WrappedPage {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = cx.new(|cx| {
            let save_name = crate::labels::slot_name(cx, session.read(cx).slot());
            InputState::new(window, cx)
                .placeholder(save_name)
                .default_value(crate::settings::get(cx).wrapped_title)
        });
        let _subscriptions = vec![
            cx.subscribe_in(&title, window, |this, title, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    let text = title.read(cx).value().to_string();
                    crate::settings::update(cx, |settings| settings.wrapped_title = text);
                    this.write_story(false, cx);
                }
            }),
            cx.observe(&session, |this, _, cx| this.make_story(cx)),
            game_data::observe(cx, |this, cx| this.make_story(cx)),
            game_data::observe_map(cx, |this, cx| this.make_story(cx)),
        ];
        let _clock = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    // The page is gone.
                    break;
                }
            }
        });
        let now = Instant::now();
        let mut page = Self {
            session,
            stage: Stage::Reading,
            material: None,
            all_slides: Vec::new(),
            title,
            story_number: 0,
            renderer: None,
            picture: None,
            slide: 0,
            seconds: 0.0,
            is_playing: !starts_paused(),
            needs_drawing: false,
            last_tick: now,
            last_frame: now,
            last_seen: now,
            export: None,
            outcome: None,
            ffmpeg: wrapped::find_ffmpeg(),
            ffmpeg_install: FfmpegInstall::NotAsked,
            _subscriptions,
            _clock,
        };
        page.make_story(cx);
        page
    }

    /// Makes the story again, from the save as it would be written. The numbers and the words
    /// are quick and made here; the roads are joined into trips in the background.
    fn make_story(&mut self, cx: &mut Context<Self>) {
        // Not before the game's data and its map are read (or found missing): a story made
        // without them has no names and no roads, and would be playing when they arrive. Each
        // calls back here when it's there.
        if game_data::is_loading(cx) || !game_data::is_map_read(cx) {
            return;
        }
        self.story_number += 1;
        let story_number = self.story_number;
        let (document, game, save_name) = {
            let session = self.session.read(cx);
            (
                session.preview(),
                session.game(),
                crate::labels::slot_name(cx, session.slot()).to_string(),
            )
        };
        let summary = wrapped::summary(&document);
        let names = GameNames::new(cx);
        let journeys = wrapped::journeys(&summary, &names);
        let lines = game_data::map_lines(cx);
        let driven: HashSet<u64> = document
            .first_of_kind("economy")
            .map(|economy| {
                economy
                    .items("discovered_items")
                    .iter()
                    .filter_map(|id| id.trim().parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        let roads = cx.background_spawn(async move {
            // Without the game's map (not installed, or not read yet) the story has no roads.
            let mut roads = lines.map_or_else(Roads::default, |lines| Roads::new(&lines, &driven));
            roads.route_trips(&journeys);
            roads
        });
        cx.spawn(async move |this, cx| {
            let roads = roads.await;
            let _ = this.update(cx, |this, cx| {
                if this.story_number != story_number {
                    // The save changed meanwhile: a newer story is on its way.
                    return;
                }
                let is_first = matches!(this.stage, Stage::Reading);
                this.material = Some(Material {
                    summary,
                    roads,
                    game,
                    save_name,
                });
                this.write_story(is_first, cx);
            });
        })
        .detach();
    }

    /// Writes the story from what was read, in the colour and with the slides the settings say.
    /// Quick (the roads are joined already): done again whenever one of those is chosen anew.
    fn write_story(&mut self, is_first: bool, cx: &mut Context<Self>) {
        let Some(material) = &self.material else {
            return;
        };
        let settings = crate::settings::get(cx);
        let names = GameNames::new(cx);
        let words = AppWords::new(cx, material.game);
        let title = settings.wrapped_title.trim();
        let options = wrapped::Options {
            shows_bank: !settings.wrapped_hide_bank,
            // Always: it's how people who see a story find what made it.
            credit: Some(words.credit()),
        };
        let mut slides = wrapped::slides(
            &material.summary,
            &material.roads,
            &names,
            &words,
            material.game.name(),
            if title.is_empty() {
                &material.save_name
            } else {
                title
            },
            &options,
        );
        let all_slides: Vec<(SlideKind, SharedString)> = slides
            .iter()
            .map(|slide| {
                let name = match slide.kind {
                    // These two carry the game's name as their label: they need one of their own.
                    SlideKind::Cover => t!(cx, "wrapped-slide-cover"),
                    SlideKind::Card => t!(cx, "wrapped-slide-card"),
                    _ => slide.label.clone().into(),
                };
                (slide.kind, name)
            })
            .collect();
        let hidden = &settings.wrapped_hidden;
        let is_shown = |kind: SlideKind| !hidden.iter().any(|code| code == slide_code(kind));
        // A story has a slide: if the settings leave none (of this save's), they're all shown.
        if slides.iter().any(|slide| is_shown(slide.kind)) {
            slides.retain(|slide| is_shown(slide.kind));
        }
        let home = names
            .place(&material.summary.home_city)
            .zip(names.city(&material.summary.home_city))
            .map(|(at, name)| (material.roads.point(at), name));
        let story = Story {
            slides,
            roads: material.roads.clone(),
            home,
            thousands: words.thousands(),
            colours: {
                let usual = Colours::default();
                // A light story is the usual one with its dark and its light changed over: the
                // rest (quiet text, hairlines, an accent that stands out) follows from those.
                let (dark, light) = if settings.wrapped_light {
                    (usual.light, usual.dark)
                } else {
                    (usual.dark, usual.light)
                };
                Colours {
                    dark,
                    light,
                    accent: chosen_accent(cx).1,
                    ..usual
                }
            },
        };
        if is_first {
            // The first story starts at its start (paused, it shows the cover as it ends).
            self.slide = 0;
            self.seconds = if self.is_playing {
                0.0
            } else {
                story.slides.first().map_or(0.0, |cover| cover.seconds)
            };
        } else {
            // The slide shown stays, where the new story still has it.
            self.slide = self.slide.min(story.slides.len().saturating_sub(1));
            let lasts = story
                .slides
                .get(self.slide)
                .map_or(0.0, |slide| slide.seconds);
            self.seconds = self.seconds.min(lasts);
        }
        self.all_slides = all_slides;
        self.stage = Stage::Ready(Arc::new(story));
        // A new renderer: the old one keeps pictures of the old story's map.
        self.renderer = Some(Renderer::new(PREVIEW_WIDTH));
        self.needs_drawing = true;
        cx.notify();
    }

    /// Changes one of the story's settings, and writes the story again with it.
    fn choose(
        &mut self,
        change: impl FnOnce(&mut crate::settings::Settings),
        cx: &mut Context<Self>,
    ) {
        crate::settings::update(cx, change);
        self.write_story(false, cx);
    }

    /// Puts every one of the story's settings back as on the first start, and writes the story
    /// again. Nothing to confirm: every one of them is a click away from being chosen again.
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::settings::update(cx, reset_story_settings);
        // The field shows what was typed until it's told otherwise.
        self.title
            .update(cx, |title, cx| title.set_value("", window, cx));
        self.write_story(false, cx);
    }

    fn choose_accent(&mut self, code: &'static str, cx: &mut Context<Self>) {
        crate::settings::update(cx, |settings| settings.wrapped_accent = code.to_string());
        self.write_story(false, cx);
    }

    fn show_kind(&mut self, kind: SlideKind, is_shown: bool, cx: &mut Context<Self>) {
        let code = slide_code(kind);
        crate::settings::update(cx, |settings| {
            settings.wrapped_hidden.retain(|hidden| hidden != code);
            if !is_shown {
                settings.wrapped_hidden.push(code.to_string());
            }
        });
        self.write_story(false, cx);
    }

    /// The clock: moves the story on while it plays and is on screen, and has the next frame
    /// drawn when the last one is done.
    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let passed = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        if self.export.is_some() {
            // The export's progress moves on its own: show it.
            cx.notify();
            return;
        }
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        let is_seen = now.duration_since(self.last_seen) < UNSEEN_AFTER;
        if self.is_playing && is_seen {
            // A long gap (the window was busy) doesn't skip the story ahead.
            self.seconds += passed.min(0.1);
            let lasts = story
                .slides
                .get(self.slide)
                .map_or(0.0, |slide| slide.seconds);
            if self.seconds >= lasts {
                if self.slide + 1 < story.slides.len() {
                    self.slide += 1;
                    self.seconds = 0.0;
                } else {
                    // The end: the last slide stays.
                    self.seconds = lasts;
                    self.is_playing = false;
                }
            }
            self.needs_drawing = true;
        }
        if self.needs_drawing && now.duration_since(self.last_frame) >= FRAME {
            self.draw(cx);
        }
    }

    /// Has the frame for where the story is drawn in the background, unless one is being drawn
    /// already (then the next tick asks again).
    fn draw(&mut self, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        let Some(mut renderer) = self.renderer.take() else {
            return;
        };
        self.needs_drawing = false;
        self.last_frame = Instant::now();
        let story = story.clone();
        let (slide, seconds) = (self.slide, self.seconds);
        let drawn = cx.background_spawn({
            let story = story.clone();
            async move {
                let picture = renderer
                    .frame(&story, slide, seconds)
                    .and_then(|picture| render_image(&picture));
                (renderer, picture)
            }
        });
        cx.spawn(async move |this, cx| {
            let (renderer, picture) = drawn.await;
            let _ = this.update(cx, |this, cx| {
                let is_current = matches!(
                    &this.stage,
                    Stage::Ready(current) if Arc::ptr_eq(current, &story)
                );
                if !is_current {
                    // For a story that's been replaced (the save changed, or another colour or
                    // other slides were chosen): its renderer goes with it.
                    return;
                }
                this.renderer = Some(renderer);
                if let Some(picture) = picture {
                    if let Some(old) = this.picture.replace(Arc::new(picture)) {
                        // Each frame is a new picture: the one before is done with.
                        cx.drop_image(old, None);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn slide_count(&self) -> usize {
        match &self.stage {
            Stage::Ready(story) => story.slides.len(),
            Stage::Reading => 0,
        }
    }

    /// Goes to a slide. While the story plays, the slide starts from its beginning; paused, it's
    /// shown as it ends, with everything on it.
    fn show_slide(&mut self, slide: usize, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        let Some(shown) = story.slides.get(slide) else {
            return;
        };
        self.slide = slide;
        self.seconds = if self.is_playing { 0.0 } else { shown.seconds };
        self.needs_drawing = true;
        cx.notify();
    }

    /// Next: on a slide, unless this is the last.
    pub fn show_next(&mut self, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        if self.slide + 1 < story.slides.len() {
            self.show_slide(self.slide + 1, cx);
        }
    }

    /// Previous, as stories work in the apps people know them from: back a slide, and on the
    /// first slide, the first slide again from its start.
    pub fn show_previous(&mut self, cx: &mut Context<Self>) {
        if self.slide > 0 {
            self.show_slide(self.slide - 1, cx);
            return;
        }
        if matches!(self.stage, Stage::Ready(_)) {
            self.seconds = 0.0;
            self.is_playing = true;
            self.needs_drawing = true;
            cx.notify();
        }
    }

    fn toggle_playing(&mut self, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        self.is_playing = !self.is_playing;
        if self.is_playing {
            let lasts = story
                .slides
                .get(self.slide)
                .map_or(0.0, |slide| slide.seconds);
            if self.seconds >= lasts {
                // Play on a finished slide plays it again; on the last one, the whole story.
                if self.slide + 1 >= story.slides.len() {
                    self.slide = 0;
                }
                self.seconds = 0.0;
            }
        }
        self.needs_drawing = true;
        cx.notify();
    }

    /// Asks where to save, and writes the slide shown as a PNG, as it ends (with everything on
    /// it), whatever moment of it is playing.
    fn export_picture(&mut self, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        let (story, slide) = (story.clone(), self.slide);
        let folder = start_folder(
            crate::settings::get(cx).wrapped_picture_dir,
            dirs::picture_dir(),
        );
        let name = format!("wrapped-{:02}.png", slide + 1);
        let prompt = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut file))) = prompt.await else {
                return;
            };
            // A name typed without its ending still gets a picture other programs know.
            if file.extension().is_none() {
                file.set_extension("png");
            }
            remember_folder(
                &file,
                |settings, folder| settings.wrapped_picture_dir = folder,
                cx,
            );
            let Ok((done, _)) = this.update(cx, |this, cx| this.start_export(cx)) else {
                return;
            };
            let written = cx
                .background_spawn({
                    let file = file.clone();
                    async move {
                        let picture = Renderer::new(EXPORT_WIDTH).still(&story, slide).ok_or(
                            wrapped::ExportError::NoPicture {
                                width: EXPORT_WIDTH,
                            },
                        )?;
                        wrapped::write_png(&picture, &file)?;
                        done.store(1000, Ordering::Relaxed);
                        Ok::<(), wrapped::ExportError>(())
                    }
                })
                .await;
            let outcome = match written {
                Ok(()) => Outcome::Picture { file },
                Err(error) => Outcome::Failed(error.to_string()),
            };
            let _ = this.update(cx, |this, cx| this.finish_export(Some(outcome), cx));
        })
        .detach();
    }

    /// Asks for a folder, and writes every slide into it as a PNG.
    fn export_pictures(&mut self, cx: &mut Context<Self>) {
        let Stage::Ready(story) = &self.stage else {
            return;
        };
        let story = story.clone();
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!(cx, "wrapped-export-folder")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = prompt.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            // The folder itself: a single picture exported next asks there first. (The folder
            // prompt can't be told where to start: the system's own remembers it.)
            cx.update(|cx| {
                crate::settings::update(cx, |settings| {
                    settings.wrapped_picture_dir = Some(folder.clone())
                })
            });
            let Ok((done, is_stopped)) = this.update(cx, |this, cx| this.start_export(cx)) else {
                return;
            };
            let written = cx
                .background_spawn({
                    let folder = folder.clone();
                    async move { write_pictures(&story, &folder, &done, &is_stopped) }
                })
                .await;
            let outcome = match written {
                Ok(Some(count)) => Some(Outcome::Pictures { count, folder }),
                // Stopped: nothing to say.
                Ok(None) => None,
                Err(error) => Some(Outcome::Failed(error.to_string())),
            };
            let _ = this.update(cx, |this, cx| this.finish_export(outcome, cx));
        })
        .detach();
    }

    /// Asks where to save, and writes the whole story as a film of this kind.
    fn export_film(&mut self, film: Film, cx: &mut Context<Self>) {
        let (Stage::Ready(story), Some(ffmpeg)) = (&self.stage, self.ffmpeg.clone()) else {
            return;
        };
        let story = story.clone();
        let folder = start_folder(crate::settings::get(cx).wrapped_film_dir, dirs::video_dir());
        let name = format!("wrapped.{}", film.extension());
        let prompt = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(file))) = prompt.await else {
                return;
            };
            remember_folder(
                &file,
                |settings, folder| settings.wrapped_film_dir = folder,
                cx,
            );
            let Ok((done, is_stopped)) = this.update(cx, |this, cx| this.start_export(cx)) else {
                return;
            };
            let written = cx
                .background_spawn({
                    let file = file.clone();
                    async move {
                        wrapped::write_film(
                            &story,
                            EXPORT_WIDTH,
                            FILM_FRAMES_PER_SECOND,
                            film,
                            &ffmpeg,
                            &file,
                            |share| {
                                done.store((share * 1000.0) as u32, Ordering::Relaxed);
                                !is_stopped.load(Ordering::Relaxed)
                            },
                        )
                        .map(|()| !is_stopped.load(Ordering::Relaxed))
                    }
                })
                .await;
            let outcome = match written {
                Ok(true) => Some(Outcome::Film { file }),
                Ok(false) => None,
                Err(error) => Some(Outcome::Failed(error.to_string())),
            };
            let _ = this.update(cx, |this, cx| this.finish_export(outcome, cx));
        })
        .detach();
    }

    /// The page as after an export, for the dev script's pictures (no file is written).
    pub fn dev_exported(&mut self, is_folder: bool, cx: &mut Context<Self>) {
        let folder = dirs::picture_dir().unwrap_or_default().join("Wrapped");
        self.outcome = Some(if is_folder {
            Outcome::Pictures { count: 12, folder }
        } else {
            Outcome::Picture {
                file: folder.join("wrapped-03.png"),
            }
        });
        cx.notify();
    }

    /// Marks an export as under way, and gives what the work reports to and is stopped by.
    fn start_export(&mut self, cx: &mut Context<Self>) -> (Arc<AtomicU32>, Arc<AtomicBool>) {
        let done = Arc::new(AtomicU32::new(0));
        let is_stopped = Arc::new(AtomicBool::new(false));
        self.export = Some(Export {
            done: done.clone(),
            is_stopped: is_stopped.clone(),
        });
        self.outcome = None;
        cx.notify();
        (done, is_stopped)
    }

    fn finish_export(&mut self, outcome: Option<Outcome>, cx: &mut Context<Self>) {
        self.export = None;
        self.outcome = outcome;
        cx.notify();
    }

    fn render_story(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // 9:16, as tall as the page allows: the story is the page's subject.
        let frame = div()
            .h_full()
            .aspect_ratio(9.0 / 16.0)
            .flex_shrink_0()
            .rounded(theme.radius_lg)
            // A hairline round it: a black slide on the dark theme would have no edge otherwise.
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .bg(theme.muted);
        // A click on the picture's left third goes back and anywhere else goes on, as in the
        // apps stories come from. A shortcut for the pointer: the buttons beside it do the same.
        let slide = self.slide;
        let has_taps = self.slide_count() > 0 && self.export.is_none();
        let frame = frame.relative().when(has_taps, |frame| {
            frame.child(
                h_flex()
                    .absolute()
                    .inset_0()
                    .items_stretch()
                    .child(
                        div()
                            .id("wrapped-tap-previous")
                            .w(relative(1.0 / 3.0))
                            .on_click(cx.listener(|this, _, _, cx| this.show_previous(cx))),
                    )
                    .child(div().id("wrapped-tap-next").flex_1().on_click(
                        cx.listener(move |this, _, _, cx| this.show_slide(slide + 1, cx)),
                    )),
            )
        });
        match &self.picture {
            Some(picture) => {
                // The picture takes the frame's corners itself: a rounded parent doesn't clip it.
                frame.child(
                    img(picture.clone())
                        .size_full()
                        .rounded(theme.radius_lg)
                        .object_fit(ObjectFit::Contain),
                )
            }
            None => frame.child(
                v_flex()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .p_6()
                    .child(Spinner::new())
                    .child(
                        div()
                            .text_sm()
                            .text_center()
                            .text_color(theme.muted_foreground)
                            .child(t!(cx, "wrapped-reading")),
                    ),
            ),
        }
    }

    fn render_playback(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.slide_count();
        let is_ready = count > 0 && self.export.is_none();
        let (slide, is_playing) = (self.slide, self.is_playing);
        let label: SharedString = match &self.stage {
            Stage::Ready(story) => self
                .all_slides
                .iter()
                .find(|(kind, _)| {
                    story
                        .slides
                        .get(slide)
                        .is_some_and(|shown| shown.kind == *kind)
                })
                .map(|(_, name)| name.clone())
                .unwrap_or_default(),
            Stage::Reading => t!(cx, "wrapped-reading"),
        };
        v_flex()
            .gap_2()
            .child(
                // The slide's name, and where it is in the story, on one line.
                h_flex()
                    .items_baseline()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_lg()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .child(label),
                    )
                    .when(count > 0, |this| {
                        this.child(
                            div()
                                .flex_shrink_0()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(t!(
                                    cx,
                                    "wrapped-position",
                                    slide = slide + 1,
                                    count = count
                                )),
                        )
                    }),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        crate::ui::button("wrapped-previous")
                            .icon(Icon::new(IconName::ChevronLeft))
                            .tip(t!(cx, "wrapped-previous"))
                            .accessibility_label(t!(cx, "wrapped-previous"))
                            .disabled(!is_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.show_previous(cx))),
                    )
                    .child(
                        crate::ui::button("wrapped-play")
                            .icon(Icon::new(if is_playing {
                                IconName::Pause
                            } else {
                                IconName::Play
                            }))
                            .label(if is_playing {
                                t!(cx, "wrapped-pause")
                            } else {
                                t!(cx, "wrapped-play")
                            })
                            .disabled(!is_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_playing(cx))),
                    )
                    .child(
                        crate::ui::button("wrapped-next")
                            .icon(Icon::new(IconName::ChevronRight))
                            .tip(t!(cx, "wrapped-next"))
                            .accessibility_label(t!(cx, "wrapped-next"))
                            .disabled(!is_ready || slide + 1 >= count)
                            .on_click(cx.listener(|this, _, _, cx| this.show_next(cx))),
                    )
                    .child(div().flex_1())
                    // What the cover's trips are, for whoever wonders: not worth the page's room.
                    .child(
                        crate::ui::button("wrapped-about-trips")
                            .ghost()
                            .icon(Icon::new(IconName::Info))
                            .tip(t!(cx, "wrapped-note"))
                            .accessibility_label(t!(cx, "wrapped-about-trips")),
                    ),
            )
    }

    /// A setting's row: its name in a column of its own, so the controls line up down the page.
    fn row(name: SharedString, cx: &App) -> gpui_kit::Div {
        // `h_flex` centres: a name stands level with the middle of its control.
        h_flex().gap_3().child(Self::row_name(name, cx))
    }

    fn row_name(name: SharedString, cx: &App) -> gpui_kit::Div {
        div()
            .w(rems(4.5))
            .flex_shrink_0()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(name)
    }

    /// The story's own settings: how it looks, what it says, and which slides it has.
    fn render_look(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_ready = self.slide_count() > 0 && self.export.is_none();
        let settings = crate::settings::get(cx);
        let chosen = chosen_accent(cx).0;
        let is_as_first = story_settings_are_as_first(&settings);
        let swatches = ACCENTS.iter().map(|(code, colour)| {
            let code = *code;
            // The swatch's colour is the data it shows, not a colour of the interface.
            let shown = gpui_kit::rgb(
                (u32::from(colour.0) << 16) | (u32::from(colour.1) << 8) | u32::from(colour.2),
            );
            crate::ui::button(SharedString::from(format!("wrapped-accent-{code}")))
                .small()
                .outline()
                .selected(code == chosen)
                .disabled(!is_ready)
                // Named on hover as well as to a screen reader: the colour alone doesn't say which
                // one it is to everyone.
                .tip(accent_name(code, cx))
                .accessibility_label(accent_name(code, cx))
                .child(div().size_3().rounded_full().bg(shown))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_accent(code, cx)))
        });

        let language = Language::from_code(&settings.wrapped_language);
        let page = cx.entity().downgrade();
        let language_menu = crate::ui::dropdown_button("wrapped-language")
            .small()
            .outline()
            .label(match language {
                Some(language) => SharedString::from(language.native_name()),
                None => t!(cx, "wrapped-language-app"),
            })
            .disabled(!is_ready)
            .dropdown_menu(move |menu, _, cx| {
                let choices = std::iter::once((String::new(), t!(cx, "wrapped-language-app")))
                    .chain(Language::ALL.into_iter().map(|language| {
                        (
                            language.code().to_string(),
                            SharedString::from(language.native_name()),
                        )
                    }));
                choices.fold(menu, |menu, (code, name)| {
                    let page = page.clone();
                    menu.item(PopupMenuItem::new(name).on_click(move |_, _, cx| {
                        let code = code.clone();
                        let _ = page.update(cx, |this, cx| {
                            this.choose(|settings| settings.wrapped_language = code, cx)
                        });
                    }))
                })
            });

        let toggle = |id: &'static str, name: SharedString, is_on: bool| {
            Checkbox::new(id)
                .small()
                .label(name)
                .checked(is_on)
                .disabled(!is_ready)
        };
        let toggles = h_flex()
            .flex_wrap()
            .gap_x_4()
            .gap_y_1()
            .child(
                toggle(
                    "wrapped-light",
                    t!(cx, "wrapped-light"),
                    settings.wrapped_light,
                )
                .on_click(cx.listener(|this, is_on: &bool, _, cx| {
                    let is_on = *is_on;
                    this.choose(|settings| settings.wrapped_light = is_on, cx)
                })),
            )
            .child(
                toggle(
                    "wrapped-hide-bank",
                    t!(cx, "wrapped-hide-bank"),
                    settings.wrapped_hide_bank,
                )
                .on_click(cx.listener(|this, is_on: &bool, _, cx| {
                    let is_on = *is_on;
                    this.choose(|settings| settings.wrapped_hide_bank = is_on, cx)
                })),
            );

        let hidden = &settings.wrapped_hidden;
        let is_shown =
            |kind: SlideKind| !hidden.iter().any(|code| code.as_str() == slide_code(kind));
        let shown_count = self
            .all_slides
            .iter()
            .filter(|(kind, _)| is_shown(*kind))
            .count();
        let boxes: Vec<Checkbox> = self
            .all_slides
            .iter()
            .map(|(kind, name)| {
                let kind = *kind;
                let is_on = is_shown(kind) || shown_count == 0;
                Checkbox::new(SharedString::from(format!(
                    "wrapped-slide-{}",
                    slide_code(kind)
                )))
                .small()
                .label(name.clone())
                .checked(is_on)
                // A story keeps one slide: the last one shown can't be left out.
                .disabled(!is_ready || (is_on && shown_count <= 1))
                .on_click(cx.listener(move |this, is_checked: &bool, _, cx| {
                    this.show_kind(kind, *is_checked, cx)
                }))
            })
            .collect();
        // Two columns, the story's order running down the first and then the second. Laid out
        // line by line, each a row like the others (the name's column, then the controls), so
        // the row's name stands exactly level with the first line's boxes.
        let half = boxes.len().div_ceil(2);
        let mut first = boxes;
        let mut second = first.split_off(half.min(first.len())).into_iter();
        let slide_lines: Vec<gpui_kit::Div> = first
            .into_iter()
            .enumerate()
            .map(|(line, left)| {
                let name = if line == 0 {
                    t!(cx, "wrapped-slides")
                } else {
                    SharedString::default()
                };
                Self::row(name, cx)
                    .child(div().flex_1().min_w_0().child(left))
                    .child(div().flex_1().min_w_0().children(second.next()))
            })
            .collect();

        v_flex()
            .gap_3()
            .child(
                Self::row(t!(cx, "wrapped-colour"), cx)
                    .child(h_flex().flex_1().flex_wrap().gap_1().children(swatches)),
            )
            .child(
                Self::row(t!(cx, "wrapped-title"), cx).child(
                    div().flex_1().min_w_0().child(
                        crate::ui::input(&self.title)
                            .id("wrapped-title")
                            .small()
                            .cleanable(true)
                            .disabled(!is_ready),
                    ),
                ),
            )
            .child(Self::row(t!(cx, "wrapped-language"), cx).child(language_menu))
            .child(Self::row(t!(cx, "wrapped-options"), cx).child(toggles))
            .child(v_flex().gap_0p5().children(slide_lines))
            .child(
                // Under the controls it resets, in their column.
                Self::row(SharedString::default(), cx).child(
                    crate::ui::button("wrapped-reset")
                        .small()
                        .outline()
                        .label(t!(cx, "wrapped-reset"))
                        .tip(t!(cx, "wrapped-reset-hint"))
                        // Nothing to reset when nothing was changed.
                        .disabled(!is_ready || is_as_first)
                        .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
                ),
            )
    }

    fn render_export(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_ready = self.slide_count() > 0 && self.export.is_none();
        let has_ffmpeg = self.ffmpeg.is_some();
        let page = cx.entity().downgrade();
        let film = crate::ui::button("wrapped-export-film")
            .outline()
            .label(t!(cx, "wrapped-export-film"))
            .tip(t!(cx, "wrapped-export-film-hint"))
            .disabled(!is_ready || !has_ffmpeg)
            .dropdown_menu(move |menu, _, cx| {
                let kinds = [
                    (Film::Mp4, t!(cx, "wrapped-film-mp4")),
                    (Film::WebM, t!(cx, "wrapped-film-webm")),
                    (Film::Gif, t!(cx, "wrapped-film-gif")),
                ];
                kinds.into_iter().fold(menu, |menu, (film, label)| {
                    let page = page.clone();
                    menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                        let _ = page.update(cx, |this, cx| this.export_film(film, cx));
                    }))
                })
            });
        v_flex()
            .gap_2()
            .child(
                // The exports side by side, the smallest first; what each gives is a tooltip away.
                h_flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        crate::ui::button("wrapped-export-picture")
                            .outline()
                            .label(t!(cx, "wrapped-export-picture"))
                            .tip(t!(cx, "wrapped-export-picture-hint"))
                            .disabled(!is_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.export_picture(cx))),
                    )
                    .child(
                        crate::ui::button("wrapped-export-pictures")
                            .outline()
                            .label(t!(cx, "wrapped-export-pictures"))
                            .tip(t!(cx, "wrapped-export-pictures-hint"))
                            .disabled(!is_ready)
                            .on_click(cx.listener(|this, _, _, cx| this.export_pictures(cx))),
                    )
                    .child(film),
            )
            // Why the film can't be exported, and the way out.
            .when(!has_ffmpeg, |this| this.child(self.render_ffmpeg(cx)))
            .children(self.render_export_state(cx))
    }

    /// Why Export film can't be used, and the way out: Install ffmpeg, where the editor can.
    fn render_ffmpeg(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let is_running = matches!(self.ffmpeg_install, FfmpegInstall::Running);
        let about = if is_running {
            t!(cx, "wrapped-ffmpeg-installing")
        } else if CAN_INSTALL_FFMPEG {
            t!(cx, "wrapped-ffmpeg-about")
        } else {
            t!(cx, "wrapped-export-film-needs-ffmpeg")
        };
        let failure = match &self.ffmpeg_install {
            FfmpegInstall::Failed(error) => Some(error.clone()),
            _ => None,
        };
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(muted)
                            .child(about),
                    )
                    .when(CAN_INSTALL_FFMPEG, |this| {
                        this.child(
                            crate::ui::button("wrapped-ffmpeg-install")
                                .small()
                                .label(t!(cx, "wrapped-ffmpeg-install"))
                                .tip(t!(cx, "wrapped-ffmpeg-install-hint"))
                                .loading(is_running)
                                .disabled(is_running)
                                .on_click(cx.listener(|this, _, _, cx| this.install_ffmpeg(cx))),
                        )
                    }),
            )
            .when_some(failure, |this, error| {
                this.child(div().text_sm().text_color(cx.theme().danger).child(t!(
                    cx,
                    "wrapped-ffmpeg-failed",
                    error = error
                )))
            })
    }

    /// Has winget install ffmpeg, in the background, and looks for it again when winget is done.
    /// Whether it worked is whether ffmpeg is there afterwards: winget also ends unhappily when
    /// the program was installed already.
    fn install_ffmpeg(&mut self, cx: &mut Context<Self>) {
        if matches!(self.ffmpeg_install, FfmpegInstall::Running) {
            return;
        }
        self.ffmpeg_install = FfmpegInstall::Running;
        cx.notify();
        let installing = cx.background_spawn(async move {
            let said = run_winget();
            (wrapped::find_ffmpeg(), said)
        });
        cx.spawn(async move |this, cx| {
            let (ffmpeg, said) = installing.await;
            let _ = this.update(cx, |this, cx| {
                this.ffmpeg_install = match (&ffmpeg, said) {
                    (Some(_), _) => FfmpegInstall::NotAsked,
                    (None, Err(error)) => FfmpegInstall::Failed(error),
                    // winget was content, and yet there's no ffmpeg where it puts one.
                    (None, Ok(())) => FfmpegInstall::Failed(String::new()),
                };
                this.ffmpeg = ffmpeg;
                cx.notify();
            });
        })
        .detach();
    }

    /// The export under way (how far along, and Cancel), or how the last one ended.
    fn render_export_state(&self, cx: &mut Context<Self>) -> Option<gpui_kit::AnyElement> {
        if let Some(export) = &self.export {
            let percent = export.done.load(Ordering::Relaxed) as f32 / 10.0;
            let is_stopped = export.is_stopped.clone();
            return Some(
                v_flex()
                    .gap_2()
                    .child(Progress::new("wrapped-export-progress").value(percent))
                    .child(
                        h_flex()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t!(
                                        cx,
                                        "wrapped-exporting",
                                        percent = percent.round() as i64
                                    )),
                            )
                            .child(
                                crate::ui::button("wrapped-export-cancel")
                                    .small()
                                    .ghost()
                                    .label(t!(cx, "cancel"))
                                    .on_click(move |_, _, _| {
                                        is_stopped.store(true, Ordering::Relaxed)
                                    }),
                            ),
                    )
                    .into_any_element(),
            );
        }
        // What was written, and how to get to it: a file is shown in its folder (selected), a
        // folder of slides opened.
        let (text, shown): (SharedString, Option<Shown>) = match self.outcome.as_ref()? {
            Outcome::Picture { file } => (
                t!(
                    cx,
                    "wrapped-exported-picture",
                    file = file.display().to_string()
                ),
                Some(Shown::File(file.clone())),
            ),
            Outcome::Pictures { count, folder } => (
                t!(
                    cx,
                    "wrapped-exported-pictures",
                    count = *count,
                    folder = folder.display().to_string()
                ),
                Some(Shown::Folder(folder.clone())),
            ),
            Outcome::Film { file } => (
                t!(
                    cx,
                    "wrapped-exported-film",
                    file = file.display().to_string()
                ),
                Some(Shown::File(file.clone())),
            ),
            Outcome::Failed(error) => (
                t!(cx, "wrapped-export-failed", error = error.as_str()),
                None,
            ),
        };
        let is_failure = shown.is_none();
        let button = shown.map(|shown| {
            let label = match &shown {
                Shown::File(_) => t!(cx, "backup-show"),
                Shown::Folder(_) => t!(cx, "start-folder-show"),
            };
            crate::ui::button("wrapped-show-export")
                .xsmall()
                .ghost()
                .icon(Icon::new(IconName::FolderOpen))
                .label(label)
                .on_click(move |_, _, cx| match &shown {
                    Shown::File(file) => cx.reveal_path(file),
                    // Revealing a folder would open the one around it: open it instead.
                    Shown::Folder(folder) => cx.open_with_system(folder),
                })
        });
        Some(
            v_flex()
                .items_start()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        // A failure reads as one by its words; the colour only adds to them.
                        .text_color(if is_failure {
                            cx.theme().danger
                        } else {
                            cx.theme().muted_foreground
                        })
                        .child(text),
                )
                .children(button)
                .into_any_element(),
        )
    }
}

impl Render for WrappedPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A reading of the clock, not something the page shows: the story waits while the page
        // isn't being rendered (see `tick`).
        self.last_seen = Instant::now();
        let hairline = cx.theme().border;
        h_flex()
            .size_full()
            .items_stretch()
            .gap_6()
            .px_8()
            .py_5()
            .child(self.render_story(cx))
            .child(
                // The column scrolls when the window is short: the story keeps its height.
                // Three regions, a hairline between each two: playing, the story's settings,
                // exporting.
                v_flex()
                    .id("wrapped-controls")
                    .flex_1()
                    .min_w_0()
                    .max_w(rems(28.))
                    .h_full()
                    .overflow_y_scroll()
                    .focus_room()
                    .gap_4()
                    .child(self.render_playback(cx))
                    .child(div().h_px().flex_shrink_0().bg(hairline))
                    .child(self.render_look(cx))
                    .child(div().h_px().flex_shrink_0().bg(hairline))
                    .child(self.render_export(cx)),
            )
    }
}

/// Asks winget (Windows' own package manager, part of Windows 11 and current Windows 10) for
/// ffmpeg, and waits for it. winget checks what it downloads against the hash in its catalogue,
/// and installs this package for the current user without asking for administrator rights.
#[cfg(windows)]
fn run_winget() -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    // Windows' flag for "no console window": without it one flashes up over the editor.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("winget")
        .args(["install", "--id", FFMPEG_PACKAGE, "--exact"])
        .args(["--accept-source-agreements", "--accept-package-agreements"])
        .arg("--disable-interactivity")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    // winget says what went wrong on its last line.
    let said = String::from_utf8_lossy(&output.stdout);
    Err(said
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or_default()
        .to_string())
}

/// Only Windows has winget: elsewhere the button isn't offered (`CAN_INSTALL_FFMPEG`).
#[cfg(not(windows))]
fn run_winget() -> Result<(), String> {
    let _ = FFMPEG_PACKAGE;
    Err(String::new())
}

/// Every slide as it ends, written into `folder` as `wrapped-01.png` and on. `None` when it was
/// stopped before the last one.
/// Where a save prompt starts: the folder last exported to, while it's still there; otherwise the
/// usual one (Pictures, Videos), or home.
fn start_folder(remembered: Option<PathBuf>, usual: Option<PathBuf>) -> PathBuf {
    remembered
        .filter(|folder| folder.is_dir())
        .or(usual)
        .or_else(dirs::home_dir)
        .unwrap_or_default()
}

/// Keeps the folder a file was exported into, for the next export of its kind to ask there.
fn remember_folder(
    file: &std::path::Path,
    keep: impl FnOnce(&mut crate::settings::Settings, Option<PathBuf>),
    cx: &mut gpui_kit::AsyncApp,
) {
    let Some(folder) = file.parent().map(std::path::Path::to_path_buf) else {
        return;
    };
    cx.update(|cx| crate::settings::update(cx, |settings| keep(settings, Some(folder))));
}

/// Where Show in folder goes after an export.
enum Shown {
    /// A picture or film: its folder, with it selected.
    File(PathBuf),
    /// A folder of slides: opened.
    Folder(PathBuf),
}

fn write_pictures(
    story: &Story,
    folder: &std::path::Path,
    done: &AtomicU32,
    is_stopped: &AtomicBool,
) -> Result<Option<usize>, wrapped::ExportError> {
    let mut renderer = Renderer::new(EXPORT_WIDTH);
    let count = story.slides.len();
    for index in 0..count {
        if is_stopped.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let picture = renderer
            .still(story, index)
            .ok_or(wrapped::ExportError::NoPicture {
                width: EXPORT_WIDTH,
            })?;
        let path = folder.join(format!("wrapped-{:02}.png", index + 1));
        wrapped::write_png(&picture, &path)?;
        done.store(
            ((index + 1) * 1000 / count.max(1)) as u32,
            Ordering::Relaxed,
        );
    }
    Ok(Some(count))
}

/// A drawn frame as a picture the window can show. The renderer's pixels are red, green, blue;
/// the window's are blue, green, red.
fn render_image(picture: &wrapped::Pixmap) -> Option<RenderImage> {
    let mut pixels = picture.data().to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(picture.width(), picture.height(), pixels)?;
    Some(RenderImage::new(vec![image::Frame::new(buffer)]))
}

/// The game's names, for the story: the game's own, and each city's middle on its map.
struct GameNames<'a> {
    cx: &'a App,
    places: HashMap<String, [f32; 2]>,
}

impl<'a> GameNames<'a> {
    fn new(cx: &'a App) -> Self {
        // A city's area can be several boxes: its middle is their average.
        let mut boxes: HashMap<String, Vec<[f32; 2]>> = HashMap::new();
        if let Some(places) = game_data::map_places(cx) {
            for place in places
                .iter()
                .filter(|place| place.kind == gamedata::MapPlaceKind::CityArea)
            {
                boxes
                    .entry(place.city.clone())
                    .or_default()
                    .push([place.x, place.z]);
            }
        }
        let places = boxes
            .into_iter()
            .map(|(city, boxes)| {
                let count = boxes.len() as f32;
                let x = boxes.iter().map(|at| at[0]).sum::<f32>() / count;
                let z = boxes.iter().map(|at| at[1]).sum::<f32>() / count;
                (city, [x, z])
            })
            .collect();
        Self { cx, places }
    }
}

impl Names for GameNames<'_> {
    fn city(&self, token: &str) -> Option<String> {
        game_data::known_city_name(self.cx, token)
    }

    fn region(&self, city: &str) -> Option<String> {
        game_data::city_region_name(self.cx, city)
    }

    fn cargo(&self, token: &str) -> Option<String> {
        game_data::known_cargo_name(self.cx, token)
    }

    fn truck(&self, token: &str) -> String {
        game_data::model_name_by_id(self.cx, token)
    }

    fn place(&self, city: &str) -> Option<[f32; 2]> {
        self.places.get(city).copied()
    }
}

/// The story's words in the app's language, counted the way the game counts.
/// `t!`, for the story's words: in the language chosen for the story, which needn't be the
/// app's (`AppWords::text`).
macro_rules! st {
    ($words:expr, $key:literal) => {
        $words.text($key, &[])
    };
    ($words:expr, $key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $words.text($key, &[$((stringify!($name), Arg::from($value))),+])
    };
}

struct AppWords<'a> {
    cx: &'a App,
    game: Game,
    /// The story's own language, when one was chosen for it: its words, and (below) its way
    /// with numbers. The game's names (cities, cargo) stay in the app's language, which is the
    /// one the game's data was read in.
    other: Option<Strings>,
    numbers: NumberStyle,
}

impl<'a> AppWords<'a> {
    fn new(cx: &'a App, game: Game) -> Self {
        let language = Language::from_code(&crate::settings::get(cx).wrapped_language);
        Self {
            cx,
            game,
            numbers: language.map_or_else(crate::format::current_style, Language::number_style),
            other: language.map(Strings::new),
        }
    }

    fn text(&self, key: &str, arguments: &[(&str, Arg)]) -> SharedString {
        match &self.other {
            Some(strings) => strings.text(key, arguments),
            None => crate::i18n::text(self.cx, key, arguments),
        }
    }

    fn decimal(&self, value: f64, places: usize) -> String {
        crate::format::decimal_in(value, places, self.numbers)
    }

    /// The line at every slide's foot.
    fn credit(&self) -> String {
        st!(
            self,
            "wrapped-credit",
            app = crate::APP_NAME,
            link = STORY_LINK
        )
        .to_string()
    }

    /// `ets2` or `ats`, for messages that word things by game (countries or states).
    fn game_key(&self) -> &'static str {
        match self.game {
            Game::Ets2 => "ets2",
            Game::Ats => "ats",
        }
    }

    /// `km` or `mi`, for messages that word the unit out (kilometres or miles).
    fn unit_key(&self) -> &'static str {
        if self.game.uses_miles() { "mi" } else { "km" }
    }
}

impl Words for AppWords<'_> {
    fn number(&self, value: i64) -> String {
        crate::format::thousands_in(value, self.numbers)
    }

    fn thousands(&self) -> String {
        // What the app's number style puts between thousands: found from a number written out.
        self.number(1000)
            .chars()
            .filter(|character| !character.is_ascii_digit())
            .collect()
    }

    fn distance(&self, km: i64) -> String {
        st!(
            self,
            "amount-with-unit",
            amount = self.number(self.distance_amount(km)),
            unit = self.distance_unit()
        )
        .to_string()
    }

    fn distance_amount(&self, km: i64) -> i64 {
        if self.game.uses_miles() {
            (km as f64 / KM_PER_MILE).round() as i64
        } else {
            km
        }
    }

    fn distance_unit(&self) -> String {
        if self.game.uses_miles() {
            st!(self, "unit-mi")
        } else {
            st!(self, "unit-km")
        }
        .to_string()
    }

    fn money(&self, amount: i64) -> String {
        st!(
            self,
            "wrapped-money",
            currency = self.game.currency_symbol(),
            amount = self.number(amount)
        )
        .to_string()
    }

    fn currency(&self) -> String {
        self.game.currency_symbol().to_string()
    }

    fn times(&self, count: i64) -> String {
        st!(self, "wrapped-times", count = count).to_string()
    }

    fn label(&self, label: Label) -> String {
        match label {
            Label::Distance => st!(self, "wrapped-label-distance"),
            Label::Trucks => st!(self, "wrapped-label-trucks"),
            Label::Time => st!(self, "wrapped-label-time"),
            Label::Cargo => st!(self, "wrapped-label-cargo"),
            Label::Borders => st!(self, "wrapped-label-borders"),
            Label::LongestHaul => st!(self, "wrapped-label-haul"),
            Label::Fines => st!(self, "wrapped-label-fines"),
            Label::OnTheWay => st!(self, "wrapped-label-road"),
            Label::Business => st!(self, "wrapped-label-business"),
            Label::DriverClass => st!(self, "wrapped-label-class"),
        }
        .to_string()
    }

    fn cover_lead(&self) -> String {
        st!(self, "wrapped-cover-lead").to_string()
    }

    fn cover_home(&self, city: &str) -> String {
        st!(self, "wrapped-cover-home", city = city).to_string()
    }

    fn distance_before(&self) -> String {
        st!(self, "wrapped-distance-before").to_string()
    }

    fn distance_after(&self) -> String {
        st!(self, "wrapped-distance-after", unit = self.unit_key()).to_string()
    }

    fn laps(&self, laps: f32) -> String {
        st!(
            self,
            "wrapped-laps",
            laps = self.decimal(f64::from(laps), 1)
        )
        .to_string()
    }

    fn coach(&self, km: i64, passengers: i64) -> String {
        st!(
            self,
            "wrapped-coach",
            distance = self.distance(km),
            passengers = passengers,
            shown = self.number(passengers)
        )
        .to_string()
    }

    fn trucks_headline(&self, in_brand: i64, deliveries: i64, brand: &str) -> String {
        st!(
            self,
            "wrapped-trucks-headline",
            in_brand = in_brand,
            deliveries = deliveries,
            brand = brand
        )
        .to_string()
    }

    fn trucks_owned(&self, owned: i64, used: i64) -> String {
        st!(
            self,
            "wrapped-trucks-owned",
            owned = owned,
            shown = self.number(owned),
            used = used
        )
        .to_string()
    }

    fn hours_lead(&self) -> String {
        st!(self, "wrapped-hours-lead").to_string()
    }

    fn game_days_caption(&self, years: i64) -> String {
        st!(self, "wrapped-game-days", years = years).to_string()
    }

    fn workshop_caption(&self) -> String {
        st!(self, "wrapped-workshops").to_string()
    }

    fn fuel_stops_caption(&self) -> String {
        st!(self, "wrapped-fuel-stops").to_string()
    }

    fn cargo_headline(&self, cargo: &str, count: i64) -> String {
        st!(self, "wrapped-cargo-headline", cargo = cargo, count = count).to_string()
    }

    fn cargo_never_twice(&self) -> String {
        st!(self, "wrapped-cargo-never-twice").to_string()
    }

    fn cargo_kinds(&self, kinds: i64) -> String {
        st!(self, "wrapped-cargo-kinds", kinds = kinds).to_string()
    }

    fn borders_headline(&self, cities: i64, regions: i64) -> String {
        st!(
            self,
            "wrapped-borders-headline",
            cities = cities,
            regions = regions,
            game = self.game_key()
        )
        .to_string()
    }

    fn borders_lead(&self) -> String {
        st!(self, "wrapped-borders-lead").to_string()
    }

    fn haul_headline(&self, from: &str, to: &str) -> String {
        st!(self, "wrapped-haul-headline", from = from, to = to).to_string()
    }

    fn haul_about(&self, km: i64, cargo: &str, damage: Option<i64>, is_unpaid: bool) -> String {
        // Whole sentences, one after another: each is a message of its own.
        let mut about = st!(
            self,
            "wrapped-haul-about",
            distance = self.distance(km),
            cargo = cargo
        )
        .to_string();
        if let Some(damage) = damage {
            about.push(' ');
            about.push_str(&st!(self, "wrapped-haul-damaged", damage = damage));
        }
        if is_unpaid {
            about.push(' ');
            about.push_str(&st!(self, "wrapped-haul-unpaid"));
        }
        about
    }

    fn fines_lead(&self, offences: i64, km_between: i64) -> String {
        st!(
            self,
            "wrapped-fines-lead",
            offences = offences,
            shown = self.number(offences),
            distance = self.distance(km_between)
        )
        .to_string()
    }

    fn offence(&self, kind: OffenceKind) -> String {
        match kind {
            OffenceKind::Collision => st!(self, "wrapped-offence-collision"),
            OffenceKind::NoSleep => st!(self, "wrapped-offence-no-sleep"),
            OffenceKind::WrongWay => st!(self, "wrapped-offence-wrong-way"),
            OffenceKind::SpeedCamera => st!(self, "wrapped-offence-speed-camera"),
            OffenceKind::NoLights => st!(self, "wrapped-offence-no-lights"),
            OffenceKind::RedLight => st!(self, "wrapped-offence-red-light"),
            OffenceKind::Speeding => st!(self, "wrapped-offence-speeding"),
            OffenceKind::AvoidedWeighing => st!(self, "wrapped-offence-weighing"),
            OffenceKind::IllegalTrailer => st!(self, "wrapped-offence-trailer"),
            OffenceKind::AvoidedInspection => st!(self, "wrapped-offence-inspection"),
            OffenceKind::IllegalBorderCrossing => st!(self, "wrapped-offence-border"),
            OffenceKind::HardShoulder => st!(self, "wrapped-offence-hard-shoulder"),
            OffenceKind::DamagedVehicle => st!(self, "wrapped-offence-damaged-vehicle"),
            OffenceKind::Other => st!(self, "wrapped-offence-other"),
        }
        .to_string()
    }

    fn road_headline(&self, has_ferries: bool) -> String {
        let ferries = if has_ferries { "some" } else { "none" };
        st!(self, "wrapped-road-headline", ferries = ferries).to_string()
    }

    fn fuel_figure(&self, litres: i64) -> String {
        if self.game.uses_miles() {
            let gallons = (litres as f64 / LITRES_PER_GALLON).round() as i64;
            st!(self, "wrapped-fuel-gallons", amount = self.number(gallons))
        } else {
            st!(self, "wrapped-fuel-litres", amount = self.number(litres))
        }
        .to_string()
    }

    fn fuel_caption(&self, litres: i64, km: i64) -> String {
        if self.game.uses_miles() {
            let gallons = (litres as f64 / LITRES_PER_GALLON).max(1.0);
            let miles = km as f64 / KM_PER_MILE;
            st!(
                self,
                "wrapped-fuel-mpg",
                amount = self.decimal(miles / gallons, 1)
            )
        } else {
            let per_100 = litres as f64 / (km.max(1) as f64) * 100.0;
            st!(
                self,
                "wrapped-fuel-per-100",
                amount = self.decimal(per_100, 0)
            )
        }
        .to_string()
    }

    fn collisions_caption(&self) -> String {
        st!(self, "wrapped-collisions").to_string()
    }

    fn ferries_caption(&self, routes: i64) -> String {
        st!(self, "wrapped-ferries", routes = routes).to_string()
    }

    fn earned(&self, drivers: i64, drivers_revenue: i64) -> String {
        if drivers == 0 {
            return st!(self, "wrapped-earned").to_string();
        }
        st!(
            self,
            "wrapped-earned-with-drivers",
            drivers = drivers,
            shown = self.number(drivers),
            revenue = self.money(drivers_revenue)
        )
        .to_string()
    }

    fn best_job_heading(&self) -> String {
        st!(self, "wrapped-best-job").to_string()
    }

    fn best_job_line(&self, cargo: &str, km: i64, income: i64) -> String {
        st!(
            self,
            "wrapped-best-job-line",
            cargo = cargo,
            distance = self.distance(km),
            income = self.money(income)
        )
        .to_string()
    }

    fn bank_heading(&self) -> String {
        st!(self, "wrapped-bank").to_string()
    }

    fn bank_aside(&self, is_beyond_earnings: bool) -> String {
        if is_beyond_earnings {
            st!(self, "wrapped-bank-beyond")
        } else {
            st!(self, "wrapped-bank-earned")
        }
        .to_string()
    }

    fn class_lead(&self, class: DriverClass) -> String {
        // English says "an" before a vowel: the message picks by class.
        let key = match class {
            DriverClass::AmberGambler => "amber-gambler",
            _ => "other",
        };
        st!(self, "wrapped-class-lead", class = key).to_string()
    }

    fn class_name(&self, class: DriverClass) -> String {
        match class {
            DriverClass::FreshStart => st!(self, "wrapped-class-fresh-start"),
            DriverClass::AmberGambler => st!(self, "wrapped-class-amber-gambler"),
            DriverClass::LeadFoot => st!(self, "wrapped-class-lead-foot"),
            DriverClass::ModelCitizen => st!(self, "wrapped-class-model-citizen"),
            DriverClass::LongHauler => st!(self, "wrapped-class-long-hauler"),
            DriverClass::RoadRegular => st!(self, "wrapped-class-road-regular"),
        }
        .to_string()
    }

    fn class_why(&self, class: DriverClass, facts: ClassFacts) -> String {
        match class {
            DriverClass::FreshStart => {
                st!(
                    self,
                    "wrapped-why-fresh-start",
                    deliveries = facts.deliveries
                )
            }
            DriverClass::AmberGambler => st!(
                self,
                "wrapped-why-amber-gambler",
                red_lights = facts.red_lights,
                deliveries = facts.deliveries,
                speeding = facts.speeding,
                wrong_way = facts.wrong_way
            ),
            DriverClass::LeadFoot => st!(
                self,
                "wrapped-why-lead-foot",
                speeding = facts.speeding,
                deliveries = facts.deliveries
            ),
            DriverClass::ModelCitizen => {
                st!(
                    self,
                    "wrapped-why-model-citizen",
                    deliveries = facts.deliveries
                )
            }
            DriverClass::LongHauler => st!(self, "wrapped-why-long-hauler"),
            DriverClass::RoadRegular => st!(
                self,
                "wrapped-why-road-regular",
                deliveries = facts.deliveries,
                offences = facts.offences
            ),
        }
        .to_string()
    }

    fn caption(&self, caption: Caption, count: i64) -> String {
        match caption {
            Caption::Distance => st!(
                self,
                "wrapped-caption-distance",
                unit = self.unit_key(),
                count = count
            ),
            Caption::Deliveries => st!(self, "wrapped-caption-deliveries", count = count),
            Caption::Cities => st!(self, "wrapped-caption-cities", count = count),
            Caption::Regions => st!(
                self,
                "wrapped-caption-regions",
                game = self.game_key(),
                count = count
            ),
            Caption::Fines => st!(self, "wrapped-caption-fines"),
            Caption::DriverClass => st!(self, "wrapped-caption-class"),
        }
        .to_string()
    }

    fn fines_in_thousands(&self, thousands_of: i64) -> String {
        st!(
            self,
            "wrapped-fines-thousands",
            currency = self.game.currency_symbol(),
            amount = self.number(thousands_of)
        )
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;
    use wrapped::{Offences, Problem, Summary, Tally};

    use super::*;

    #[test]
    fn exports_ask_in_the_folder_used_last_while_it_is_there() {
        let here = std::env::temp_dir();
        let usual = PathBuf::from("/usual");
        assert_eq!(start_folder(Some(here.clone()), Some(usual.clone())), here);
        // Gone (a USB stick taken out): the usual folder.
        let gone = here.join("no-such-folder-for-wrapped");
        assert_eq!(start_folder(Some(gone), Some(usual.clone())), usual);
        assert_eq!(start_folder(None, Some(usual.clone())), usual);
    }

    /// The game's names, made up: ordinary ones, or about the longest the games have.
    struct MadeUpNames {
        is_long: bool,
    }

    impl Names for MadeUpNames {
        fn city(&self, _: &str) -> Option<String> {
            Some(
                if self.is_long {
                    "Saint-Alban-du-Rhône"
                } else {
                    "Lyon"
                }
                .to_string(),
            )
        }

        fn region(&self, city: &str) -> Option<String> {
            // A different region per city, so the ranking has its six rows.
            let region = if self.is_long {
                "Bosnia and Herzegovina"
            } else {
                "France"
            };
            Some(format!("{region} {city}"))
        }

        fn cargo(&self, token: &str) -> Option<String> {
            let cargo = if self.is_long {
                "Air Conditioning Units for Heavy Machinery"
            } else {
                "Apples"
            };
            Some(format!("{cargo} {token}"))
        }

        fn truck(&self, token: &str) -> String {
            let truck = if self.is_long {
                "Mercedes-Benz New Actros 2014"
            } else {
                "Volvo FH"
            };
            format!("{truck} {token}")
        }

        fn place(&self, _: &str) -> Option<[f32; 2]> {
            Some([1000.0, 2000.0])
        }
    }

    /// An invented career with numbers about as large as a career's get, `deliveries` long.
    fn career(deliveries: usize, offences: &[(OffenceKind, i64)]) -> Summary {
        let delivery = |number: usize| save::Delivery {
            day: number as i64,
            from_company: "acme".to_string(),
            from_city: format!("a{}", number % 7),
            to_company: "bolt".to_string(),
            to_city: format!("b{}", number % 7),
            cargo: format!("c{}", number % 7),
            xp: 1000,
            income: 123_456,
            distance_km: 3_512,
            minutes: 1_200,
            cargo_damage: 1.0,
            truck: format!("t{}", number % 5),
            kind: save::DeliveryKind::FreightMarket,
        };
        let tally = |token: String, count: i64| Tally {
            token,
            count,
            km: count * 12_345,
        };
        Summary {
            truck_km: 9_876_543,
            coach_km: 876_543,
            coach_passengers: 123_456,
            truck_minutes: 987_654,
            game_days: 123_456,
            deliveries: (0..deliveries).map(delivery).collect(),
            trucks: (0..5).map(|n| tally(format!("t{n}"), 60 - n)).collect(),
            cargoes: (0..7).map(|n| tally(format!("c{n}"), 40 - n)).collect(),
            destinations: (0..7).map(|n| tally(format!("b{n}"), 30 - n)).collect(),
            visited_cities: (0..7).map(|n| format!("b{n}")).collect(),
            offences: offences
                .iter()
                .map(|(kind, count)| Offences {
                    kind: *kind,
                    count: *count,
                    fines: 1_234_567,
                })
                .collect(),
            fuel_litres: 3_456_789,
            fuel_stops: 12_345,
            workshop_visits: 12_345,
            traffic_collisions: 12_345,
            ferry_crossings: 1_234,
            ferry_routes: 123,
            delivery_income: 987_654_321,
            hired_drivers: 1_234,
            hired_drivers_revenue: 9_876_543_210,
            money: 98_765_432_100,
            home_city: "home".to_string(),
            owned_trucks: 1_234,
        }
    }

    /// Careers that between them get every slide and every driver class.
    fn careers() -> Vec<Summary> {
        let every_kind: Vec<(OffenceKind, i64)> = [
            OffenceKind::SpeedCamera,
            OffenceKind::Speeding,
            OffenceKind::AvoidedWeighing,
            OffenceKind::IllegalBorderCrossing,
            OffenceKind::AvoidedInspection,
            OffenceKind::NoSleep,
            OffenceKind::DamagedVehicle,
            OffenceKind::IllegalTrailer,
            OffenceKind::HardShoulder,
            OffenceKind::Collision,
            OffenceKind::WrongWay,
            OffenceKind::NoLights,
            OffenceKind::Other,
        ]
        .into_iter()
        .map(|kind| (kind, 1_234))
        .collect();
        let mut long_hauls = career(240, &[(OffenceKind::NoLights, 1)]);
        long_hauls.deliveries[0].distance_km = 4_000;
        let mut short_hauls = career(240, &[(OffenceKind::NoLights, 1)]);
        for delivery in &mut short_hauls.deliveries {
            delivery.distance_km = 300;
        }
        let mut modest = career(1, &[(OffenceKind::Collision, 1)]);
        modest.money = 1_859;
        modest.hired_drivers = 0;
        modest.coach_km = 0;
        vec![
            // Amber Gambler, with a table of red lights first.
            career(
                240,
                &[(OffenceKind::RedLight, 12_345), (OffenceKind::WrongWay, 1)],
            ),
            // Lead Foot, and the longest offence names.
            career(240, &every_kind),
            // Model Citizen.
            career(240, &[]),
            long_hauls,
            // Road Regular.
            short_hauls,
            // Rookie: one delivery, one of everything.
            modest,
            // Nothing at all.
            Summary::default(),
        ]
    }

    /// Every finding for every career, in a language and for a game.
    fn findings(cx: &App, game: Game, is_long: bool) -> Vec<String> {
        let names = MadeUpNames { is_long };
        let words = AppWords::new(cx, game);
        let save_name = if is_long {
            "A SAVE NAMED AT SOME LENGTH BY SOMEONE WITH TIME TO TYPE"
        } else {
            "My career"
        };
        let mut found = Vec::new();
        for (number, summary) in careers().iter().enumerate() {
            let roads = Roads::default();
            let slides = wrapped::slides(
                summary,
                &roads,
                &names,
                &words,
                game.name(),
                save_name,
                &wrapped::Options {
                    shows_bank: true,
                    credit: Some(words.credit()),
                },
            );
            let story = Story {
                slides,
                roads,
                home: None,
                thousands: words.thousands(),
                colours: Colours::default(),
            };
            for finding in wrapped::check(&story) {
                // With long names, a name being cut is as meant.
                if is_long && finding.problem == Problem::Cut {
                    continue;
                }
                found.push(format!(
                    "career {number}, slide {} ({}): {:?}: {}",
                    finding.slide, story.slides[finding.slide].label, finding.problem, finding.text
                ));
            }
        }
        found
    }

    #[gpui_kit::test]
    fn the_story_fits_its_slides_in_every_language(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let mut found = Vec::new();
            for language in Language::ALL {
                crate::format::set_style(language.number_style());
                cx.set_global(Strings::new(language));
                for game in Game::ALL {
                    // Ordinary names and the largest numbers: nothing may overlap, leave the
                    // slide or be cut (every sentence of the story fits as written). Then the
                    // longest names: they may be cut, and nothing else may go wrong.
                    for is_long in [false, true] {
                        for finding in findings(cx, game, is_long) {
                            let names = if is_long { ", long names" } else { "" };
                            found.push(format!("{} {game:?}{names}: {finding}", language.code()));
                        }
                    }
                }
            }
            // As the other tests expect to find it.
            crate::format::set_style(Language::English.number_style());
            assert!(found.is_empty(), "{found:#?}");
        });
    }

    #[gpui_kit::test]
    fn a_story_can_be_told_in_a_language_that_isnt_the_apps(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::format::set_style(Language::English.number_style());
            cx.set_global(Strings::new(Language::English));
            let english = AppWords::new(cx, Game::Ets2);
            assert_eq!(english.cover_lead(), "Every road so far.");
            assert_eq!(english.number(1_234_567), "1,234,567");

            crate::settings::update(cx, |settings| settings.wrapped_language = "de".to_string());
            let german = AppWords::new(cx, Game::Ets2);
            // The story's words and its numbers are German; the app's stay as they were.
            assert_eq!(german.cover_lead(), "Jede Straße bis heute.");
            assert_eq!(german.number(1_234_567), "1.234.567");
            assert_eq!(german.thousands(), ".");
            assert_eq!(german.distance(3_512), "3.512 km");
            assert_eq!(
                german.credit(),
                format!("{} · {STORY_LINK}", crate::APP_NAME)
            );
            assert_eq!(t!(cx, "wrapped-cover-lead"), "Every road so far.");
            assert_eq!(crate::format::thousands(1_234_567), "1,234,567");

            crate::settings::update(cx, |settings| settings.wrapped_language.clear());
        });
    }

    #[test]
    fn reset_puts_the_storys_settings_back_and_no_others() {
        let mut settings = crate::settings::Settings {
            language: Language::Swedish,
            check_for_updates: false,
            wrapped_accent: "mint".to_string(),
            wrapped_hidden: vec!["fines".to_string()],
            wrapped_light: true,
            wrapped_title: "Ten years on the road".to_string(),
            wrapped_language: "de".to_string(),
            wrapped_hide_bank: true,
            ..Default::default()
        };
        assert!(!story_settings_are_as_first(&settings));
        reset_story_settings(&mut settings);
        assert!(story_settings_are_as_first(&settings));
        let first = crate::settings::Settings::default();
        assert_eq!(settings.wrapped_accent, first.wrapped_accent);
        assert!(settings.wrapped_hidden.is_empty() && !settings.wrapped_light);
        assert!(settings.wrapped_title.is_empty() && settings.wrapped_language.is_empty());
        assert!(!settings.wrapped_hide_bank);
        // The editor's own settings stay as chosen.
        assert_eq!(settings.language, Language::Swedish);
        assert!(!settings.check_for_updates);
    }
}
