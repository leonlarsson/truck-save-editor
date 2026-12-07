//! Live: the game as it runs, on the map. The map fills the page and follows the truck, with the
//! road driven this session behind it and a flag on the job's destination; over it sit the drive
//! in numbers (speed against the limit, gear, fuel, rest), the truck's wear, the job, and this
//! session (what was driven, earned and paid, and what just happened). Read-only: it shows what
//! the game says (see `crate::live`) and changes nothing.
//!
//! The game says it through the editor's plugin. The page's Plugin menu puts it into the game's
//! folder, updates it and takes it out again, at any time (also while the game runs). Until the
//! game is heard, the page says how to get there.

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, StyledExt as _,
    button::{ButtonGroup, ButtonVariants as _},
    checkbox::Checkbox,
    h_flex,
    popover::Popover,
    progress::Progress,
    switch::Switch,
    tag::Tag,
    v_flex,
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, WeakEntity, Window, div, prelude::FluentBuilder as _,
    px, rems,
};

use live::{Event, Snapshot};

use crate::format::{decimal, thousands};
use crate::game_data;
use crate::i18n::t;
use crate::labels;
use crate::live::PluginState;
use crate::pages::live_map_window::MapWindow;
use crate::pages::map_view::{Layer, MapView};
use crate::session::Session;
use crate::ui::{Divided, MapCard, Meter, Section, Tip as _, page_body};
use crate::units;

/// Metres a second in a kilometre an hour, and in a mile an hour.
const KMH: f32 = 3.6;
const MPH: f32 = 2.236_936;
/// US gallons in a litre.
const GALLONS_PER_LITRE: f32 = 0.264_172;
/// Minutes in a game day.
const DAY: u32 = 1440;
/// How far over the limit counts as over it, in metres a second (about 2 km/h: the needle
/// wobbles).
const OVER_THE_LIMIT_BY: f32 = 0.6;
/// How many of the newest events the session card lists.
const SHOWN_EVENTS: usize = 5;

/// How often the game's folder is looked at for the plugin (see `LivePage::plugin_looked_at`).
const PLUGIN_LOOKED_AT_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// How often the profile is looked at for a newer save (see `LivePage::coach`).
const SAVE_LOOKED_AT_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// What Live can show or hide (its settings menu): the panels over the map, and what the map
/// shows. Hidden ones are kept in the settings by `name`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Speed,
    Drive,
    Truck,
    Session,
    Job,
    Driven,
    NotDriven,
    Trail,
    Destination,
    Names,
    Garages,
    Viewpoints,
    PhotoTrophies,
    SavedTruck,
}

impl Part {
    /// The panels, as they sit on the page: top left to bottom.
    const PANELS: [Part; 5] = [
        Part::Speed,
        Part::Drive,
        Part::Session,
        Part::Truck,
        Part::Job,
    ];
    /// What the map shows.
    const MAP: [Part; 9] = [
        Part::Driven,
        Part::NotDriven,
        Part::Trail,
        Part::Destination,
        Part::Names,
        Part::Garages,
        Part::Viewpoints,
        Part::PhotoTrophies,
        Part::SavedTruck,
    ];

    /// Its name in the settings file.
    fn name(self) -> &'static str {
        match self {
            Part::Speed => "speed",
            Part::Drive => "drive",
            Part::Truck => "truck",
            Part::Session => "session",
            Part::Job => "job",
            Part::Driven => "driven_roads",
            Part::NotDriven => "other_roads",
            Part::Trail => "trail",
            Part::Destination => "destination",
            Part::Names => "names",
            Part::Garages => "garages",
            Part::Viewpoints => "viewpoints",
            Part::PhotoTrophies => "photo_trophies",
            Part::SavedTruck => "saved_truck",
        }
    }

    fn label(self, cx: &App) -> SharedString {
        match self {
            Part::Speed => t!(cx, "live-part-speed"),
            Part::Drive => t!(cx, "live-part-drive"),
            Part::Truck => t!(cx, "live-part-truck"),
            Part::Session => t!(cx, "live-session"),
            Part::Job => t!(cx, "live-part-job"),
            Part::Driven => t!(cx, "live-part-driven"),
            Part::NotDriven => t!(cx, "live-part-not-driven"),
            Part::Trail => t!(cx, "live-part-trail"),
            Part::Destination => t!(cx, "live-part-destination"),
            Part::Names => t!(cx, "map-view-names"),
            Part::Garages => t!(cx, "map-view-garages"),
            Part::Viewpoints => t!(cx, "gallery-viewpoints"),
            Part::PhotoTrophies => t!(cx, "gallery-photo-trophies"),
            Part::SavedTruck => t!(cx, "live-part-saved-truck"),
        }
    }

    /// The map's layer it shows or hides, for what's on the map.
    fn layer(self) -> Option<Layer> {
        match self {
            Part::Speed | Part::Drive | Part::Truck | Part::Session | Part::Job => None,
            Part::Driven => Some(Layer::Driven),
            Part::NotDriven => Some(Layer::NotDriven),
            Part::Trail => Some(Layer::Trail),
            Part::Destination => Some(Layer::Destination),
            Part::Names => Some(Layer::Names),
            Part::Garages => Some(Layer::Garages),
            Part::Viewpoints => Some(Layer::Viewpoints),
            Part::PhotoTrophies => Some(Layer::PhotoTrophies),
            Part::SavedTruck => Some(Layer::Truck),
        }
    }

    /// Whether Live, or its map window, shows it (everything does on Live, until hidden in its
    /// settings; the window starts with the map alone).
    fn is_shown(self, view: LiveView, cx: &App) -> bool {
        !view
            .hidden(&crate::settings::get(cx))
            .contains(&self.name())
    }
}

/// Where Live is shown: on its page, or in its map window. Each has its own settings (what it
/// shows, north up), chosen in the same menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveView {
    Page,
    Window,
}

impl LiveView {
    /// What it hides, by name.
    fn hidden(self, settings: &crate::settings::Settings) -> Vec<&str> {
        let hidden = match self {
            LiveView::Page => &settings.live_hidden,
            LiveView::Window => &settings.map_window_hidden,
        };
        hidden.iter().map(String::as_str).collect()
    }

    fn keeps_north_up(self, cx: &App) -> bool {
        let settings = crate::settings::get(cx);
        match self {
            LiveView::Page => settings.live_north_up,
            LiveView::Window => settings.map_window_north_up,
        }
    }

    /// North always up, or the map turning as you drive; kept in the settings (the maps pick it
    /// up from there, see `apply_settings`).
    fn set_north_up(self, north_up: bool, cx: &mut App) {
        crate::settings::update(cx, |settings| match self {
            LiveView::Page => settings.live_north_up = north_up,
            LiveView::Window => settings.map_window_north_up = north_up,
        });
    }

    /// Shows or hides one of its parts, and keeps that in the settings. The maps pick it up from
    /// there (see `apply_settings`); the panels are drawn again.
    fn set_shown(self, part: Part, shown: bool, cx: &mut App) {
        crate::settings::update(cx, |settings| {
            let hidden = match self {
                LiveView::Page => &mut settings.live_hidden,
                LiveView::Window => &mut settings.map_window_hidden,
            };
            hidden.retain(|name| name != part.name());
            if !shown {
                hidden.push(part.name().to_string());
            }
        });
        cx.refresh_windows();
    }
}

/// Puts Live's settings, or its map window's, on a map: north up or turning as you drive, and
/// what it shows. Each map puts them on again whenever the settings change.
pub fn apply_settings(map: &mut MapView, view: LiveView, cx: &mut Context<MapView>) {
    map.set_keeps_north_up(view.keeps_north_up(cx), cx);
    for part in Part::MAP {
        if let Some(layer) = part.layer() {
            map.set_layer(layer, part.is_shown(view, cx), cx);
        }
    }
}

/// The map's zoom buttons (in, out, the whole map) and Follow player, on Live and in its map
/// window.
pub fn map_controls(
    map_view: &Entity<MapView>,
    has_position: bool,
    cx: &App,
) -> impl IntoElement + use<> {
    let follows = map_view.read(cx).follows_live();
    let map_for_zoom = map_view.clone();
    let map_for_follow = map_view.clone();
    h_flex()
        .gap_3()
        .items_center()
        .child(
            ButtonGroup::new("live-zoom")
                .outline()
                .small()
                .child(
                    crate::ui::button("zoom-in")
                        .label("+")
                        .tip(t!(cx, "map-view-zoom-in"))
                        .accessibility_label(t!(cx, "map-view-zoom-in")),
                )
                .child(
                    crate::ui::button("zoom-out")
                        .label("−")
                        .tip(t!(cx, "map-view-zoom-out"))
                        .accessibility_label(t!(cx, "map-view-zoom-out")),
                )
                .child(crate::ui::button("zoom-fit").label(t!(cx, "map-view-fit")))
                .on_click(move |clicked: &Vec<usize>, _, cx| {
                    let clicked = clicked.first().copied();
                    map_for_zoom.update(cx, |map, cx| match clicked {
                        Some(0) => map.zoom_in(cx),
                        Some(1) => map.zoom_out(cx),
                        Some(2) => {
                            // The whole map: no longer about the truck.
                            map.follow_live(false, cx);
                            map.fit(cx);
                        }
                        _ => {}
                    });
                }),
        )
        // Dragging the map lets go of the truck, and unticks this.
        .child(
            Checkbox::new("follow-truck")
                .label(t!(cx, "live-follow"))
                .checked(follows)
                .disabled(!has_position)
                .on_change(move |checked: &bool, _, cx| {
                    let follows = *checked;
                    map_for_follow.update(cx, |map, cx| map.follow_live(follows, cx));
                }),
        )
}

pub struct LivePage {
    session: Entity<Session>,
    map_view: Entity<MapView>,
    /// The map in a window of its own, once opened (it may have been closed since).
    map_window: Option<MapWindow>,
    /// The coach service being driven, from the profile's newest save. The game's telemetry
    /// only knows cargo jobs, but the game saves when a service starts and at every stop, so the
    /// newest save knows the service. Read again whenever the game writes a newer save (only
    /// every so often while driving, so only what holds between saves is shown: not the
    /// passengers' satisfaction, which moves all the time).
    coach: Option<save::CurrentCoachService>,
    _watching_saves: Option<gpui_kit::Task<()>>,
    /// Why adding or removing the plugin didn't work, if it didn't.
    plugin_problem: Option<SharedString>,
    /// Whether the plugin is in the game's folder, and when that was last looked at: the page
    /// is drawn ten times a second while driving, and looking is reading the disk.
    plugin_looked_at: std::cell::Cell<Option<(std::time::Instant, PluginState)>>,
    /// Whether the settings menu is open (the palette's Live settings opens it).
    is_settings_open: bool,
    _subscriptions: Vec<Subscription>,
}

/// What the Plugin menu shows, worked out before it's drawn (the menu's content is drawn by the
/// kit, which can't borrow the page).
#[derive(Clone)]
struct PluginInfo {
    page: WeakEntity<LivePage>,
    state: PluginState,
    is_heard: bool,
    is_older: bool,
    /// Why the plugin can't be added, when it can't.
    blocked: Option<SharedString>,
    problem: Option<SharedString>,
    /// The plugin's file in the game's folder (there or not).
    file: Option<std::path::PathBuf>,
}

impl LivePage {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let map_view = cx.new(|cx| {
            let mut map = MapView::new(session.clone(), cx)
                .bare()
                .logged_as("Live page");
            map.follow_live(true, cx);
            // What the player hid on the map last time stays hidden.
            apply_settings(&mut map, LiveView::Page, cx);
            map
        });
        let _subscriptions = vec![
            // Something new from the game: drawn again, and the flag follows the job.
            crate::live::observe_with(cx, |this, cx| {
                this.flag_destination(cx);
                cx.notify();
            }),
            // Its Follow player box says whether the map still follows (dragging lets go).
            cx.observe(&map_view, |_, _, cx| cx.notify()),
            // Its settings changed (in its menu): the map shows them.
            cx.observe_global::<crate::settings::Settings>(|this, cx| {
                this.map_view
                    .update(cx, |map, cx| apply_settings(map, LiveView::Page, cx));
            }),
        ];
        // Tests have no game writing saves to watch for.
        let _watching_saves = (!cfg!(test)).then(|| Self::watch_saves(cx));
        // The save closes (or another opens): its map window closes with it.
        cx.on_release(|page: &mut Self, cx| {
            if let Some(map_window) = page.map_window.take() {
                map_window.close(cx);
            }
        })
        .detach();
        let mut page = Self {
            session,
            map_view,
            map_window: None,
            coach: None,
            _watching_saves,
            plugin_problem: None,
            plugin_looked_at: std::cell::Cell::new(None),
            is_settings_open: false,
            _subscriptions,
        };
        page.flag_destination(cx);
        page
    }

    /// Flags where the job goes on the map: the cargo job's city, else the coach service's next
    /// stop when that's a city's.
    fn flag_destination(&mut self, cx: &mut Context<Self>) {
        let snapshot = crate::live::snapshot(cx);
        let cargo_city = snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.job.as_ref())
            .map(|job| job.destination_city_id.clone())
            .filter(|city| !city.is_empty());
        let coach_city = self
            .coach
            .as_ref()
            .filter(|_| snapshot.is_some())
            .and_then(|coach| save::CurrentCoachService::stop_city(&coach.to_stop))
            .map(str::to_string);
        let city = cargo_city.or(coach_city);
        if let Some(map_window) = &self.map_window {
            map_window.set_destination(city.clone(), cx);
        }
        self.map_view
            .update(cx, |map, cx| map.set_destination(city, cx));
    }

    /// Opens the map in a window of its own, or brings it to the front when it's open already.
    pub fn open_map_window(&mut self, cx: &mut Context<Self>) {
        if let Some(map_window) = &self.map_window
            && map_window.is_open(cx)
        {
            map_window.activate(cx);
            return;
        }
        let destination = self.map_view.read(cx).destination();
        let session = self.session.clone();
        let page = cx.entity().downgrade();
        // Opened once this update is over: the window draws Live's panels as it opens, and this
        // page can't be borrowed for that while it's busy here.
        cx.defer(move |cx| {
            let map_window = MapWindow::open(session, page.clone(), destination, cx);
            let _ = page.update(cx, |page, _| page.map_window = map_window);
        });
    }

    /// Keeps `coach` current: while the game is heard without a cargo job, looks for a newer
    /// save in the profile every few seconds and reads the coach service from it, in the
    /// background (a large save takes a moment to decode).
    fn watch_saves(cx: &mut Context<Self>) -> gpui_kit::Task<()> {
        cx.spawn(async move |this, cx| {
            // The save read last: its file and when it was written.
            let mut read: Option<(std::path::PathBuf, std::time::SystemTime)> = None;
            loop {
                // The profile to look in, when there's something to look for. The page is gone
                // when this fails: stop.
                let Ok(profile_dir) = this.update(cx, |this, cx| {
                    let is_wanted =
                        crate::live::snapshot(cx).is_some_and(|snapshot| snapshot.job.is_none());
                    is_wanted.then(|| this.session.read(cx).profile().dir.clone())
                }) else {
                    return;
                };
                if let Some(profile_dir) = profile_dir {
                    let already_read = read.clone();
                    let newer = cx
                        .background_spawn(async move {
                            let newest = newest_save(&profile_dir)?;
                            if Some(&newest) == already_read.as_ref() {
                                return None;
                            }
                            // A save the game is still writing doesn't decode: tried again on
                            // the next look.
                            let bytes = std::fs::read(&newest.0).ok()?;
                            let document = sii::read(&bytes).ok()?;
                            Some((newest, save::current_coach_service(&document)))
                        })
                        .await;
                    if let Some((newest, coach)) = newer {
                        read = Some(newest);
                        let _ = this.update(cx, |this, cx| {
                            this.coach = coach;
                            this.flag_destination(cx);
                            cx.notify();
                        });
                    }
                }
                cx.background_executor().timer(SAVE_LOOKED_AT_EVERY).await;
            }
        })
    }

    /// Puts the plugin into the game's folder (also over an older one), or takes it out.
    fn change_plugin(&mut self, is_adding: bool, cx: &mut Context<Self>) {
        let Some(install_dir) = game_data::install_dir(cx) else {
            return;
        };
        let result = if is_adding {
            crate::live::install_plugin(&install_dir)
        } else {
            crate::live::remove_plugin(&install_dir)
        };
        self.plugin_problem = result
            .err()
            .map(|error| t!(cx, "live-plugin-failed", error = error.to_string()));
        // Looked at again right away.
        self.plugin_looked_at.set(None);
        cx.notify();
    }

    /// Whether the plugin is in the game's folder, looked at again at most every other second.
    fn plugin_state(&self, install_dir: Option<&std::path::Path>) -> PluginState {
        let Some(install_dir) = install_dir else {
            return PluginState::NotAdded;
        };
        if let Some((when, state)) = self.plugin_looked_at.get()
            && when.elapsed() < PLUGIN_LOOKED_AT_EVERY
        {
            return state;
        }
        let state = crate::live::plugin_state(install_dir);
        self.plugin_looked_at
            .set(Some((std::time::Instant::now(), state)));
        state
    }

    /// What the Plugin menu and the steps say about the plugin now.
    fn plugin_info(&self, cx: &mut Context<Self>) -> PluginInfo {
        let install_dir = game_data::install_dir(cx);
        let snapshot = crate::live::snapshot(cx);
        let blocked = if install_dir.is_none() {
            Some(t!(cx, "live-needs-game-folder"))
        } else if !crate::live::has_plugin() {
            Some(t!(cx, "live-needs-plugin-file"))
        } else {
            None
        };
        PluginInfo {
            page: cx.entity().downgrade(),
            state: self.plugin_state(install_dir.as_deref()),
            is_heard: snapshot.is_some(),
            is_older: snapshot
                .as_deref()
                .is_some_and(crate::live::is_plugin_older),
            blocked,
            problem: self.plugin_problem.clone(),
            file: install_dir.as_deref().map(crate::live::plugin_path),
        }
    }

    /// The Plugin button and its menu: where the plugin is, and adding, updating and removing
    /// it. On the page whatever the game is doing, so the plugin can be removed at any time.
    fn render_plugin_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let info = self.plugin_info(cx);
        Popover::new("plugin-menu")
            .anchor(gpui_kit::Anchor::TopRight)
            .trigger(
                crate::ui::button("plugin")
                    .small()
                    .outline()
                    .label(t!(cx, "live-plugin")),
            )
            .content(move |_, _, cx| plugin_panel(&info, cx))
    }

    /// The page's own settings, behind a button beside the Plugin menu: whether the map keeps
    /// north up, and what the page shows.
    fn render_settings_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = cx.entity().downgrade();
        settings_menu(LiveView::Page, cx)
            .open(self.is_settings_open)
            .on_open_change(move |is_open: &bool, _, cx| {
                let is_open = *is_open;
                let _ = page.update(cx, |page, cx| {
                    page.is_settings_open = is_open;
                    cx.notify();
                });
            })
    }

    /// The panels over the map, laid out as on Live, each where `view` shows it: the drive at
    /// the top left, `controls` and this session at the top right, the truck and the job along
    /// the foot. Also drawn in the map window, which shows the ones its own settings choose.
    pub fn render_panels(
        &mut self,
        view: LiveView,
        snapshot: &Snapshot,
        controls: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        // The cards' distance from the map's edges.
        let edge = px(16.);
        let is_shown = |part: Part, cx: &App| part.is_shown(view, cx);
        vec![
            // Top, leading: the drive.
            h_flex()
                .absolute()
                .top(edge)
                .left(edge)
                .gap_3()
                .items_start()
                .when(is_shown(Part::Speed, cx), |this| {
                    this.child(self.render_speed(snapshot, cx))
                })
                .when(is_shown(Part::Drive, cx), |this| {
                    this.child(self.render_fuel(snapshot, cx))
                })
                .into_any_element(),
            // Top, trailing: the buttons, and this session under them.
            v_flex()
                .absolute()
                .top(edge)
                .right(edge)
                .gap_3()
                .items_end()
                .children(controls)
                .when(is_shown(Part::Session, cx), |this| {
                    this.child(self.render_session(snapshot, cx))
                })
                .into_any_element(),
            // The foot: the truck, and the job across the width under it.
            v_flex()
                .absolute()
                .left(edge)
                .right(edge)
                .bottom(edge)
                .gap_3()
                .items_start()
                .when(is_shown(Part::Truck, cx), |this| {
                    this.child(self.render_truck(snapshot, cx))
                })
                .when(is_shown(Part::Job, cx), |this| {
                    this.children(
                        self.render_job(snapshot, cx)
                            .map(|job| div().w_full().child(job)),
                    )
                })
                .into_any_element(),
        ]
    }

    /// Zooms the map in or out a step (development scripts).
    pub fn zoom(&mut self, is_in: bool, cx: &mut Context<Self>) {
        self.map_view.update(cx, |map, cx| {
            if is_in {
                map.zoom_in(cx)
            } else {
                map.zoom_out(cx)
            }
        });
    }

    /// Opens the settings menu (the palette's Live settings).
    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.is_settings_open = true;
        cx.notify();
    }

    /// What the page shows until the game is heard: what Live is, and the way there.
    fn render_setup(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let muted = cx.theme().muted_foreground;
        let info = self.plugin_info(cx);
        let is_added = info.state == PluginState::Added;

        // One step of the way: its number (ticked once done), what to do, a note, an action.
        let step = |number: usize,
                    is_done: bool,
                    title: SharedString,
                    note: SharedString,
                    action: Option<AnyElement>,
                    cx: &App| {
            let theme = cx.theme();
            // No box of its own: the steps are rows of one list, with a line between each two.
            h_flex()
                .gap_4()
                .items_center()
                .py_1()
                .child(
                    div()
                        .size(rems(1.75))
                        .flex_shrink_0()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .font_semibold()
                        // Done: a tick in place of the number, not only another colour.
                        .child(if is_done {
                            "✓".to_string()
                        } else {
                            number.to_string()
                        }),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(div().font_medium().child(title))
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(note),
                        ),
                )
                .children(action)
        };
        let add = (!is_added).then(|| {
            crate::ui::button("add-plugin")
                .primary()
                .label(t!(cx, "live-plugin-add"))
                .tip(
                    info.blocked
                        .clone()
                        .unwrap_or_else(|| t!(cx, "live-plugin-add-tooltip")),
                )
                .disabled(info.blocked.is_some())
                .on_click(cx.listener(|this, _, _, cx| this.change_plugin(true, cx)))
                .into_any_element()
        });
        let plugin_note = match (is_added, &info.blocked) {
            (true, _) => t!(cx, "live-plugin-added"),
            (false, Some(reason)) => reason.clone(),
            (false, None) => t!(cx, "live-plugin-not-added"),
        };
        let fact = |title: SharedString, note: SharedString| {
            v_flex()
                .gap_1()
                .child(div().child(title))
                .child(div().text_sm().text_color(muted).child(note))
        };

        page_body().child(
            v_flex()
                .gap_6()
                .child(
                    h_flex()
                        .justify_between()
                        .items_start()
                        .gap_4()
                        .child(
                            v_flex()
                                .gap_2()
                                .max_w(rems(40.))
                                .child(h_flex().gap_3().items_center().child(
                                    div().text_2xl().font_semibold().child(t!(cx, "live-setup")),
                                ))
                                .child(
                                    div()
                                        .text_color(muted)
                                        .child(t!(cx, "live-setup-description")),
                                ),
                        )
                        .child(self.render_plugin_menu(cx)),
                )
                .child(
                    h_flex()
                        .gap_6()
                        .items_start()
                        .flex_wrap()
                        .child(
                            Divided::rows()
                                .flex_1()
                                .min_w(rems(24.))
                                .child(step(
                                    1,
                                    is_added,
                                    t!(cx, "live-plugin-add"),
                                    plugin_note,
                                    add,
                                    cx,
                                ))
                                .child(step(
                                    2,
                                    false,
                                    t!(cx, "live-step-start"),
                                    t!(cx, "live-step-start-note"),
                                    None,
                                    cx,
                                ))
                                .child(step(
                                    3,
                                    false,
                                    t!(cx, "live-step-drive"),
                                    t!(cx, "live-step-drive-note"),
                                    None,
                                    cx,
                                ))
                                .children(self.plugin_problem.clone().map(|problem| {
                                    div().text_sm().text_color(cx.theme().danger).child(problem)
                                })),
                        )
                        .child(
                            Section::new(t!(cx, "live-facts"))
                                .panel()
                                .w(rems(24.))
                                .child(fact(
                                    t!(cx, "live-fact-reads"),
                                    t!(cx, "live-fact-reads-note"),
                                ))
                                .child(fact(
                                    t!(cx, "live-fact-local"),
                                    t!(cx, "live-fact-local-note"),
                                ))
                                .child(fact(
                                    t!(cx, "live-fact-remove"),
                                    t!(cx, "live-fact-remove-note"),
                                )),
                        ),
                ),
        )
    }

    /// A speed as the game shows it: `79 km/h`, `49 mph`, as the number and its unit.
    fn speed(snapshot: &Snapshot, metres_a_second: f32, cx: &App) -> (SharedString, SharedString) {
        let (per, unit) = if crate::live::game_of(snapshot).uses_miles() {
            (MPH, t!(cx, "unit-mph"))
        } else {
            (KMH, t!(cx, "unit-kmh"))
        };
        (
            thousands((metres_a_second.abs() * per).round() as i64).into(),
            unit,
        )
    }

    /// The speed, big, against the limit as a road sign, with the gear and the cruise control.
    fn render_speed(
        &self,
        snapshot: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme().clone();
        let (speed, unit) = Self::speed(snapshot, snapshot.speed, cx);
        let has_limit = snapshot.speed_limit > 0.0;
        let is_over = has_limit && snapshot.speed.abs() > snapshot.speed_limit + OVER_THE_LIMIT_BY;
        let gear: SharedString = match snapshot.gear {
            0 => t!(cx, "live-gear-neutral"),
            gear if gear < 0 => t!(cx, "live-gear-reverse", gear = gear.unsigned_abs()),
            gear => gear.to_string().into(),
        };
        // A road sign is white with dark digits in either theme: the lighter of the theme's two
        // base colours behind, the darker for the number.
        let (sign, digits) = if theme.is_dark() {
            (theme.foreground, theme.background)
        } else {
            (theme.background, theme.foreground)
        };
        let small = |name: SharedString, value: SharedString| {
            h_flex()
                .gap_1p5()
                .items_baseline()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(name)
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(value),
                )
        };
        MapCard::new().child(
            h_flex()
                .gap_5()
                .items_center()
                .child(
                    v_flex()
                        .child(
                            h_flex()
                                .gap_1p5()
                                .items_baseline()
                                .child(
                                    div()
                                        .text_size(rems(2.5))
                                        .line_height(rems(2.5))
                                        .font_bold()
                                        .child(speed),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(unit),
                                ),
                        )
                        // Said in words, not only by the sign beside it.
                        .children(is_over.then(|| {
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(theme.danger)
                                .child(t!(cx, "live-over-limit"))
                        })),
                )
                .children(has_limit.then(|| {
                    let (limit, _) = Self::speed(snapshot, snapshot.speed_limit, cx);
                    div()
                        .size(rems(3.))
                        .flex_shrink_0()
                        .rounded_full()
                        .border_4()
                        .border_color(theme.danger)
                        .bg(sign)
                        .text_color(digits)
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_bold()
                        .child(limit)
                }))
                .child(
                    v_flex()
                        .gap_1()
                        .child(small(t!(cx, "live-gear"), gear))
                        .children((snapshot.cruise_control > 0.0).then(|| {
                            let (cruise, _) = Self::speed(snapshot, snapshot.cruise_control, cx);
                            small(t!(cx, "live-cruise"), cruise)
                        })),
                ),
        )
    }

    /// The tank as a bar with what's in it and how far it goes, the rest that's due, the clock.
    fn render_fuel(&self, snapshot: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let game = crate::live::game_of(snapshot);
        let muted = cx.theme().muted_foreground;
        let amount = if game.uses_miles() {
            t!(
                cx,
                "amount-with-unit",
                amount = thousands((snapshot.fuel * GALLONS_PER_LITRE).round() as i64),
                unit = t!(cx, "unit-gal")
            )
        } else {
            t!(
                cx,
                "amount-with-unit",
                amount = thousands(snapshot.fuel.round() as i64),
                unit = t!(cx, "unit-l")
            )
        };
        let range = units::distance(cx, game, snapshot.fuel_range_km.round() as i64);
        let full = if snapshot.fuel_capacity > 0.0 {
            snapshot.fuel / snapshot.fuel_capacity
        } else {
            0.0
        };
        let line = |name: SharedString, value: SharedString| {
            h_flex()
                .justify_between()
                .gap_3()
                .text_xs()
                .child(div().text_color(muted).child(name))
                .child(value)
        };
        MapCard::new()
            .w(rems(15.))
            .child(Meter::new(
                "fuel",
                t!(cx, "live-fuel"),
                t!(cx, "live-fuel-value", amount = amount, range = range),
                full,
            ))
            .children((snapshot.rest_stop_minutes > 0).then(|| {
                line(
                    t!(cx, "live-rest"),
                    labels::duration(cx, i64::from(snapshot.rest_stop_minutes)),
                )
            }))
            .child(line(
                t!(cx, "day-time"),
                labels::day_time(
                    cx,
                    i64::from(snapshot.game_minutes / DAY),
                    i64::from(snapshot.game_minutes % DAY),
                ),
            ))
    }

    /// The truck: what it is, how far it has gone, and its wear, a bar a part.
    fn render_truck(
        &self,
        snapshot: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let game = crate::live::game_of(snapshot);
        let name = format!("{} {}", snapshot.truck_brand, snapshot.truck_name);
        let title: SharedString = if name.trim().is_empty() {
            t!(cx, "live-vehicle")
        } else {
            name.trim().to_string().into()
        };
        let part = |id: &'static str, name: SharedString, wear: f32, cx: &App| {
            Meter::new(id, name, percent(cx, wear), wear).on_one_line()
        };
        MapCard::new()
            .w(rems(16.))
            .child(
                h_flex()
                    .justify_between()
                    .gap_3()
                    .child(div().font_semibold().child(title))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(units::distance(
                                cx,
                                game,
                                snapshot.odometer_km.round() as i64,
                            )),
                    ),
            )
            .child(part(
                "wear-engine",
                t!(cx, "part-engine"),
                snapshot.wear_engine,
                cx,
            ))
            .child(part(
                "wear-transmission",
                t!(cx, "part-transmission"),
                snapshot.wear_transmission,
                cx,
            ))
            .child(part(
                "wear-cabin",
                t!(cx, "part-cabin"),
                snapshot.wear_cabin,
                cx,
            ))
            .child(part(
                "wear-chassis",
                t!(cx, "part-chassis"),
                snapshot.wear_chassis,
                cx,
            ))
            .child(part(
                "wear-wheels",
                t!(cx, "part-wheels"),
                snapshot.wear_wheels,
                cx,
            ))
    }

    /// This session: what was driven, earned and paid since the game started, and the newest of
    /// what happened.
    fn render_session(
        &self,
        snapshot: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let game = crate::live::game_of(snapshot);
        let theme = cx.theme().clone();
        let figure = |name: SharedString, value: SharedString| {
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(name),
                )
                .child(div().text_lg().font_semibold().child(value))
        };
        let tally = if crate::live::is_plugin_older(snapshot) {
            // The first plugin didn't count: say how to get the numbers, don't show zeros.
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(t!(cx, "live-session-needs-update"))
                .into_any_element()
        } else {
            div()
                .grid()
                .grid_cols(2)
                .gap_3()
                .child(figure(
                    t!(cx, "live-session-driven"),
                    units::distance(cx, game, snapshot.session_km.round() as i64),
                ))
                .child(figure(
                    t!(cx, "live-session-earned"),
                    money(game, snapshot.session_earned),
                ))
                .child(figure(
                    t!(cx, "live-session-xp"),
                    thousands(snapshot.session_xp).into(),
                ))
                .child(figure(
                    t!(cx, "live-session-costs"),
                    money(
                        game,
                        snapshot
                            .session_fines
                            .saturating_add(snapshot.session_travel_costs),
                    ),
                ))
                .into_any_element()
        };
        let events: Vec<AnyElement> = snapshot
            .events
            .iter()
            .rev()
            .take(SHOWN_EVENTS)
            .map(|timed| {
                let when = format!(
                    "{:02}:{:02}",
                    timed.game_minutes % DAY / 60,
                    timed.game_minutes % 60
                );
                let what = match &timed.event {
                    Event::Delivered {
                        revenue, earned_xp, ..
                    } => t!(
                        cx,
                        "live-event-delivered",
                        amount = money(game, *revenue),
                        xp = thousands(*earned_xp)
                    ),
                    Event::Cancelled { penalty } => {
                        t!(cx, "live-event-cancelled", amount = money(game, *penalty))
                    }
                    Event::Fined { amount, .. } => {
                        t!(cx, "live-event-fined", amount = money(game, *amount))
                    }
                    Event::Toll { amount } => {
                        t!(cx, "live-event-toll", amount = money(game, *amount))
                    }
                    Event::Ferry { from, to, amount } => t!(
                        cx,
                        "live-event-ferry",
                        from = from.as_str(),
                        to = to.as_str(),
                        amount = money(game, *amount)
                    ),
                    Event::Train { from, to, amount } => t!(
                        cx,
                        "live-event-train",
                        from = from.as_str(),
                        to = to.as_str(),
                        amount = money(game, *amount)
                    ),
                };
                h_flex()
                    .justify_between()
                    .items_start()
                    .gap_3()
                    .text_xs()
                    .child(div().min_w_0().child(what))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(theme.muted_foreground)
                            .child(when),
                    )
                    .into_any_element()
            })
            .collect();
        MapCard::new()
            .w(rems(18.))
            .gap_3()
            .child(div().font_semibold().child(t!(cx, "live-session")))
            .child(tally)
            .child(
                v_flex()
                    .gap_2()
                    .pt_3()
                    .border_t_1()
                    .border_color(theme.border)
                    .children(if events.is_empty() {
                        vec![
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!(cx, "live-events-none"))
                                .into_any_element(),
                        ]
                    } else {
                        events
                    }),
            )
    }

    /// The job along the foot of the map: the cargo, the way from where it was loaded to where
    /// it goes as a bar, and what's left. A coach service, from the newest save, in its place;
    /// nothing without either.
    fn render_job(&self, snapshot: &Snapshot, cx: &mut Context<Self>) -> Option<AnyElement> {
        let game = crate::live::game_of(snapshot);
        let muted = cx.theme().muted_foreground;
        let primary = cx.theme().primary;
        let figure = |name: SharedString, value: SharedString| {
            v_flex()
                .flex_shrink_0()
                .gap_0p5()
                .child(div().text_xs().text_color(muted).child(name))
                .child(div().font_semibold().child(value))
        };
        let left_km = (snapshot.navigation_metres / 1000.0).round() as i64;
        // The way as a bar: from one place to the other, as far along as the distance says.
        let way = |from: SharedString, to: SharedString, planned_km: i64| {
            let done = if planned_km > 0 {
                (1.0 - left_km as f32 / planned_km as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1p5()
                .child(
                    h_flex()
                        .justify_between()
                        .gap_4()
                        .text_sm()
                        .child(div().min_w_0().child(from))
                        .child(div().min_w_0().text_right().child(to)),
                )
                .child(
                    Progress::new("job-way")
                        .value(done * 100.0)
                        .color(primary)
                        .accessibility_label(t!(cx, "live-job-distance-left")),
                )
        };
        let due = |deadline: i64, cx: &App| {
            let left = deadline - i64::from(snapshot.game_minutes);
            if left >= 0 {
                labels::duration(cx, left)
            } else {
                t!(cx, "live-job-late")
            }
        };
        let left = figure(
            t!(cx, "live-job-distance-left"),
            units::distance(cx, game, left_km),
        );

        if let Some(job) = &snapshot.job {
            let place = |company: &str, city: &str| -> SharedString {
                if company.is_empty() {
                    city.to_string().into()
                } else {
                    t!(cx, "job-place", company = company, city = city)
                }
            };
            let cargo: SharedString = if job.cargo_mass_kg > 0.0 {
                t!(
                    cx,
                    "live-job-cargo",
                    cargo = job.cargo.as_str(),
                    weight = units::weight(cx, game, f64::from(job.cargo_mass_kg))
                )
            } else {
                job.cargo.clone().into()
            };
            return Some(
                MapCard::new()
                    .child(
                        h_flex()
                            .gap_6()
                            .items_center()
                            .child(figure(t!(cx, "column-cargo"), cargo))
                            .child(way(
                                place(&job.source_company, &job.source_city),
                                place(&job.destination_company, &job.destination_city),
                                i64::from(job.planned_distance_km),
                            ))
                            .child(left)
                            .child(figure(
                                t!(cx, "live-job-time-left"),
                                due(i64::from(job.delivery_minutes), cx),
                            ))
                            .child(figure(
                                t!(cx, "day-cargo-damage"),
                                percent(cx, snapshot.cargo_damage),
                            ))
                            .child(figure(
                                t!(cx, "live-job-pays"),
                                money(game, i64::try_from(job.income).unwrap_or(i64::MAX)),
                            )),
                    )
                    .into_any_element(),
            );
        }

        let coach = self.coach.as_ref()?;
        // A city's stop by the city's name; the others are at viewpoints.
        let stop = |stop: &str| -> SharedString {
            match save::CurrentCoachService::stop_city(stop) {
                Some(city) => game_data::city_name(cx, city).into(),
                None => t!(cx, "gallery-viewpoint"),
            }
        };
        Some(
            MapCard::new()
                .child(
                    h_flex()
                        .gap_6()
                        .items_center()
                        .child(figure(
                            t!(cx, "live-coach"),
                            t!(
                                cx,
                                "live-coach-stage-value",
                                stage = coach.stage,
                                stages = coach.stages
                            ),
                        ))
                        .child(way(
                            stop(&coach.from_stop),
                            stop(&coach.to_stop),
                            coach.planned_distance_km,
                        ))
                        .child(left)
                        .children(
                            coach.planned_arrival.map(|arrival| {
                                figure(t!(cx, "live-job-time-left"), due(arrival, cx))
                            }),
                        )
                        .child(figure(
                            t!(cx, "column-passengers"),
                            thousands(coach.passengers as i64).into(),
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(t!(cx, "live-coach-note")),
                )
                .into_any_element(),
        )
    }

    /// The buttons over the map's corner: the game's state, zooming, following, the plugin.
    fn render_controls(
        &self,
        snapshot: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        MapCard::new().px_3().py_2().child(
            h_flex()
                .gap_3()
                .items_center()
                // In a menu the game sends nothing: the numbers are from when driving stopped.
                .children(
                    snapshot
                        .is_paused
                        .then(|| Tag::secondary().small().child(t!(cx, "live-state-paused"))),
                )
                .child(map_controls(&self.map_view, snapshot.has_position, cx))
                .child(
                    crate::ui::button("open-map-window")
                        .small()
                        .outline()
                        .icon(Icon::new(IconName::PictureInPicture2))
                        .tip(t!(cx, "live-map-window-open"))
                        .accessibility_label(t!(cx, "live-map-window-open"))
                        .on_click(cx.listener(|this, _, _, cx| this.open_map_window(cx))),
                )
                .child(self.render_settings_menu(cx))
                .child(self.render_plugin_menu(cx)),
        )
    }
}

/// What a switch in the settings menu does when flipped, with the new value.
type SwitchChange = Box<dyn Fn(bool, &mut App)>;

/// Live's settings menu, for its page or its map window: the button and what it opens.
pub fn settings_menu(view: LiveView, cx: &App) -> Popover {
    let (id, label) = match view {
        LiveView::Page => ("live-settings-menu", t!(cx, "live-settings")),
        LiveView::Window => (
            "map-window-settings-menu",
            t!(cx, "live-map-window-settings"),
        ),
    };
    Popover::new(id)
        .anchor(gpui_kit::Anchor::TopRight)
        .trigger(
            crate::ui::button("live-settings")
                .small()
                .outline()
                .icon(Icon::new(IconName::Settings))
                .tip(label.clone())
                .accessibility_label(label),
        )
        .content(move |_, _, cx| settings_panel(view, cx))
}

/// The settings menu, kept between sessions: North up, and a box for each panel and each thing
/// on the map, to show or hide it (on Live, or in its map window, as `view` says).
fn settings_panel(view: LiveView, cx: &App) -> impl IntoElement + use<> {
    let muted = cx.theme().muted_foreground;
    let keeps_north_up = view.keeps_north_up(cx);
    // A switch with a note under it.
    let switch = |id: &'static str,
                  label: SharedString,
                  note: SharedString,
                  is_on: bool,
                  change: SwitchChange| {
        v_flex()
            .gap_1()
            .child(
                Switch::new(id)
                    .label(label)
                    .checked(is_on)
                    .on_change(move |checked: &bool, _, cx| change(*checked, cx)),
            )
            .child(div().text_xs().text_color(muted).child(note))
    };
    // A box for each part, two to a row.
    let boxes = |parts: &[Part], cx: &App| {
        div()
            .grid()
            .grid_cols(2)
            .gap_x_4()
            .gap_y_2()
            .children(parts.iter().map(|&part| {
                Checkbox::new(SharedString::from(format!("live-show-{}", part.name())))
                    .label(part.label(cx))
                    .checked(part.is_shown(view, cx))
                    .on_change(move |checked: &bool, _, cx| view.set_shown(part, *checked, cx))
            }))
    };
    let heading = |text: SharedString| div().text_xs().font_medium().text_color(muted).child(text);
    let panels = boxes(&Part::PANELS, cx);
    let on_the_map = boxes(&Part::MAP, cx);
    v_flex()
        .w(rems(26.))
        .gap_4()
        .child(div().font_semibold().child(match view {
            LiveView::Page => t!(cx, "live-settings"),
            LiveView::Window => t!(cx, "live-map-window-settings"),
        }))
        .child(switch(
            "live-north-up",
            t!(cx, "live-north-up"),
            t!(cx, "live-north-up-note"),
            keeps_north_up,
            Box::new(move |checked, cx| view.set_north_up(checked, cx)),
        ))
        .child(switch(
            "live-hide-undrivable",
            t!(cx, "map-view-hide-undrivable"),
            t!(cx, "live-hide-undrivable-note"),
            crate::settings::get(cx).map_hides_undrivable,
            Box::new(|checked, cx| {
                crate::settings::update(cx, |settings| settings.map_hides_undrivable = checked);
                // Every map draws its roads again (World map's legend has the same filter).
                cx.refresh_windows();
            }),
        ))
        .child(
            v_flex()
                .gap_2()
                .child(heading(t!(cx, "live-settings-panels")))
                .child(panels),
        )
        .child(
            v_flex()
                .gap_2()
                .child(heading(t!(cx, "live-settings-map")))
                .child(on_the_map),
        )
}

/// The Plugin menu's content: where the plugin is, its file, and what can be done with it.
fn plugin_panel(info: &PluginInfo, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let state = match (info.state, info.is_heard) {
        (PluginState::Added, true) => t!(cx, "live-plugin-state-in-use"),
        (PluginState::Added, false) => t!(cx, "live-plugin-added"),
        (PluginState::RemovedButInUse, _) => t!(cx, "live-plugin-state-removed-in-use"),
        // Heard without its file: removed since, and the game hasn't closed yet.
        (PluginState::NotAdded, true) => t!(cx, "live-plugin-state-removed-in-use"),
        (PluginState::NotAdded, false) => t!(cx, "live-plugin-not-added"),
    };
    let change = |is_adding: bool| {
        let page = info.page.clone();
        move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut App| {
            let _ = page.update(cx, |page, cx| page.change_plugin(is_adding, cx));
        }
    };
    let is_added = info.state == PluginState::Added;
    let folder = info
        .file
        .as_ref()
        .and_then(|file| file.parent().map(std::path::Path::to_path_buf));
    v_flex()
        .w(rems(22.))
        .gap_3()
        .child(
            v_flex()
                .gap_1()
                .child(div().font_semibold().child(t!(cx, "live-plugin-title")))
                .child(div().text_sm().text_color(muted).child(state)),
        )
        .children(info.file.as_ref().map(|file| {
            div()
                .text_xs()
                .text_color(muted)
                .child(crate::ui::path_text(Some(file.as_path()), cx))
        }))
        // A newer plugin comes with this editor than the one the game has.
        .children(
            (info.is_older && is_added).then(|| div().text_sm().child(t!(cx, "live-plugin-older"))),
        )
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .children(folder.filter(|folder| folder.is_dir()).map(|folder| {
                    crate::ui::button("open-plugin-folder")
                        .small()
                        .outline()
                        .label(t!(cx, "live-plugin-open-folder"))
                        .on_click(move |_, _, cx| cx.reveal_path(&folder))
                }))
                .children((info.is_older && is_added).then(|| {
                    crate::ui::button("update-plugin")
                        .small()
                        .primary()
                        .label(t!(cx, "live-plugin-update"))
                        .disabled(info.blocked.is_some())
                        .on_click(change(true))
                }))
                .children(is_added.then(|| {
                    crate::ui::button("remove-plugin")
                        .small()
                        .danger()
                        .outline()
                        .label(t!(cx, "live-plugin-remove"))
                        .on_click(change(false))
                }))
                .children((!is_added).then(|| {
                    crate::ui::button("add-plugin-menu")
                        .small()
                        .primary()
                        .label(t!(cx, "live-plugin-add"))
                        .disabled(info.blocked.is_some())
                        .on_click(change(true))
                })),
        )
        .children(
            info.blocked
                .clone()
                .filter(|_| !is_added)
                .map(|reason| div().text_xs().text_color(muted).child(reason)),
        )
        .children(
            info.problem
                .clone()
                .map(|problem| div().text_xs().text_color(theme.danger).child(problem)),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t!(cx, "live-plugin-in-use-note")),
        )
}

/// The profile's save written last: its `game.sii` and when it was written.
fn newest_save(
    profile_dir: &std::path::Path,
) -> Option<(std::path::PathBuf, std::time::SystemTime)> {
    std::fs::read_dir(profile_dir.join("save"))
        .ok()?
        .flatten()
        .filter_map(|slot| {
            let file = slot.path().join("game.sii");
            let written = std::fs::metadata(&file).ok()?.modified().ok()?;
            Some((file, written))
        })
        .max_by_key(|(_, written)| *written)
}

/// An amount in the game's currency.
fn money(game: save::Game, amount: i64) -> SharedString {
    format!("{} {}", game.currency_symbol(), thousands(amount)).into()
}

/// A share (wear, damage) from 0 to 1, as a percentage with one decimal.
fn percent(cx: &gpui_kit::App, share: f32) -> SharedString {
    t!(
        cx,
        "live-percent",
        percent = decimal(f64::from(share) * 100.0, 1)
    )
}

impl Render for LivePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(snapshot) = crate::live::snapshot(cx) else {
            return self.render_setup(cx).into_any_element();
        };
        // The other game is the one running: its numbers are right, but the map is this save's
        // game's, so the map shows no position. Said on the page, with what to do.
        let running = crate::live::game_of(&snapshot);
        let open = self.session.read(cx).game();
        let other_game = (running != open).then(|| {
            MapCard::new()
                .max_w(rems(26.))
                .child(div().text_sm().child(t!(
                    cx,
                    "live-other-game",
                    running = running.name(),
                    open = open.name()
                )))
        });
        let controls = self.render_controls(&snapshot, cx).into_any_element();
        let panels = self.render_panels(LiveView::Page, &snapshot, Some(controls), cx);
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(div().absolute().inset_0().child(self.map_view.clone()))
            .children(other_game.map(|notice| {
                // Under the drive's cards, where the eye already is.
                div().absolute().top(px(140.)).left(px(16.)).child(notice)
            }))
            .children(panels)
            .into_any_element()
    }
}

#[cfg(test)]
mod part_tests {
    use super::*;

    #[gpui_kit::test]
    fn the_map_window_has_settings_of_its_own(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            // The window starts with the map alone; Live with its panels.
            assert!(!Part::Speed.is_shown(LiveView::Window, cx));
            assert!(Part::Speed.is_shown(LiveView::Page, cx));
            // The speed shown in the window, and north up turned off there: Live as it was.
            LiveView::Window.set_shown(Part::Speed, true, cx);
            LiveView::Window.set_north_up(false, cx);
            assert!(Part::Speed.is_shown(LiveView::Window, cx));
            assert!(!LiveView::Window.keeps_north_up(cx));
            assert!(LiveView::Page.keeps_north_up(cx));
            // The speed hidden on Live: the window keeps it.
            LiveView::Page.set_shown(Part::Speed, false, cx);
            assert!(!Part::Speed.is_shown(LiveView::Page, cx));
            assert!(Part::Speed.is_shown(LiveView::Window, cx));
        });
    }

    #[test]
    fn every_part_is_listed_once_with_a_name_of_its_own() {
        let parts: Vec<Part> = Part::PANELS.into_iter().chain(Part::MAP).collect();
        let names: std::collections::HashSet<&str> = parts.iter().map(|part| part.name()).collect();
        assert_eq!(names.len(), parts.len());
        // The panels are the page's; everything else is one of the map's layers.
        assert!(Part::PANELS.iter().all(|part| part.layer().is_none()));
        assert!(Part::MAP.iter().all(|part| part.layer().is_some()));
    }
}
