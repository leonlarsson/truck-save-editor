//! Development builds only: `TSE_SCRIPT=<file>` drives the open save through a list of steps, one
//! per line, once the game's data and map are read. It's how `scripts/screenshots.sh` takes every
//! picture in one run, without keystrokes or clicks:
//!
//! ```text
//! page gallery            go to a page, by its slug (`TSE_PAGE`'s names)
//! theme dark              light or dark, for this run only (the settings stay as they are)
//! run Visit every city    a palette command, by its label as the palette shows it
//! open truck              open the first truck's panel (or `trailer`, `coach`; `garage`: one with a free driver slot; `truck-fill`: Fill with trucks for it)
//! pick 3                  tick the first three rows' checkboxes (on Cities or Gallery)
//! zoom out 3              Live's map three steps out (or `in`)
//! close                   close the open panel or dialog
//! wait 1500               wait that many milliseconds (World map draws its tiles meanwhile)
//! shot gallery-dark       ask for a picture (see below), and wait until it's taken
//! ```
//!
//! The app can't capture its own window, so `shot <name>` writes `<name>` into `request` in the
//! folder `TSE_SHOT_DIR` names, and waits until the script capturing the window deletes it.
//! Lines starting with `#` are notes. When the steps are done, `done` is written there too.

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{
    Context, InputEvent as _, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, ScrollDelta, ScrollEvent, Window, point, px,
};

use crate::pages::Page;
use crate::workspace::Workspace;

/// One step of a script.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Page(Page),
    /// Shows the theme chosen for the system's light (`false`) or dark (`true`), without keeping
    /// it.
    Theme(bool),
    /// Shows a built-in theme by its name (`night-cab`), without keeping it.
    ThemeNamed(crate::themes::ThemeId),
    Run(String),
    Open(save::VehicleKind),
    /// Opens the first of these in 3D, as its panel's Larger view does (`open 3d trailer`).
    OpenIn3d(save::VehicleKind),
    /// Opens the panel of the first truck in a garage with a hired driver (`true`) or with no
    /// driver (`false`).
    OpenTruckWithDriver(bool),
    /// Opens a truck's Parts (the one whose model's id has this in it), and puts a part on
    /// (`r_grill/shape1`) unless it's empty.
    OpenParts(String, String),
    /// Copies the parts and paint of the first truck whose model's id has this in it.
    CopyOutfit(String),
    /// Presses a key, as on the keyboard (`left`, `right`, `escape`, `enter`).
    Key(&'static str),
    /// Clicks a place in the window, in the pixels of its picture (`click 834 272`): the app's own
    /// event, so no pointer moves.
    Click(f32, f32),
    /// Turns the mouse wheel over a place, this many notches up (`scroll 1000 150 3`), or down
    /// (`-3`).
    Scroll(f32, f32, f32),
    /// Wrapped as after exporting a picture (`false`) or a folder of slides (`true`).
    Exported(bool),
    /// Opens the panel of the company's first garage with a free driver slot (else its first).
    OpenGarage,
    /// Opens Fill with trucks for that same garage.
    OpenTruckFill,
    /// Picks the first rows of the page's table, as ticking their checkboxes would.
    Pick(usize),
    /// Zooms Live's map in (`true`) or out, this many steps.
    Zoom(bool, u32),
    /// Opens World map on a city, by its token (`istanbul`), close up.
    Find(String),
    /// Shows All data's Text and searches it, as Ctrl+F and typing would (`find-text bank`).
    FindText(String),
    /// Shows one of Text's files (`text-file profile.sii`).
    TextFile(String),
    /// Types over the first place in Text that holds some text (`edit-text a: 1 => a: 2`).
    EditText(String, String),
    /// Presses Text's Apply.
    ApplyText,
    /// Takes a folder for backups on Settings, as Choose folder… does once it's picked
    /// (`backups-folder /tmp/elsewhere`): refused with a reason, or asking about the backups.
    BackupsFolder(std::path::PathBuf),
    /// Shows (`true`) or hides the roads a truck can't drive on every map: the setting Live's
    /// settings and World map's legend change.
    Undrivable(bool),
    /// Turns Live's log on (`true`) or off, as Settings' switch does (`live-log on`).
    LiveLog(bool),
    /// Opens Save over another…'s list of saves, as its button in the save dialog does.
    SaveOver,
    /// The thank-you shown once after a few saves.
    Thanks,
    Close,
    Wait(u64),
    Shot(String),
}

/// The steps in a script's text; a line that isn't a step is reported and skipped.
pub fn parse(text: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        let step = match word {
            "page" => Page::ALL
                .into_iter()
                .find(|page| page.slug() == rest)
                .map(Step::Page),
            "theme" => match rest {
                "light" => Some(Step::Theme(false)),
                "dark" => Some(Step::Theme(true)),
                name => crate::themes::ThemeId::from_code(name).map(Step::ThemeNamed),
            },
            "run" if !rest.is_empty() => Some(Step::Run(rest.to_string())),
            "click" => numbers(rest).map(|[x, y]| Step::Click(x, y)),
            "scroll" => numbers(rest).map(|[x, y, notches]| Step::Scroll(x, y, notches)),
            "pick" => rest.parse().ok().map(Step::Pick),
            "find" if !rest.is_empty() => Some(Step::Find(rest.to_string())),
            "find-text" if !rest.is_empty() => Some(Step::FindText(rest.to_string())),
            "text-file" if !rest.is_empty() => Some(Step::TextFile(rest.to_string())),
            "edit-text" => rest
                .split_once(" => ")
                .map(|(find, with)| Step::EditText(find.to_string(), with.to_string())),
            "apply-text" => Some(Step::ApplyText),
            "backups-folder" if !rest.is_empty() => {
                Some(Step::BackupsFolder(std::path::PathBuf::from(rest)))
            }
            "live-log" => match rest {
                "on" => Some(Step::LiveLog(true)),
                "off" => Some(Step::LiveLog(false)),
                _ => None,
            },
            "undrivable" => match rest {
                "shown" => Some(Step::Undrivable(true)),
                "hidden" => Some(Step::Undrivable(false)),
                _ => None,
            },
            "zoom" => {
                let (way, times) = rest.split_once(' ').unwrap_or((rest, "1"));
                let times = times.trim().parse().ok();
                match (way, times) {
                    ("in", Some(times)) => Some(Step::Zoom(true, times)),
                    ("out", Some(times)) => Some(Step::Zoom(false, times)),
                    _ => None,
                }
            }
            "exported" => match rest {
                "picture" => Some(Step::Exported(false)),
                "folder" => Some(Step::Exported(true)),
                _ => None,
            },
            "save-over" => Some(Step::SaveOver),
            "thanks" => Some(Step::Thanks),
            "copy-parts" if !rest.is_empty() => Some(Step::CopyOutfit(rest.to_string())),
            "close" => Some(Step::Close),
            "wait" => rest.parse().ok().map(Step::Wait),
            "open" => match rest {
                "truck" => Some(Step::Open(save::VehicleKind::Truck)),
                "trailer" => Some(Step::Open(save::VehicleKind::Trailer)),
                "coach" => Some(Step::Open(save::VehicleKind::Coach)),
                "garage" => Some(Step::OpenGarage),
                "truck-fill" => Some(Step::OpenTruckFill),
                "truck-driven" => Some(Step::OpenTruckWithDriver(true)),
                "truck-driverless" => Some(Step::OpenTruckWithDriver(false)),
                "3d truck" => Some(Step::OpenIn3d(save::VehicleKind::Truck)),
                "3d trailer" => Some(Step::OpenIn3d(save::VehicleKind::Trailer)),
                "3d coach" => Some(Step::OpenIn3d(save::VehicleKind::Coach)),
                _ => rest.strip_prefix("parts ").map(|rest| {
                    let (model, part) = rest.split_once(' ').unwrap_or((rest, ""));
                    Step::OpenParts(model.to_string(), part.to_string())
                }),
            },
            // Only keys named here: a keystroke is parsed from a `'static` text.
            "key" => ["left", "right", "escape", "enter", "tab"]
                .into_iter()
                .find(|key| *key == rest)
                .map(Step::Key),
            "shot" if !rest.is_empty() => Some(Step::Shot(rest.to_string())),
            _ => None,
        };
        match step {
            Some(step) => steps.push(step),
            None => eprintln!("TSE_SCRIPT: skipped a line it doesn't know: {line}"),
        }
    }
    steps
}

/// Starts the script `TSE_SCRIPT` names, if any (development builds only).
pub fn start(window: &mut Window, cx: &mut Context<Workspace>) {
    if !cfg!(debug_assertions) {
        return;
    }
    let Some(script) = std::env::var_os("TSE_SCRIPT") else {
        return;
    };
    let steps = match std::fs::read_to_string(&script) {
        Ok(text) => parse(&text),
        Err(error) => {
            eprintln!("TSE_SCRIPT: can't read it: {error}");
            return;
        }
    };
    let shots = std::env::var_os("TSE_SHOT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    cx.spawn_in(window, async move |this, cx| {
        // A copy of the executor: the closure can't hold on to `cx`, which each step needs.
        let executor = cx.background_executor().clone();
        let pause = |ms: u64| executor.timer(Duration::from_millis(ms));
        // Until the save is open and the game's data and map are read.
        loop {
            let is_ready = this
                .update(cx, |this, cx| this.is_ready_for_script(cx))
                .unwrap_or(false);
            if is_ready {
                break;
            }
            pause(100).await;
        }
        for step in steps {
            match step {
                Step::Wait(ms) => pause(ms).await,
                Step::Shot(name) => {
                    // A moment to draw what the last step changed.
                    pause(300).await;
                    let request = shots.join("request");
                    if std::fs::write(&request, &name).is_err() {
                        eprintln!("TSE_SCRIPT: can't ask for a picture in {}", shots.display());
                        continue;
                    }
                    // Taken when the capturing script deletes the request (ten seconds at most).
                    for _ in 0..200 {
                        if !request.exists() {
                            break;
                        }
                        pause(50).await;
                    }
                }
                step => {
                    let _ = this.update_in(cx, |this, window, cx| this.run_step(step, window, cx));
                }
            }
        }
        let _ = std::fs::write(shots.join("done"), "done");
    })
    .detach();
}

/// Carries out a step that acts on the app (not a wait or a picture).
pub fn act(
    workspace: &mut Workspace,
    step: Step,
    has_coaches: bool,
    session: Option<gpui_kit::Entity<crate::session::Session>>,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) {
    // Whether the step opens Fill with trucks rather than the garage's own panel.
    let step_fills = step == Step::OpenTruckFill;
    // Whether it opens the vehicle in 3D rather than its panel.
    let is_in_3d = matches!(step, Step::OpenIn3d(_));
    match step {
        Step::Page(page) => workspace.go_to(page, cx),
        Step::ThemeNamed(theme) => {
            crate::theme::show_for_now(theme, window, cx);
            window.refresh();
        }
        Step::Theme(is_dark) => {
            crate::theme::show_mode(is_dark, window, cx);
            window.refresh();
        }
        Step::Run(name) => match crate::palette::command_named(&name, has_coaches, cx) {
            Some(command) => workspace.run(command, window, cx),
            None => eprintln!("TSE_SCRIPT: no palette command is called {name}"),
        },
        Step::Open(kind) | Step::OpenIn3d(kind) => {
            let vehicle = session.as_ref().and_then(|session| {
                session
                    .read(cx)
                    .vehicles()
                    .into_iter()
                    .find(|vehicle| vehicle.kind == kind)
            });
            match (session, vehicle) {
                (Some(session), Some(vehicle)) if is_in_3d => {
                    crate::pages::details::open_in_3d(session, &vehicle, window, cx)
                }
                (Some(session), Some(vehicle)) => {
                    crate::pages::details::open_vehicle(session, &vehicle, window, cx)
                }
                _ => eprintln!("TSE_SCRIPT: the save has no {kind:?} to open"),
            }
        }
        Step::OpenParts(model, part) => {
            let vehicle = session
                .as_ref()
                .and_then(|session| of_model(session, &model, cx));
            match (session, vehicle) {
                (Some(session), Some(vehicle)) => {
                    let wanted = (!part.is_empty()).then_some(part);
                    crate::pages::details::open_parts(session, vehicle.id, wanted, window, cx)
                }
                _ => eprintln!("TSE_SCRIPT: the save has no {model}"),
            }
        }
        Step::CopyOutfit(model) => {
            let vehicle = session
                .as_ref()
                .and_then(|session| of_model(session, &model, cx));
            match (session, vehicle) {
                (Some(session), Some(vehicle)) => crate::outfit::copy(&session, &vehicle.id, cx),
                _ => eprintln!("TSE_SCRIPT: the save has no {model}"),
            }
        }
        Step::OpenTruckWithDriver(has_driver) => {
            let truck = session.as_ref().and_then(|session| {
                let session = session.read(cx);
                let hired: Vec<String> = session.drivers().into_iter().map(|d| d.id).collect();
                session.vehicles().into_iter().find(|vehicle| {
                    let driver = session.truck_driver(&vehicle.id);
                    vehicle.kind == save::VehicleKind::Truck
                        && vehicle.garage_city.is_some()
                        && match &driver {
                            Some(id) => has_driver && hired.contains(id),
                            None => !has_driver,
                        }
                })
            });
            match (session, truck) {
                (Some(session), Some(truck)) => {
                    crate::pages::details::open_vehicle(session, &truck, window, cx)
                }
                _ => eprintln!("TSE_SCRIPT: the save has no such truck to open"),
            }
        }
        Step::Key(key) => match gpui_kit::Keystroke::parse(key) {
            // After this step: the key's handler may update the workspace, which this step is
            // running inside of.
            Ok(keystroke) => window.defer(cx, move |window, cx| {
                window.dispatch_keystroke(keystroke, cx);
            }),
            Err(_) => eprintln!("TSE_SCRIPT: can't press {key}"),
        },
        Step::Click(x, y) => {
            let (position, button) = (point(px(x), px(y)), MouseButton::Left);
            send(
                window,
                cx,
                vec![
                    MouseMoveEvent {
                        position,
                        ..MouseMoveEvent::default()
                    }
                    .to_platform_input(),
                    MouseDownEvent {
                        button,
                        position,
                        click_count: 1,
                        ..MouseDownEvent::default()
                    }
                    .to_platform_input(),
                    MouseUpEvent {
                        button,
                        position,
                        click_count: 1,
                        ..MouseUpEvent::default()
                    }
                    .to_platform_input(),
                ],
            );
        }
        Step::Scroll(x, y, notches) => {
            let position = point(px(x), px(y));
            let moved = MouseMoveEvent {
                position,
                ..MouseMoveEvent::default()
            };
            let scrolled = ScrollEvent {
                position,
                // Three lines a notch, as Windows has it unless it's changed.
                delta: ScrollDelta::Lines(point(0., notches * 3.)),
                ..ScrollEvent::default()
            };
            let events = vec![moved.to_platform_input(), scrolled.to_platform_input()];
            send(window, cx, events);
        }
        Step::OpenGarage | Step::OpenTruckFill => {
            let garage = session.as_ref().and_then(|session| {
                let garages = session.read(cx).garages();
                let owned = || garages.iter().filter(|garage| garage.is_owned);
                owned()
                    .find(|garage| garage.drivers < garage.slots)
                    .or_else(|| owned().next())
                    .cloned()
            });
            match (session, garage) {
                (Some(session), Some(garage)) if step_fills => {
                    crate::pages::buy::open_fill(session, vec![garage.id], window, cx)
                }
                (Some(session), Some(garage)) => {
                    crate::pages::details::open_garage(session, &garage, window, cx)
                }
                _ => eprintln!("TSE_SCRIPT: the save has no garage to open"),
            }
        }
        Step::Pick(count) => workspace.dev_pick(count, cx),
        Step::Exported(is_folder) => workspace.dev_exported(is_folder, cx),
        Step::Zoom(is_in, times) => workspace.dev_zoom(is_in, times, cx),
        Step::FindText(query) => workspace.dev_find_text(query, window, cx),
        Step::TextFile(name) => workspace.dev_text(window, cx, |text, window, cx| {
            text.dev_show_file(&name, window, cx)
        }),
        Step::EditText(find, with) => workspace.dev_text(window, cx, |text, window, cx| {
            text.dev_edit(&find, &with, window, cx)
        }),
        Step::ApplyText => {
            workspace.dev_text(window, cx, |text, window, cx| text.dev_apply(window, cx))
        }
        Step::BackupsFolder(dir) => workspace.dev_backups_folder(dir, window, cx),
        Step::SaveOver => workspace.dev_save_over(window, cx),
        Step::Thanks => crate::support::open_thanks(window, cx),
        Step::Find(token) => {
            workspace.go_to(Page::WorldMap, cx);
            crate::workspace::show_on_world_map(crate::pages::world_map::MapSpot::City(token), cx);
        }
        Step::Undrivable(is_shown) => {
            crate::settings::update(cx, |settings| settings.map_hides_undrivable = !is_shown);
            cx.refresh_windows();
        }
        Step::LiveLog(is_on) => {
            crate::settings::update(cx, |settings| settings.writes_live_log = is_on);
            cx.refresh_windows();
        }
        Step::Close => {
            window.close_dialog(cx);
            window.close_sheet(cx);
        }
        Step::Wait(_) | Step::Shot(_) => {}
    }
}

/// Exactly this many numbers, with spaces between.
fn numbers<const COUNT: usize>(text: &str) -> Option<[f32; COUNT]> {
    let numbers: Option<Vec<f32>> = text
        .split_whitespace()
        .map(|number| number.parse().ok())
        .collect();
    numbers?.try_into().ok()
}

/// Gives the window the mouse's events, after this step: their handlers may update the workspace,
/// which the step is running inside of.
fn send(window: &mut Window, cx: &mut Context<Workspace>, events: Vec<PlatformInput>) {
    window.defer(cx, move |window, cx| {
        for event in events {
            window.dispatch_event(event, cx);
        }
    });
}

/// The save's first truck or coach whose model's id has this in it.
fn of_model(
    session: &gpui_kit::Entity<crate::session::Session>,
    model: &str,
    cx: &gpui_kit::App,
) -> Option<save::Vehicle> {
    session.read(cx).vehicles().into_iter().find(|vehicle| {
        vehicle
            .model_id
            .as_ref()
            .is_some_and(|id| id.contains(model))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_script() {
        let steps = parse(
            "# a note\npage gallery\ntheme dark\ntheme night-cab\ntheme no-such-theme\nundrivable shown\nrun Visit every city\nopen trailer\nsave-over\nclose\nwait 500\nclick 10 20\nclick 10\nscroll 10 20 -3\nshot gallery-dark\nfly away\n",
        );
        assert_eq!(
            steps,
            [
                Step::Page(Page::Gallery),
                Step::Theme(true),
                Step::ThemeNamed(crate::themes::ThemeId::BuiltIn(
                    crate::themes::BuiltIn::NightCab
                )),
                Step::Undrivable(true),
                Step::Run("Visit every city".to_string()),
                Step::Open(save::VehicleKind::Trailer),
                Step::SaveOver,
                Step::Close,
                Step::Wait(500),
                Step::Click(10.0, 20.0),
                Step::Scroll(10.0, 20.0, -3.0),
                Step::Shot("gallery-dark".to_string()),
            ]
        );
    }
}
