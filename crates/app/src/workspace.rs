//! The window: the start screen until a save is open, then the sidebar on the leading edge, the open
//! page beside it, and the page's header with what's changed and the Save button.

use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, StyledExt as _,
    WindowExt as _,
    alert::Alert,
    button::ButtonVariants as _,
    command::CommandState,
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    notification::{Notification, NotificationType},
    scroll::ScrollableElement as _,
    sidebar::{Sidebar, SidebarGroup, SidebarHeader, SidebarMenu, SidebarMenuItem},
    spinner::Spinner,
    tag::Tag,
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Global, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, WeakEntity, Window, div, prelude::FluentBuilder as _, px, rems,
};
use save::{Profile, Slot};

use crate::APP_NAME;
use crate::game_data;
use crate::i18n::t;
use crate::labels;
use crate::pages::wrapped::{NextSlide, PreviousSlide};
use crate::pages::{
    Page,
    all_data::AllDataPage,
    cities::CitiesPage,
    drivers::DriversPage,
    fleet::FleetPage,
    garages::GaragesPage,
    jobs::JobsPage,
    open_save::{OpenSavePage, OpenSlot},
    overview::OverviewPage,
    settings::SettingsPage,
};
use crate::palette::{self, OpenPalette, PaletteCommand};
use crate::quick_start;
use crate::session::Session;
use crate::theme;
use crate::ui::PageHeader;
use crate::ui::Tip as _;
use save::VehicleKind;

gpui_kit::actions!(
    workspace,
    [
        Undo,
        Redo,
        /// Ctrl+S: review the changes and save, as the Save… button does.
        SaveChanges,
        /// Enter on a table row: open its detail panel.
        OpenDetails,
        /// Ctrl+,: the editor's own settings (as in most apps), at the sidebar's foot.
        OpenSettings,
    ]
);

/// The sidebar's width, and the save's card in it (the width less the sidebar's padding).
const SIDEBAR_WIDTH: f32 = 232.;
const SAVE_CARD_WIDTH: f32 = 207.;

/// The key context of the open save's window content.
pub const KEY_CONTEXT: &str = "Workspace";

/// The workspace, for app-wide shortcuts. Undo and Redo work wherever focus is, a detail panel or
/// a dialog included: those are drawn above the workspace, not inside it, so a handler on the
/// workspace would never hear them. (A focused text field's own Undo still wins: its binding is
/// more specific.)
/// Its window too, for shortcuts that open a dialog.
struct ActiveWorkspace(WeakEntity<Workspace>, gpui_kit::AnyWindowHandle);

impl Global for ActiveWorkspace {}

/// Registers the app-wide handlers for Undo and Redo.
pub fn init(cx: &mut App) {
    cx.on_action(|_: &Undo, cx| step_history(cx, true));
    cx.on_action(|_: &Redo, cx| step_history(cx, false));
    // App-wide, like Undo, so it works with a detail panel open too (the panel isn't inside
    // the workspace's element, so an action handler there wouldn't hear it).
    cx.on_action(|_: &SaveChanges, cx| {
        let Some((workspace, window)) = cx
            .try_global::<ActiveWorkspace>()
            .and_then(|active| Some((active.0.upgrade()?, active.1)))
        else {
            return;
        };
        // Just after: the key is being handled inside the window, which is busy until then.
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                workspace.update(cx, |this, cx| this.save_from_shortcut(window, cx));
            });
        });
    });
}

/// Whether the start screen is what's shown: no save open, or opening. Only then does it choose
/// the current game (an open save's game is its own).
pub fn shows_start_screen(cx: &App) -> bool {
    cx.try_global::<ActiveWorkspace>()
        .and_then(|active| active.0.upgrade())
        .is_none_or(|workspace| {
            let workspace = workspace.read(cx);
            workspace.opened.is_none() && workspace.opening.is_none()
        })
}

/// Opens World map and moves it to a city or a point (Show on map, from a city's, viewpoint's or
/// photo trophy's panel, on whichever page it was opened).
pub fn show_on_world_map(spot: crate::pages::world_map::MapSpot, cx: &mut App) {
    let Some(workspace) = cx
        .try_global::<ActiveWorkspace>()
        .and_then(|active| active.0.upgrade())
    else {
        return;
    };
    // Just after: a click inside a panel is being handled, with the window busy until then.
    cx.defer(move |cx| {
        workspace.update(cx, |this, cx| {
            this.page = Page::WorldMap;
            if let Some(opened) = &this.opened {
                opened.world_map.update(cx, |page, cx| page.show(spot, cx));
            }
            cx.notify();
        });
    });
}

fn step_history(cx: &mut App, is_undo: bool) {
    let session = cx
        .try_global::<ActiveWorkspace>()
        .and_then(|active| active.0.upgrade())
        .and_then(|workspace| {
            workspace
                .read(cx)
                .opened
                .as_ref()
                .map(|opened| opened.session.clone())
        });
    let Some(session) = session else {
        return;
    };
    // Not while saving: the save is being written from the changes as they were.
    if session.read(cx).is_saving() {
        return;
    }
    session.update(cx, |session, cx| {
        if is_undo {
            session.undo(cx)
        } else {
            session.redo(cx)
        }
    });
}

pub struct Workspace {
    page: Page,
    /// Looks for saves again when the window comes back to the front, so a save just made in
    /// the game shows on the start screen.
    _activation: Subscription,
    /// The window title last set, so it's only set again when it changes.
    window_title: String,
    focus_handle: FocusHandle,
    palette: Entity<CommandState>,
    open_save: Entity<OpenSavePage>,
    opened: Option<Opened>,
    /// The save being opened, while it loads.
    opening: Option<SharedString>,
    /// A save that's loaded, waiting for the game's data (names, levels) so its pages don't show
    /// fallbacks first and then change.
    waiting: Option<Session>,
    /// What the sidebar's Live entry last said the game is doing (heard, paused), so the sidebar
    /// is drawn again only when that changes, not ten times a second while driving.
    live_state: (bool, bool),
    _subscriptions: Vec<Subscription>,
}

/// What the game is doing, as the sidebar's Live entry says it: whether it's heard, and whether
/// it's paused.
fn live_state(cx: &App) -> (bool, bool) {
    match crate::live::snapshot(cx) {
        Some(snapshot) => (true, snapshot.is_paused),
        None => (false, false),
    }
}

/// An open save and the pages showing it.
struct Opened {
    session: Entity<Session>,
    overview: Entity<OverviewPage>,
    statistics: Entity<crate::pages::statistics::StatisticsPage>,
    wrapped: Entity<crate::pages::wrapped::WrappedPage>,
    coach_career: Entity<crate::pages::coach_career::CoachCareerPage>,
    fleet: Entity<FleetPage>,
    garages: Entity<GaragesPage>,
    drivers: Entity<DriversPage>,
    all_data: Entity<AllDataPage>,
    cities: Entity<CitiesPage>,
    world_map: Entity<crate::pages::world_map::WorldMapPage>,
    gallery: Entity<crate::pages::gallery::GalleryView>,
    live: Entity<crate::pages::live::LivePage>,
    jobs: Entity<JobsPage>,
    game_settings: Entity<crate::pages::game_settings::GameSettingsPage>,
    settings: Entity<SettingsPage>,
    _observe: Subscription,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let open_save = cx.new(OpenSavePage::new);
        let subscription = cx.subscribe_in(
            &open_save,
            window,
            |this, _, event: &OpenSlot, window, cx| {
                this.open(event.profile.clone(), event.slot.clone(), window, cx);
            },
        );
        // A separate line: `set_global` borrows `cx` mutably, `entity` immutably.
        let this = cx.entity().downgrade();
        cx.set_global(ActiveWorkspace(this, window.window_handle()));
        let focus_handle = cx.focus_handle();
        // Keyboard shortcuts (Ctrl+K) reach the workspace when nothing inside it has focus yet.
        focus_handle.focus(window, cx);
        let language_changed =
            cx.observe_global_in::<crate::i18n::Strings>(window, |this, window, cx| {
                if let Some(session) = this.opened.as_ref().map(|opened| opened.session.clone()) {
                    this.build_pages(session, window, cx);
                }
            });
        let game_data_loaded = game_data::observe_in(window, cx, |this, window, cx| {
            if !game_data::is_loading(cx)
                && let Some(session) = this.waiting.take()
            {
                this.opening = None;
                this.show(session, window, cx);
            }
            this.sync_game_cities(cx);
        });
        // The map's places come after the rest: then only cities on the map count.
        let map_read =
            game_data::observe_map_in(window, cx, |this, _, cx| this.sync_game_cities(cx));
        // Closing the window with unsaved changes asks first, like closing the save does.
        let guard = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            guard
                .update(cx, |this, cx| this.may_close_window(window, cx))
                .unwrap_or(true)
        });
        let _activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() && this.opened.is_none() && this.opening.is_none() {
                this.open_save.update(cx, |page, cx| page.refresh(cx));
            }
        });
        let mut workspace = Self {
            _activation,
            window_title: String::new(),
            page: dev_start_page().unwrap_or(Page::Overview),
            focus_handle,
            palette: cx.new(|cx| CommandState::new(window, cx)),
            open_save,
            opened: None,
            opening: None,
            waiting: None,
            live_state: live_state(cx),
            _subscriptions: vec![
                subscription,
                language_changed,
                game_data_loaded,
                map_read,
                crate::live::observe_with(cx, |this, cx| {
                    let now = live_state(cx);
                    if this.live_state != now {
                        this.live_state = now;
                        cx.notify();
                    }
                }),
            ],
        };
        if let Some((profile, slot)) = dev_start_slot() {
            workspace.open(profile, slot, window, cx);
        }
        crate::dev_script::start(window, cx);
        workspace
    }

    /// Loads a slot in the background, then shows it.
    pub(crate) fn open(
        &mut self,
        profile: Profile,
        slot: Slot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.opening.is_some() {
            return;
        }
        let name = labels::slot_name(cx, &slot);
        self.opening = Some(name.clone());
        // The save's game's data, read while the save is (the save waits for it, see below).
        game_data::set_game(cx, profile.game);
        // The start screen opens on this game from now on.
        if crate::settings::get(cx).last_game != Some(profile.game) {
            let game = profile.game;
            crate::settings::update(cx, |settings| settings.last_game = Some(game));
        }
        cx.notify();

        let dir = slot.dir.clone();
        cx.spawn_in(window, async move |this, cx| {
            let loaded = cx.background_spawn(async move { save::load(&dir) }).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.opening = None;
                let session = loaded.and_then(|loaded| Session::open(profile, slot, loaded));
                match session {
                    // Still reading the game's data: keep showing "Opening…" until it's there.
                    Ok(session) if game_data::is_loading(cx) => {
                        this.opening = Some(name.clone());
                        this.waiting = Some(session);
                    }
                    Ok(session) => this.show(session, window, cx),
                    Err(error) => window.push_notification(
                        crate::report::error_notification(
                            t!(cx, "open-failed", name = &name),
                            &error,
                            "Couldn't open a save",
                        ),
                        cx,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn show(&mut self, session: Session, window: &mut Window, cx: &mut Context<Self>) {
        let session = cx.new(|_| session);
        self.build_pages(session, window, cx);
        self.sync_game_cities(cx);
    }

    /// Gives the open save the game's cities, as the game counts them, and its viewpoints: those of the base game and
    /// the map DLCs it was made with (every DLC's files ship with the game, owned or not), with a
    /// company or a garage in the save (ferry ports and villages without either aren't counted),
    /// and, once the map is read, with an area on it (a few definitions are border posts and
    /// ports). Towns without a garage aren't in the save until visited; this is how the editor
    /// knows them.
    fn sync_game_cities(&self, cx: &mut Context<Self>) {
        let (Some(opened), Some(all)) = (&self.opened, game_data::cities(cx)) else {
            return;
        };
        let on_map: Option<std::collections::BTreeSet<String>> =
            game_data::map_places(cx).map(|places| {
                places
                    .iter()
                    .filter(|place| place.kind == gamedata::MapPlaceKind::CityArea)
                    .map(|place| place.city.clone())
                    .collect()
            });
        opened.session.update(cx, |session, cx| {
            let with_business = save::cities_with_business(&session.preview());
            let cities: Vec<String> = all
                .into_iter()
                .filter(|(token, dlc)| {
                    session.has_dlc(dlc.as_deref())
                        && with_business.contains(token)
                        && on_map.as_ref().is_none_or(|on_map| on_map.contains(token))
                })
                .map(|(token, _)| token)
                .collect();
            session.set_game_cities(cities, cx);
        });
        // And its viewpoints: those of the map DLCs the save was made with.
        if let Some(album) = game_data::photo_album(cx) {
            opened.session.update(cx, |session, cx| {
                let viewpoints: Vec<u64> = album
                    .viewpoints
                    .iter()
                    .filter(|item| session.has_dlc(item.dlc.as_deref()))
                    .flat_map(|item| item.map_items.iter().copied())
                    .collect();
                session.set_game_viewpoints(viewpoints, cx);
            });
        }
    }

    /// Makes the pages for an open save. Also after a language change: pages make some of their
    /// text when they're built (table headings, field hints), so they're built again. The session,
    /// with every pending change and the Undo history, stays.
    fn build_pages(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let overview = cx.new(|cx| OverviewPage::new(session.clone(), window, cx));
        let statistics =
            cx.new(|cx| crate::pages::statistics::StatisticsPage::new(session.clone(), window, cx));
        let wrapped =
            cx.new(|cx| crate::pages::wrapped::WrappedPage::new(session.clone(), window, cx));
        let coach_career = cx.new(|cx| {
            crate::pages::coach_career::CoachCareerPage::new(session.clone(), window, cx)
        });
        let fleet = cx.new(|cx| FleetPage::new(session.clone(), window, cx));
        let garages = cx.new(|cx| GaragesPage::new(session.clone(), window, cx));
        let drivers = cx.new(|cx| DriversPage::new(session.clone(), window, cx));
        let all_data = cx.new(|cx| AllDataPage::new(session.clone(), window, cx));
        let cities = cx.new(|cx| CitiesPage::new(session.clone(), window, cx));
        let world_map =
            cx.new(|cx| crate::pages::world_map::WorldMapPage::new(session.clone(), window, cx));
        let gallery =
            cx.new(|cx| crate::pages::gallery::GalleryView::new(session.clone(), window, cx));
        let live = cx.new(|cx| crate::pages::live::LivePage::new(session.clone(), cx));
        let jobs = cx.new(|cx| JobsPage::new(session.clone(), window, cx));
        let game_settings =
            cx.new(|cx| crate::pages::game_settings::GameSettingsPage::new(window, cx));
        let settings = cx.new(|cx| SettingsPage::new(window, cx));
        let _observe = cx.observe(&session, |_, _, cx| cx.notify());
        self.opened = Some(Opened {
            session,
            overview,
            statistics,
            wrapped,
            coach_career,
            fleet,
            garages,
            drivers,
            all_data,
            cities,
            world_map,
            gallery,
            live,
            jobs,
            game_settings,
            settings,
            _observe,
        });
        cx.notify();
    }

    /// The open save's session, if a save is open.
    #[cfg(test)]
    pub(crate) fn session(&self) -> Option<Entity<Session>> {
        self.opened.as_ref().map(|opened| opened.session.clone())
    }

    #[cfg(test)]
    pub(crate) fn all_data(&self) -> Option<Entity<AllDataPage>> {
        self.opened.as_ref().map(|opened| opened.all_data.clone())
    }

    /// Goes to a page.
    /// For `TSE_SCRIPT`'s `pick` step: ticks the first rows of the page shown, where its rows
    /// are picked through the shared table (Cities, Gallery).
    pub(crate) fn dev_pick(&mut self, count: usize, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            return;
        };
        match self.page {
            Page::Cities => opened
                .cities
                .update(cx, |page, cx| page.pick_first(count, cx)),
            Page::Gallery => opened
                .gallery
                .update(cx, |page, cx| page.pick_first(count, cx)),
            Page::Garages => opened
                .garages
                .update(cx, |page, cx| page.pick_first(count, cx)),
            Page::Fleet => opened
                .fleet
                .update(cx, |page, cx| page.pick_first(count, cx)),
            page => eprintln!("TSE_SCRIPT: `pick` doesn't know the {} page", page.slug()),
        }
    }

    /// Opens Save over another…'s list of saves (`TSE_SCRIPT`'s `save-over`), closing the save
    /// dialog if it's open, as the button does.
    pub(crate) fn dev_save_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(opened) = &self.opened {
            window.close_dialog(cx);
            choose_slot_to_save_over(opened.session.clone(), window, cx);
        }
    }

    /// Shows Settings and takes a folder for backups there (`TSE_SCRIPT`'s `backups-folder`).
    pub(crate) fn dev_backups_folder(
        &mut self,
        dir: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page = Page::Settings;
        if let Some(opened) = &self.opened {
            opened
                .settings
                .update(cx, |page, cx| page.take_backups_folder(dir, window, cx));
        }
        cx.notify();
    }

    pub(crate) fn dev_find_text(
        &mut self,
        query: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.page = Page::AllData;
        if let Some(opened) = &self.opened {
            opened
                .all_data
                .update(cx, |page, cx| page.dev_find_text(query, window, cx));
        }
        cx.notify();
    }

    /// Goes to All data's Text and does something there (`TSE_SCRIPT`'s text steps).
    pub(crate) fn dev_text(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        step: impl FnOnce(
            &mut crate::pages::save_text::SaveText,
            &mut Window,
            &mut Context<crate::pages::save_text::SaveText>,
        ),
    ) {
        self.page = Page::AllData;
        if let Some(opened) = &self.opened {
            let text = opened.all_data.update(cx, |page, cx| {
                page.show_as_text(window, cx);
                page.save_text()
            });
            text.update(cx, |text, cx| step(text, window, cx));
        }
        cx.notify();
    }

    pub(crate) fn dev_zoom(&mut self, is_in: bool, times: u32, cx: &mut Context<Self>) {
        // The map on screen: World map's, or Live's.
        if let Some(opened) = &self.opened {
            for _ in 0..times {
                if self.page == Page::WorldMap {
                    opened.world_map.update(cx, |page, cx| page.zoom(is_in, cx));
                } else {
                    opened.live.update(cx, |page, cx| page.zoom(is_in, cx));
                }
            }
        }
    }

    /// Wrapped as after an export: a picture (`false`) or a folder of slides (`true`).
    pub(crate) fn dev_exported(&mut self, is_folder: bool, cx: &mut Context<Self>) {
        if let Some(opened) = &self.opened {
            opened
                .wrapped
                .update(cx, |page, cx| page.dev_exported(is_folder, cx));
        }
    }

    pub(crate) fn go_to(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    /// Whether a development script (`TSE_SCRIPT`) can start: a save is open, and the game's
    /// data and map are read.
    pub(crate) fn is_ready_for_script(&self, cx: &App) -> bool {
        self.opened.is_some() && !game_data::is_loading(cx) && game_data::is_map_read(cx)
    }

    /// Carries out one step of a development script.
    pub(crate) fn run_step(
        &mut self,
        step: crate::dev_script::Step,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.opened.as_ref().map(|opened| opened.session.clone());
        let has_coaches = session
            .as_ref()
            .is_some_and(|session| session.read(cx).has_coach_career());
        crate::dev_script::act(self, step, has_coaches, session, window, cx);
    }

    /// Shows Coach career: the coach commands land there, so what they changed is in view.
    fn show_coach_career(&mut self, cx: &mut Context<Self>) {
        self.page = Page::CoachCareer;
        cx.notify();
    }

    /// Opens the command palette (only while a save is open: every command acts on it).
    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            return;
        };
        let has_coaches = opened.session.read(cx).has_coach_career();
        palette::open(
            cx.entity().downgrade(),
            self.palette.clone(),
            has_coaches,
            window,
            cx,
        );
    }

    /// Carries out a palette command.
    pub fn run(&mut self, command: PaletteCommand, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.opened.as_ref().map(|opened| opened.session.clone()) else {
            return;
        };
        let edit = |cx: &mut Context<Self>, edit: Box<dyn FnOnce(&mut save::Career)>| {
            session.update(cx, |session, cx| session.edit_career(cx, edit));
        };
        match command {
            PaletteCommand::Go(page) => {
                self.page = page;
                cx.notify();
            }
            PaletteCommand::QuickStart => quick_start::open(session.clone(), window, cx),
            PaletteCommand::MaxTruckSkills => edit(
                cx,
                Box::new(|career| {
                    career.skills = save::Skills {
                        adr: career.skills.adr,
                        ..save::Skills::maxed()
                    };
                }),
            ),
            PaletteCommand::MaxCoachSkills => {
                edit(
                    cx,
                    Box::new(|career| {
                        if career.coach_skills.is_some() {
                            career.coach_skills = Some(save::CoachSkills::maxed());
                        }
                    }),
                );
                self.show_coach_career(cx);
            }
            PaletteCommand::AllAdr => {
                edit(cx, Box::new(|career| career.skills.adr = save::ADR_ALL))
            }
            PaletteCommand::KeepOffers => session.update(cx, |session, cx| session.keep_offers(cx)),
            PaletteCommand::RefuelAll => session.update(cx, |session, cx| {
                session.refuel_all(VehicleKind::Truck, cx);
                session.refuel_all(VehicleKind::Coach, cx);
            }),
            PaletteCommand::Repair(kind) => {
                session.update(cx, |session, cx| session.repair_all(kind, cx));
            }
            PaletteCommand::BuyAllGarages => {
                session.update(cx, |session, cx| session.upgrade_garages(true, cx));
            }
            PaletteCommand::UpgradeOwnedGarages => {
                session.update(cx, |session, cx| session.upgrade_garages(false, cx));
            }
            PaletteCommand::MaxAllDrivers => {
                session.update(cx, |session, cx| session.max_all_drivers(cx));
            }
            PaletteCommand::UnlockDealers | PaletteCommand::UnlockRecruitments => {
                let place = if command == PaletteCommand::UnlockDealers {
                    save::Place::Dealer
                } else {
                    save::Place::Recruitment
                };
                // Without the game nobody knows where they are; the Map page says so.
                match session.read(cx).place_cities(place, cx) {
                    Some(cities) => {
                        session.update(cx, |session, cx| session.unlock_all(place, &cities, cx))
                    }
                    None => {
                        self.page = Page::Cities;
                        cx.notify();
                    }
                }
            }
            PaletteCommand::VisitEveryCity => {
                session.update(cx, |session, cx| session.visit_all_cities(cx));
            }
            PaletteCommand::VisitEveryViewpoint => {
                session.update(cx, |session, cx| session.visit_every_viewpoint(cx));
            }
            PaletteCommand::NewJob => {
                crate::pages::new_job::open(session.clone(), window, cx);
            }
            PaletteCommand::JobDestination => {
                // Jobs shows the job (or that there's none) behind the panel.
                self.page = Page::Jobs;
                crate::pages::job_destination::open(session.clone(), window, cx);
                cx.notify();
            }
            PaletteCommand::SavedColours => {
                crate::pages::saved_colours::open(session.clone(), window, cx);
            }
            PaletteCommand::AddDriver => {
                crate::pages::hire::open(session.clone(), None, window, cx);
            }
            PaletteCommand::FillGarages => {
                crate::pages::hire::fill_garages(&session, None, window, cx);
            }
            PaletteCommand::FillTrucks => {
                // Every garage the company has.
                let garages: Vec<String> = session
                    .read(cx)
                    .garages()
                    .into_iter()
                    .filter(|garage| garage.is_owned)
                    .map(|garage| garage.id)
                    .collect();
                crate::pages::buy::open_fill(session.clone(), garages, window, cx);
            }
            PaletteCommand::BuyTruck => {
                crate::pages::buy::open(
                    session.clone(),
                    crate::pages::buy::Buying::Truck,
                    window,
                    cx,
                );
            }
            PaletteCommand::BuyCoach => {
                crate::pages::buy::open(
                    session.clone(),
                    crate::pages::buy::Buying::Coach,
                    window,
                    cx,
                );
            }
            PaletteCommand::BuyTrailer => {
                crate::pages::buy::open(
                    session.clone(),
                    crate::pages::buy::Buying::Trailer,
                    window,
                    cx,
                );
            }
            PaletteCommand::PerfectCoachSatisfaction => {
                session.update(cx, |session, cx| session.perfect_coach_satisfaction(cx));
                self.show_coach_career(cx);
            }
            PaletteCommand::DiscoverBusStops => {
                session.update(cx, |session, cx| session.discover_bus_stops(cx));
                self.show_coach_career(cx);
            }
            PaletteCommand::Save => {
                if session.read(cx).change_count() > 0 {
                    self.confirm_save(window, cx);
                }
            }
            PaletteCommand::Discard => session.update(cx, |session, cx| session.discard(cx)),
            // Not while saving: the save is being written from the changes as they were.
            PaletteCommand::Undo => {
                if !session.read(cx).is_saving() {
                    session.update(cx, |session, cx| session.undo(cx));
                }
            }
            PaletteCommand::Redo => {
                if !session.read(cx).is_saving() {
                    session.update(cx, |session, cx| session.redo(cx));
                }
            }
            PaletteCommand::Backups => self.open_backups(window, cx),
            PaletteCommand::SwitchSave => self.close(window, cx),
            PaletteCommand::ToggleTheme => theme::toggle_mode(window, cx),
            PaletteCommand::EditTheme => crate::pages::theme_editor::open(window, cx),
            PaletteCommand::SaveAsText => {
                self.page = Page::AllData;
                if let Some(opened) = &self.opened {
                    opened
                        .all_data
                        .update(cx, |page, cx| page.show_as_text(window, cx));
                }
                cx.notify();
            }
            PaletteCommand::LiveSettings => {
                self.page = Page::Live;
                if let Some(opened) = &self.opened {
                    opened.live.update(cx, |page, cx| page.open_settings(cx));
                }
                cx.notify();
            }
            PaletteCommand::LiveMapWindow => {
                if let Some(opened) = &self.opened {
                    opened.live.update(cx, |page, cx| page.open_map_window(cx));
                }
            }
            PaletteCommand::ReportProblem => crate::report::open(cx, None),
            PaletteCommand::Support => crate::support::open(cx),
        }
    }

    /// Shows the open slot's backups, newest first, each with Restore.
    fn open_backups(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            return;
        };
        let session = opened.session.clone();
        let (profile_folder, slot_folder) = {
            let session = session.read(cx);
            (session.profile_folder(), session.slot().folder.clone())
        };
        let backups = backups_root(cx)
            .map(|root| save::backups(&root, &profile_folder, &slot_folder))
            .unwrap_or_default();
        let this = cx.entity().downgrade();

        window.open_sheet(cx, move |sheet, _, cx| {
            let rows = backups.iter().enumerate().map(|(index, backup)| {
                let made = std::fs::metadata(&backup.dir)
                    .and_then(|m| m.modified())
                    .map(|time| labels::ago(cx, time))
                    .unwrap_or_default();
                let restore = backup.clone();
                let reveal = backup.dir.clone();
                let this = this.clone();
                let session = session.clone();
                h_flex()
                    .justify_between()
                    .gap_3()
                    .py_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(div().text_sm().font_medium().child(made))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t!(cx, "backup-made-at", time = &backup.made_at)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                crate::ui::button(("reveal-backup", index))
                                    .ghost()
                                    .small()
                                    .icon(Icon::new(IconName::FolderOpen))
                                    .tip(t!(cx, "backup-show"))
                                    .accessibility_label(t!(cx, "backup-show"))
                                    .on_click(move |_, _, cx| cx.reveal_path(&reveal)),
                            )
                            .child(
                                crate::ui::button(("restore-backup", index))
                                    .outline()
                                    .small()
                                    .label(t!(cx, "backup-restore"))
                                    .on_click(move |_, window, cx| {
                                        confirm_restore(
                                            this.clone(),
                                            session.clone(),
                                            restore.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            ),
                    )
            });
            let body = if backups.is_empty() {
                v_flex()
                    .gap_2()
                    .child(div().text_sm().font_medium().child(t!(cx, "backups-none")))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!(cx, "backups-none-body")),
                    )
                    .into_any_element()
            } else {
                v_flex().children(rows).into_any_element()
            };
            sheet.title(t!(cx, "backups")).size(px(420.)).child(
                v_flex()
                    .gap_4()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!(cx, "backups-intro")),
                    )
                    .child(body),
            )
        });
    }

    /// Opens a slot again from disk (after restoring a backup into it).
    fn reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = self.opened.take() else {
            return;
        };
        let (profile, slot) = {
            let session = opened.session.read(cx);
            (session.profile().clone(), session.slot().clone())
        };
        self.open(profile, slot, window, cx);
    }

    /// Back to the start screen. Unsaved changes are asked about first.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            return;
        };
        let changes = opened.session.read(cx).change_count();
        if changes == 0 {
            self.opened = None;
            self.open_save.update(cx, |page, cx| page.search(cx));
            cx.notify();
            return;
        }
        let this = cx.entity().downgrade();
        let name = labels::slot_name(cx, opened.session.read(cx).slot());
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let this = this.clone();
            alert
                .title(t!(cx, "close-unsaved-title", name = &name))
                .description(t!(cx, "close-unsaved-body", count = changes))
                // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
                .footer(crate::ui::confirm_footer(
                    t!(cx, "close-unsaved-confirm"),
                    crate::ui::Tone::Danger,
                    cx,
                ))
                .on_ok(move |_, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.opened = None;
                        this.open_save.update(cx, |page, cx| page.search(cx));
                        cx.notify();
                    });
                    true
                })
        });
    }

    /// Whether the window may close now. With unsaved changes it asks instead (and closes itself
    /// if the player chooses to quit without saving).
    fn may_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(opened) = &self.opened else {
            return true;
        };
        let session = opened.session.read(cx);
        let changes = session.change_count();
        if changes == 0 || session.is_saving() {
            // While saving, closing waits: the write is in flight.
            return !session.is_saving();
        }
        let name = labels::slot_name(cx, session.slot());
        window.open_alert_dialog(cx, move |alert, _, cx| {
            alert
                .title(t!(cx, "quit-unsaved-title", name = &name))
                .description(t!(cx, "close-unsaved-body", count = changes))
                // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
                .footer(crate::ui::confirm_footer(
                    t!(cx, "quit-unsaved-confirm"),
                    crate::ui::Tone::Danger,
                    cx,
                ))
                .on_ok(|_, window, _| {
                    window.remove_window();
                    true
                })
        });
        false
    }

    /// The window's title: the open save, with • while it has unsaved changes, then the editor and
    /// its version.
    fn update_window_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (title, is_edited) = match &self.opened {
            Some(opened) => {
                let session = opened.session.read(cx);
                let name = labels::slot_name(cx, session.slot());
                let is_edited = session.change_count() > 0;
                let mark = if is_edited { " •" } else { "" };
                // The game too: with both games' saves about, the taskbar says which is which.
                let game = session.game().name();
                (
                    format!("{name}{mark} · {game} — {}", crate::app_title()),
                    is_edited,
                )
            }
            None => (crate::app_title(), false),
        };
        if title != self.window_title {
            window.set_window_title(&title);
            window.set_window_edited(is_edited);
            self.window_title = title;
        }
    }

    /// Ctrl+S: the save dialog, when there's something to save and no save under way.
    fn save_from_shortcut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // An amount still being typed (not yet confirmed with Enter) is part of the save: leaving
        // its field confirms it, which shows once the window has drawn the focus change, so the
        // dialog opens after that frame.
        window.blur(cx);
        let workspace = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            let _ = workspace.update(cx, |this, cx| {
                let Some(opened) = &this.opened else {
                    return;
                };
                let session = opened.session.read(cx);
                if session.change_count() > 0 && !session.is_saving() {
                    this.confirm_save(window, cx);
                }
            });
        });
    }

    fn confirm_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = &self.opened else {
            return;
        };
        let session = opened.session.clone();
        let (name, is_cloud, is_loose) = {
            let session = session.read(cx);
            (
                labels::slot_name(cx, session.slot()),
                session.profile().location == save::Location::SteamCloud,
                session.profile().location == save::Location::Loose,
            )
        };
        let running = RunningGame::of(&session, cx);
        let has_other_slots = !other_slots(&session, cx).is_empty();

        window.open_alert_dialog(cx, move |alert, _, cx| {
            let session = session.clone();
            // Read on every draw: a field left by opening the dialog confirms its amount after it
            // opened, and that change belongs in the list.
            let changes = session.read(cx).changes(cx);
            let count = session.read(cx).change_count();
            // A long list (a big Quick start, filled garages) scrolls, so the buttons stay in
            // view: with a scrollbar, and how many changes there are above it, so it's plain
            // there's more than what shows.
            let list = v_flex()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(t!(cx, "changes-count", count = count)),
                )
                .child(
                    div()
                        .id("save-changes")
                        .max_h(rems(18.))
                        .overflow_y_scrollbar()
                        // Only text in it.
                        .child(crate::ui::ChangeList::new(changes)),
                );
            alert
                .title(t!(cx, "save-confirm-title", name = &name))
                .description(
                    v_flex()
                        .gap_3()
                        .child(list)
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(t!(cx, "save-confirm-note")),
                        )
                        // The game is running: what to do in it, or what has to wait for it to
                        // close (in the body's own colour: it's why Save is off).
                        .when(running.has_note(), |this| {
                            this.child(match running.reason(cx) {
                                Some(reason) => div().text_sm().child(reason),
                                None => div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t!(cx, "save-confirm-running")),
                            })
                        })
                        // Steam Cloud keeps its own copy: say which one to keep when it asks.
                        .when(is_cloud, |this| {
                            this.child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(t!(cx, "save-confirm-cloud")),
                            )
                        }),
                )
                .width(px(560.))
                // Enter saves, like clicking Save (the dialog's own Confirm action); Esc cancels.
                .on_ok({
                    let session = session.clone();
                    move |_, window, cx| {
                        // Save is off while the game is running and would undo it: Enter too.
                        if running.blocks_this_slot() {
                            return false;
                        }
                        start_save(session.clone(), window, cx);
                        true
                    }
                })
                .footer({
                    let as_new = session.clone();
                    let over = session.clone();
                    let over_other = session.clone();
                    crate::ui::dialog_footer()
                        .child(crate::ui::dialog_cancel(cx))
                        .child(
                            // Off for Steam Cloud: the game lists only saves Steam knows, and
                            // Steam only knows the ones the game made (the dialog says so). Off
                            // for a save on its own: there's no profile to add a slot to.
                            crate::ui::button("save-as-new")
                                .outline()
                                .label(t!(cx, "save-as-new-slot"))
                                .disabled(
                                    is_cloud
                                        || is_loose
                                        || running.is_running
                                        || running.has_changed_on_disk,
                                )
                                .tip(if is_loose {
                                    t!(cx, "save-as-new-slot-loose")
                                } else if running.has_changed_on_disk {
                                    t!(cx, "save-changed-on-disk")
                                } else if running.is_running {
                                    t!(cx, "save-as-new-slot-running")
                                } else {
                                    t!(cx, "save-as-new-slot-tooltip")
                                })
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    start_save_as_new_slot(as_new.clone(), window, cx);
                                }),
                        )
                        .child(
                            // Works for Steam Cloud too: the game already knows the other slot.
                            crate::ui::button("save-over-other")
                                .outline()
                                .label(t!(cx, "save-over-other"))
                                .disabled(!has_other_slots || running.blocks_all())
                                .tip(if running.blocks_all() {
                                    running.reason(cx).unwrap_or_default()
                                } else {
                                    t!(cx, "save-over-other-tooltip")
                                })
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    choose_slot_to_save_over(over_other.clone(), window, cx);
                                }),
                        )
                        .child(
                            crate::ui::button("save-over")
                                .primary()
                                .label(t!(cx, "save"))
                                .disabled(running.blocks_this_slot())
                                .when_some(
                                    running
                                        .blocks_this_slot()
                                        .then(|| running.reason(cx))
                                        .flatten(),
                                    |button, reason| button.tip(reason),
                                )
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    start_save(over.clone(), window, cx);
                                }),
                        )
                })
        });
    }

    fn render_start(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            // The workspace's focus here too: with nothing focused, keys (Tab) go nowhere.
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .size_full()
            .relative()
            .child(self.open_save.clone())
            .when_some(self.opening.clone(), |this, name| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(cx.theme().background.opacity(0.85))
                        .child(
                            h_flex()
                                .gap_2()
                                .text_sm()
                                .child(Spinner::new().small())
                                .child(t!(cx, "opening", name = &name)),
                        ),
                )
            })
    }

    fn render_sidebar(
        &self,
        session: &Entity<Session>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (slot_name, profile_name) = {
            let session = session.read(cx);
            // Under the save's name, its profile's; a save on its own has none, so it says that
            // (its folder's name would read like a profile's).
            let profile = session.profile();
            let profile_name: SharedString = if profile.location == save::Location::Loose {
                labels::location(cx, profile.location)
            } else {
                profile.name.clone().into()
            };
            (labels::slot_name(cx, session.slot()), profile_name)
        };
        // The save's menu: what's done to the open save as a whole, not to a part of it.
        let workspace = cx.entity().downgrade();
        // (No `.id()`: it would wrap the header in a type the dropdown doesn't accept; the header
        // names itself.)
        let save_menu = SidebarHeader::new()
            .child(
                h_flex()
                    .gap_2()
                    .min_w_0()
                    // The save's game, by its own icon.
                    .child(
                        gpui_kit::img(crate::game_icons::icon(session.read(cx).game()))
                            .size_8()
                            .flex_shrink_0(),
                    )
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(div().text_sm().font_semibold().truncate().child(slot_name))
                            .child(
                                div()
                                    .text_xs()
                                    .truncate()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(profile_name),
                            ),
                    ),
            )
            // Says it opens a menu: the card alone reads as a label.
            .child(
                Icon::new(IconName::ChevronsUpDown)
                    .small()
                    .flex_shrink_0()
                    .text_color(cx.theme().muted_foreground),
            )
            .dropdown_menu(move |menu, _, cx| {
                let (to_switch, to_backups) = (workspace.clone(), workspace.clone());
                // As wide as the card it opens from.
                menu.min_w(px(SAVE_CARD_WIDTH))
                    .item(
                        PopupMenuItem::new(t!(cx, "switch-save"))
                            .icon(Icon::new(IconName::FolderOpen))
                            .on_click(move |_, window, cx| {
                                let _ = to_switch.update(cx, |this, cx| this.close(window, cx));
                            }),
                    )
                    .item(
                        PopupMenuItem::new(t!(cx, "backups"))
                            .icon(Icon::new(IconName::ArchiveRestore))
                            .on_click(move |_, window, cx| {
                                let _ =
                                    to_backups.update(cx, |this, cx| this.open_backups(window, cx));
                            }),
                    )
            });
        Sidebar::new("sidebar")
            .w(px(SIDEBAR_WIDTH))
            .header(
                v_flex().w_full().gap_2().child(save_menu).child(
                    crate::ui::button("open-palette")
                        .outline()
                        .small()
                        .w_full()
                        .icon(Icon::new(IconName::Search))
                        .label(t!(cx, "palette-open"))
                        .tip(t!(cx, "palette-shortcut"))
                        .on_click(cx.listener(|this, _, window, cx| this.open_palette(window, cx))),
                ),
            )
            // Live stands alone above the save's groups: about the running game, not the save. (The
            // kit's sidebar takes groups only, so it has a heading: the game.)
            .child(SidebarGroup::new(t!(cx, "sidebar-live")).child(self.menu(&Page::LIVE, cx)))
            .child(SidebarGroup::new(t!(cx, "sidebar-career")).child(self.menu(&Page::CAREER, cx)))
            .child(
                SidebarGroup::new(t!(cx, "sidebar-company")).child(self.menu(&Page::COMPANY, cx)),
            )
            .child(SidebarGroup::new(t!(cx, "sidebar-map")).child(self.menu(&Page::MAP, cx)))
            .child(
                SidebarGroup::new(t!(cx, "sidebar-advanced")).child(self.menu(&Page::ADVANCED, cx)),
            )
            .footer(
                // Plain content, not `SidebarFooter` (a menu trigger that lights up on hover).
                // A newer version, when there is one, sits above the footer's buttons: the
                // editor's own settings and light or dark, about the editor rather than the save.
                v_flex()
                    .w_full()
                    .pt_2()
                    .children(update_notice(cx))
                    // Above the footer's row, on every page.
                    .child(
                        crate::support::button("support", cx)
                            .outline()
                            .small()
                            .w_full(),
                    )
                    .child(
                        h_flex()
                            // No padding on the left: the button's own lines its icon up with the
                            // pages' icons above.
                            .py_2()
                            .pr_2()
                            .w_full()
                            .justify_between()
                            .child(
                                crate::ui::button("settings")
                                    .ghost()
                                    .small()
                                    .icon(Icon::new(Page::Settings.icon()))
                                    .label(Page::Settings.title(cx))
                                    .tip(t!(cx, "settings-shortcut"))
                                    // Marked when it's the page shown, as the pages above are.
                                    .selected(self.page == Page::Settings)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.page = Page::Settings;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                // The theme, chosen as on Settings: the menu says which is shown,
                                // where a light and dark switch could only guess which theme it led to.
                                crate::ui::button("theme-menu-sidebar")
                                    .ghost()
                                    .small()
                                    .icon(Icon::new(IconName::Palette))
                                    .tip(t!(cx, "theme"))
                                    .accessibility_label(t!(cx, "theme"))
                                    .dropdown_menu_with_anchor(
                                        // Upward: the button sits at the window's foot.
                                        gpui_kit::Anchor::BottomLeft,
                                        // The themes, then where to change them: the theme's
                                        // panel, and Settings (Appearance), with the rest of the
                                        // editor's own.
                                        |menu, _, cx| {
                                            crate::pages::theme_editor::chooser_items(menu, cx)
                                                .separator()
                                                .item(
                                                    PopupMenuItem::new(t!(cx, "theme-edit"))
                                                        .icon(Icon::new(IconName::Palette))
                                                        .on_click(|_, window, cx| {
                                                            crate::pages::theme_editor::open(
                                                                window, cx,
                                                            )
                                                        }),
                                                )
                                                .item(
                                                    PopupMenuItem::new(t!(cx, "settings-open"))
                                                        .icon(Icon::new(IconName::Settings))
                                                        .on_click(|_, window, cx| {
                                                            window.dispatch_action(
                                                                Box::new(OpenSettings),
                                                                cx,
                                                            )
                                                        }),
                                                )
                                        },
                                    ),
                            ),
                    ),
            )
    }

    fn menu(&self, pages: &[Page], cx: &mut Context<Self>) -> SidebarMenu {
        let has_coach_career = self
            .opened
            .as_ref()
            .is_some_and(|opened| opened.session.read(cx).has_coach_career());
        let pages: Vec<Page> = pages
            .iter()
            .copied()
            .filter(|page| page.is_shown(has_coach_career))
            .collect();
        SidebarMenu::new().children(pages.into_iter().map(|page| {
            SidebarMenuItem::new(page.title(cx))
                .icon(Icon::new(page.icon()))
                .active(page == self.page)
                // Live and Wrapped are new: a small tag says so, in the app's one accent (the
                // only two in the sidebar, so it reads as a mark, not as decoration).
                .when(page == Page::Wrapped, |item| {
                    item.suffix(|_, cx| new_tag(cx).into_any_element())
                })
                // Live also says what the game is doing, beside its name.
                .when(page == Page::Live, |item| {
                    item.suffix(|_, cx| {
                        let (state, is_heard) = match crate::live::snapshot(cx) {
                            Some(snapshot) if snapshot.is_paused => {
                                (t!(cx, "live-state-paused"), true)
                            }
                            Some(_) => (t!(cx, "live-state-driving"), true),
                            None => (t!(cx, "live-state-off"), false),
                        };
                        let theme = cx.theme();
                        // The words say it; the heard states are only a little stronger.
                        let state = div()
                            .text_xs()
                            .when(is_heard, |this| this.font_medium())
                            .text_color(if is_heard {
                                theme.foreground
                            } else {
                                theme.muted_foreground
                            })
                            .child(state);
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(state)
                            .child(new_tag(cx))
                            .into_any_element()
                    })
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }))
        }))
    }

    fn render_header(&self, session: &Entity<Session>, cx: &mut Context<Self>) -> PageHeader {
        let (changes, is_saving, subtitle) = {
            let session = session.read(cx);
            let place = labels::location(cx, session.profile().location);
            (
                session.change_count(),
                session.is_saving(),
                t!(
                    cx,
                    "header-subtitle",
                    game = session.game().name(),
                    place = place
                ),
            )
        };
        let summary = t!(cx, "changes-count", count = changes);

        let (can_undo, can_redo) = {
            let session = session.read(cx);
            (session.can_undo(), session.can_redo())
        };
        // The settings pages aren't about the save: no save subtitle there.
        let is_about_the_save = !matches!(self.page, Page::Settings | Page::GameSettings);
        PageHeader::new(self.page.title(cx))
            // Live is new, and only tried by a few: said beside its title.
            .when(self.page == Page::Live, |header| {
                header.tag(t!(cx, "live-experimental"))
            })
            .when(is_about_the_save, |header| header.subtitle(subtitle))
            .action(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(summary),
            )
            .action(
                // A plain row, not a `ButtonGroup`: a group sets every button's disabled state to its
                // own, and Undo and Redo are each available on their own.
                h_flex()
                    .child(
                        crate::ui::button("undo")
                            .ghost()
                            .icon(Icon::new(IconName::Undo2))
                            .tip(t!(cx, "undo-tooltip"))
                            .accessibility_label(t!(cx, "undo"))
                            .disabled(!can_undo || is_saving)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run(PaletteCommand::Undo, window, cx)
                            })),
                    )
                    .child(
                        crate::ui::button("redo")
                            .ghost()
                            .icon(Icon::new(IconName::Redo2))
                            .tip(t!(cx, "redo-tooltip"))
                            .accessibility_label(t!(cx, "redo"))
                            .disabled(!can_redo || is_saving)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run(PaletteCommand::Redo, window, cx)
                            })),
                    ),
            )
            .action(
                crate::ui::button("discard")
                    .ghost()
                    .label(t!(cx, "discard"))
                    .disabled(changes == 0 || is_saving)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(opened) = &this.opened {
                            opened.session.update(cx, |session, cx| session.discard(cx));
                        }
                    })),
            )
            .action(
                crate::ui::button("save")
                    .primary()
                    .icon(Icon::new(IconName::Save))
                    .label(if is_saving {
                        t!(cx, "saving")
                    } else {
                        t!(cx, "save-open")
                    })
                    .loading(is_saving)
                    .disabled(changes == 0 || is_saving)
                    .tip(t!(cx, "save-tooltip"))
                    .on_click(cx.listener(|this, _, window, cx| this.confirm_save(window, cx))),
            )
    }

    fn render_page(&self, opened: &Opened) -> impl IntoElement {
        match self.page {
            Page::Overview => div()
                .id("overview-scroll")
                .size_full()
                .overflow_y_scroll()
                // Padded inside.
                .child(opened.overview.clone())
                .into_any_element(),
            Page::Statistics => div()
                .size_full()
                .child(opened.statistics.clone())
                .into_any_element(),
            Page::Wrapped => div()
                .size_full()
                .child(opened.wrapped.clone())
                .into_any_element(),
            Page::CoachCareer => div()
                .id("coach-career-scroll")
                .size_full()
                .overflow_y_scroll()
                // Padded inside.
                .child(opened.coach_career.clone())
                .into_any_element(),
            Page::Fleet => div()
                .size_full()
                .child(opened.fleet.clone())
                .into_any_element(),
            Page::Garages => div()
                .size_full()
                .child(opened.garages.clone())
                .into_any_element(),
            Page::Drivers => div()
                .size_full()
                .child(opened.drivers.clone())
                .into_any_element(),
            Page::Cities => div()
                .size_full()
                .child(opened.cities.clone())
                .into_any_element(),
            Page::WorldMap => div()
                .size_full()
                .child(opened.world_map.clone())
                .into_any_element(),
            Page::Gallery => div()
                .size_full()
                .child(opened.gallery.clone())
                .into_any_element(),
            Page::Live => div()
                .size_full()
                .child(opened.live.clone())
                .into_any_element(),
            Page::Jobs => div()
                .size_full()
                .child(opened.jobs.clone())
                .into_any_element(),
            Page::GameSettings => div()
                .id("game-settings-scroll")
                .size_full()
                .overflow_y_scroll()
                // Padded inside.
                .child(opened.game_settings.clone())
                .into_any_element(),
            Page::Settings => div()
                .id("settings-scroll")
                .size_full()
                .overflow_y_scroll()
                // Padded inside.
                .child(opened.settings.clone())
                .into_any_element(),
            Page::AllData => div()
                .size_full()
                .child(opened.all_data.clone())
                .into_any_element(),
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_window_title(window, cx);
        // When what had focus is gone (a closed save, a closed panel), the workspace takes it,
        // so the keyboard keeps working without a click first.
        if window.focused(cx).is_none() {
            self.focus_handle.focus(window, cx);
        }
        let Some(opened) = &self.opened else {
            return self.render_start(cx).into_any_element();
        };
        let session = opened.session.clone();
        h_flex()
            .relative()
            .size_full()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(
                cx.listener(|this, _: &OpenPalette, window, cx| this.open_palette(window, cx)),
            )
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                this.page = Page::Settings;
                cx.notify();
            }))
            // The arrows step through Wrapped's story. Handled here, where focus usually is (the
            // page holds none of its own); on any other page the keys go on as if unbound.
            .on_action(cx.listener(|this, _: &PreviousSlide, _, cx| {
                match (&this.opened, this.page) {
                    (Some(opened), Page::Wrapped) => opened
                        .wrapped
                        .update(cx, |wrapped, cx| wrapped.show_previous(cx)),
                    _ => cx.propagate(),
                }
            }))
            .on_action(cx.listener(|this, _: &NextSlide, _, cx| {
                match (&this.opened, this.page) {
                    (Some(opened), Page::Wrapped) => opened
                        .wrapped
                        .update(cx, |wrapped, cx| wrapped.show_next(cx)),
                    _ => cx.propagate(),
                }
            }))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.render_sidebar(&session, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.render_header(&session, cx))
                    .children(newer_game_warning(&session, cx))
                    .child(div().flex_1().min_h_0().child(self.render_page(opened))),
            )
            .children(crate::support::thanks_fade(window, cx))
            .into_any_element()
    }
}

/// Says so when the save comes from a newer game than the editor was tested with: it still opens
/// and saves (what it doesn't understand is kept as it is), but the player should know.
fn newer_game_warning(session: &Entity<Session>, cx: &App) -> Option<Alert> {
    let version = session.read(cx).slot().info.version?;
    (version > save::NEWEST_TESTED_SAVE_VERSION).then(|| {
        // The words in the normal text colour (amber text on pale amber is hard to read); the
        // icon and background say it's a warning.
        Alert::warning("newer-game", t!(cx, "newer-game-warning"))
            .banner()
            .text_color(cx.theme().foreground)
            .icon(Icon::new(IconName::TriangleAlert).text_color(cx.theme().warning))
    })
}

/// What the running game (and a save it made since the slot was opened) means for saving, worked
/// out when the save dialog opens. The game writes its autosaves as it plays and the profile file
/// when it exits, so it would undo an edit to either. A save the player made it leaves alone
/// until the player saves over it, but it keeps a copy of every save it has loaded: a change
/// reaches it only when it hasn't loaded the save since it last saved it (docs/decisions.md,
/// 2026-12-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RunningGame {
    is_running: bool,
    /// The open slot is one the game writes itself (an autosave, the quicksave).
    is_games_own_slot: bool,
    /// Some changes are to the profile file (the company's name …).
    has_profile_changes: bool,
    /// The profile is in Steam Cloud. The running game reads its saves through Steam, which
    /// still has the files as the game wrote them, so a save written now is left out of the
    /// game's list until the game restarts (tried in the game, 2026-12-02).
    is_cloud: bool,
    /// The game has loaded the open slot since it last saved it, so it would load its own copy
    /// and not the changes.
    has_slot_loaded: bool,
    /// The open slot changed on disk since it was opened: the game saved over it. Saving would
    /// throw that save away, whether the game is still running or not.
    has_changed_on_disk: bool,
}

impl RunningGame {
    fn of(session: &Entity<Session>, cx: &App) -> Self {
        let session = session.read(cx);
        let running = running_game(session.game());
        let is_cloud = session.profile().location == save::Location::SteamCloud;
        let is_games_own_slot = save::game_writes_slot(&session.slot().dir);
        RunningGame {
            is_running: running.is_some(),
            is_games_own_slot,
            has_profile_changes: session.prepared_profile().is_some(),
            is_cloud,
            // Only asked where it matters: reading the game's log takes a moment.
            has_slot_loaded: !is_cloud
                && !is_games_own_slot
                && running.is_some_and(|running| running.has_loaded(&session.slot().dir)),
            has_changed_on_disk: session.has_changed_on_disk(),
        }
    }

    /// Nothing can be saved: the save changed on disk, the profile is in Steam Cloud, or the
    /// profile changes go with every way of saving.
    fn blocks_all(self) -> bool {
        self.has_changed_on_disk || (self.is_running && (self.is_cloud || self.has_profile_changes))
    }

    /// The open slot can't be saved (another of the player's slots may still be saved over).
    fn blocks_this_slot(self) -> bool {
        self.blocks_all() || (self.is_running && (self.is_games_own_slot || self.has_slot_loaded))
    }

    /// Why saving waits (for the game to close, or to save in the game first), if it does.
    fn reason(self, cx: &App) -> Option<SharedString> {
        if self.has_changed_on_disk {
            Some(t!(cx, "save-changed-on-disk"))
        } else if self.is_running && self.is_cloud {
            Some(t!(cx, "save-running-cloud"))
        } else if self.blocks_all() {
            Some(t!(cx, "save-running-profile"))
        } else if self.is_running && self.is_games_own_slot {
            Some(t!(cx, "save-running-game-slot"))
        } else if self.blocks_this_slot() {
            Some(t!(cx, "save-running-loaded"))
        } else {
            None
        }
    }

    /// Whether there's anything to say about the game in the save dialog.
    fn has_note(self) -> bool {
        self.is_running || self.has_changed_on_disk
    }
}

/// The running game, for the save dialog: when it started, or that it's faked.
#[derive(Clone, Copy, Debug)]
enum Running {
    Started(std::time::SystemTime),
    /// Development builds can pretend the game is running (`TSE_FAKE_GAME_RUNNING=1`), and has
    /// every save loaded (`TSE_FAKE_GAME_RUNNING=loaded`), to see the dialogs as they are then.
    Faked {
        has_loaded: bool,
    },
}

impl Running {
    /// Whether the game has this slot loaded since it last saved it (`save::game_has_loaded`).
    fn has_loaded(self, slot_dir: &std::path::Path) -> bool {
        match self {
            Running::Started(started) => save::game_has_loaded(slot_dir, started),
            Running::Faked { has_loaded } => has_loaded,
        }
    }
}

/// The game, if it's running.
fn running_game(game: save::Game) -> Option<Running> {
    if cfg!(debug_assertions) {
        match std::env::var("TSE_FAKE_GAME_RUNNING").as_deref() {
            Ok("1") => return Some(Running::Faked { has_loaded: false }),
            Ok("loaded") => return Some(Running::Faked { has_loaded: true }),
            _ => {}
        }
    }
    save::game_started(game).map(Running::Started)
}

/// Why another slot can't be saved over while the game runs, if it can't: the game writes it
/// itself, or has it loaded (and wouldn't see the change).
fn save_over_refusal(
    running: Option<Running>,
    slot_dir: &std::path::Path,
    cx: &App,
) -> Option<SharedString> {
    let running = running?;
    if save::game_writes_slot(slot_dir) {
        Some(t!(cx, "save-over-slot-games-own"))
    } else if running.has_loaded(slot_dir) {
        Some(t!(cx, "save-over-slot-loaded"))
    } else {
        None
    }
}

/// Refuses a save while the game is running, before anything is written, when the profile is in
/// Steam Cloud (the running game wouldn't see it until it restarts) or the save changes the profile
/// file (the game writes that file when it exits, and a slot written without it would be half the
/// save). The save dialog says so first; this catches a game started since it opened.
fn refuse_while_running(
    game: save::Game,
    is_cloud: bool,
    profile: &Option<sii::Document>,
) -> save::Result<()> {
    if !is_cloud && profile.is_none() {
        return Ok(());
    }
    if !save::is_game_running(game) {
        return Ok(());
    }
    if is_cloud {
        Err(save::Error::GameRunningCloud)
    } else {
        Err(save::Error::GameRunning)
    }
}

/// Writes the profile file, if it changed (`None` when it didn't). Runs in the background, after
/// the slot.
fn write_profile(
    game: save::Game,
    profile_dir: &std::path::Path,
    document: Option<sii::Document>,
    backups_root: &std::path::Path,
    profile_folder: &str,
) -> Option<save::Result<save::Backup>> {
    let document = document?;
    Some(save::save_profile_file(
        game,
        profile_dir,
        &document,
        backups_root,
        profile_folder,
    ))
}

/// Says so when the profile file (the company's name) couldn't be written after the slot was.
/// Returns whether it was written (or didn't need to be).
fn report_profile(
    result: Option<save::Result<save::Backup>>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    match result {
        None | Some(Ok(_)) => true,
        Some(Err(error)) => {
            window.push_notification(
                Notification::new()
                    .with_type(NotificationType::Error)
                    .title(t!(cx, "save-profile-failed"))
                    .message(error.to_string()),
                cx,
            );
            false
        }
    }
}

/// Writes the session's changes in the background: back up the slot, then write it.
fn start_save(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let prepared = session.read(cx).prepared();
    let slot = match prepared {
        Ok(slot) => slot,
        Err(error) => {
            window.push_notification(
                crate::report::error_notification(
                    t!(cx, "save-prepare-failed"),
                    &error,
                    "Couldn't prepare a save",
                ),
                cx,
            );
            return;
        }
    };
    let Some(backups_root) = backups_root(cx) else {
        window.push_notification(
            Notification::new()
                .with_type(NotificationType::Error)
                .title(t!(cx, "save-no-backup-folder-title"))
                .message(t!(cx, "save-no-backup-folder")),
            cx,
        );
        return;
    };
    let is_cloud = session.read(cx).profile().location == save::Location::SteamCloud;
    let (game, profile_folder, name, profile, profile_dir) = {
        let session = session.read(cx);
        (
            session.game(),
            session.profile_folder(),
            labels::slot_name(cx, session.slot()),
            session.prepared_profile(),
            session.profile().dir.clone(),
        )
    };
    session.update(cx, |session, cx| session.set_saving(true, cx));

    window
        .spawn(cx, async move |cx| {
            let result = cx
                .background_spawn(async move {
                    // Checked again here: the game may have started since the dialog opened.
                    refuse_while_running(game, is_cloud, &profile)?;
                    // `save` notes the time of the file it writes in `slot`, which becomes the
                    // session's: saving again doesn't take that write for one the game made.
                    let mut slot = slot;
                    let backup = save::save(game, &mut slot, &backups_root, &profile_folder)?;
                    // The slot first; then the profile file, only if the company's name changed.
                    let profile =
                        write_profile(game, &profile_dir, profile, &backups_root, &profile_folder);
                    Ok::<_, save::Error>((slot, backup, profile))
                })
                .await;
            let _ = cx.update(|window, cx| match result {
                Ok((written, _backup, profile)) => {
                    let profile_written = report_profile(profile, window, cx);
                    session.update(cx, |session, cx| {
                        session.mark_saved(written, profile_written, cx)
                    });
                    window.push_notification(
                        Notification::new()
                            .with_type(NotificationType::Success)
                            .title(t!(cx, "saved-title", name = &name))
                            // Short: the Backups panel lists it, with Show in folder.
                            .message(t!(cx, "saved-backup")),
                        cx,
                    );
                    crate::support::after_save(window, cx);
                }
                Err(error) => {
                    session.update(cx, |session, cx| session.set_saving(false, cx));
                    window.push_notification(
                        crate::report::error_notification(
                            t!(cx, "save-failed", name = &name),
                            &error,
                            "Couldn't save",
                        ),
                        cx,
                    );
                }
            });
        })
        .detach();
}

/// Writes the session's changes into a new slot next to the original, which stays as it was; the
/// editor then carries on with the new slot ("Save as").
fn start_save_as_new_slot(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let slot = match session.read(cx).prepared() {
        Ok(slot) => slot,
        Err(error) => {
            window.push_notification(
                crate::report::error_notification(
                    t!(cx, "save-prepare-failed"),
                    &error,
                    "Couldn't prepare a save",
                ),
                cx,
            );
            return;
        }
    };
    let is_cloud = session.read(cx).profile().location == save::Location::SteamCloud;
    let (game, original_name, profile, profile_dir, profile_folder) = {
        let session = session.read(cx);
        (
            session.game(),
            labels::slot_name(cx, session.slot()),
            session.prepared_profile(),
            session.profile().dir.clone(),
            session.profile_folder(),
        )
    };
    let backups_root = backups_root(cx);
    let new_name = t!(cx, "new-slot-name", name = &original_name).to_string();
    session.update(cx, |session, cx| session.set_saving(true, cx));

    window
        .spawn(cx, async move |cx| {
            let name = new_name.clone();
            let result = cx
                .background_spawn(async move {
                    // Checked again here: the game may have started since the dialog opened.
                    refuse_while_running(game, is_cloud, &profile)?;
                    let dir = save::save_as_new_slot(game, &slot, &name)?;
                    let written = save::load(&dir)?;
                    // The company's name is the profile's, so it's written for this one too.
                    let profile = match backups_root {
                        Some(root) => {
                            write_profile(game, &profile_dir, profile, &root, &profile_folder)
                        }
                        None => None,
                    };
                    Ok::<_, save::Error>((dir, written, profile))
                })
                .await;
            let _ = cx.update(|window, cx| match result {
                Ok((dir, written, profile)) => {
                    let profile_written = report_profile(profile, window, cx);
                    session.update(cx, |session, cx| {
                        session.moved_to(dir, written, profile_written, cx)
                    });
                    window.push_notification(
                        Notification::new()
                            .with_type(NotificationType::Success)
                            .title(t!(cx, "saved-as-new-title", name = &new_name))
                            .message(t!(cx, "saved-as-new-body", original = &original_name)),
                        cx,
                    );
                    crate::support::after_save(window, cx);
                }
                Err(error) => {
                    session.update(cx, |session, cx| session.set_saving(false, cx));
                    window.push_notification(
                        crate::report::error_notification(
                            t!(cx, "save-failed", name = &new_name),
                            &error,
                            "Couldn't save",
                        ),
                        cx,
                    );
                }
            });
        })
        .detach();
}

/// The open profile's other slots, newest first: the ones the changes can be saved over.
fn other_slots(session: &Entity<Session>, cx: &App) -> Vec<save::Slot> {
    let session = session.read(cx);
    crate::slot_picker::other_slots(&session.profile().dir, &session.slot().dir)
}

/// Asks which of the profile's other slots to save over, then to confirm it.
fn choose_slot_to_save_over(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let slots = other_slots(&session, cx);
    // While the game runs, the slots it writes itself or has loaded are in the list, but off,
    // saying why.
    let running = running_game(session.read(cx).game());
    let slots: Vec<(save::Slot, Option<SharedString>)> = slots
        .into_iter()
        .map(|slot| {
            let refusal = save_over_refusal(running, &slot.dir, cx);
            (slot, refusal)
        })
        .collect();
    let original = labels::slot_name(cx, session.read(cx).slot());
    let currency = session.read(cx).game().currency_symbol();
    let title = t!(cx, "save-over-pick-title");
    let body = t!(cx, "save-over-pick-body", original = &original);
    let on_pick: crate::slot_picker::OnPick = std::rc::Rc::new(move |slot, name, window, cx| {
        confirm_save_over(session.clone(), slot, name, original.clone(), window, cx);
    });
    crate::slot_picker::pick(slots, currency, title, body, on_pick, window, cx);
}

fn confirm_save_over(
    session: Entity<Session>,
    target: save::Slot,
    target_name: SharedString,
    original: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let session = session.clone();
        let target = target.clone();
        let target_name = target_name.clone();
        alert
            .title(t!(cx, "save-over-confirm-title", name = &target_name))
            .description(t!(
                cx,
                "save-over-confirm-body",
                name = &target_name,
                original = &original
            ))
            // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
            .footer(crate::ui::confirm_footer(
                t!(cx, "save-over-confirm"),
                crate::ui::Tone::Main,
                cx,
            ))
            .on_ok(move |_, window, cx| {
                start_save_over(
                    session.clone(),
                    target.clone(),
                    target_name.clone(),
                    window,
                    cx,
                );
                true
            })
    });
}

/// Writes the session's changes over another slot of the profile (backed up first); the open
/// slot stays as it was, and the editor carries on with the other one.
fn start_save_over(
    session: Entity<Session>,
    target: save::Slot,
    target_name: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let slot = match session.read(cx).prepared() {
        Ok(slot) => slot,
        Err(error) => {
            window.push_notification(
                crate::report::error_notification(
                    t!(cx, "save-prepare-failed"),
                    &error,
                    "Couldn't prepare a save",
                ),
                cx,
            );
            return;
        }
    };
    let Some(backups_root) = backups_root(cx) else {
        window.push_notification(
            Notification::new()
                .with_type(NotificationType::Error)
                .title(t!(cx, "save-failed", name = &target_name))
                .message(t!(cx, "save-over-no-backups")),
            cx,
        );
        return;
    };
    let is_cloud = session.read(cx).profile().location == save::Location::SteamCloud;
    let (game, original_name, profile, profile_dir, profile_folder) = {
        let session = session.read(cx);
        (
            session.game(),
            labels::slot_name(cx, session.slot()),
            session.prepared_profile(),
            session.profile().dir.clone(),
            session.profile_folder(),
        )
    };
    session.update(cx, |session, cx| session.set_saving(true, cx));
    let dir = target.dir.clone();
    window
        .spawn(cx, async move |cx| {
            let result = cx
                .background_spawn(async move {
                    // Checked again here: the game may have started since the dialog opened.
                    refuse_while_running(game, is_cloud, &profile)?;
                    save::save_over(game, &slot, &dir, &backups_root, &profile_folder)?;
                    let written = save::load(&dir)?;
                    // The company's name is the profile's, so it's written for this one too.
                    let profile =
                        write_profile(game, &profile_dir, profile, &backups_root, &profile_folder);
                    Ok::<_, save::Error>((dir, written, profile))
                })
                .await;
            let _ = cx.update(|window, cx| match result {
                Ok((dir, written, profile)) => {
                    let profile_written = report_profile(profile, window, cx);
                    session.update(cx, |session, cx| {
                        session.moved_to(dir, written, profile_written, cx)
                    });
                    window.push_notification(
                        Notification::new()
                            .with_type(NotificationType::Success)
                            .title(t!(cx, "saved-over-title", name = &target_name))
                            .message(t!(cx, "saved-over-body", original = &original_name)),
                        cx,
                    );
                    crate::support::after_save(window, cx);
                }
                Err(error) => {
                    session.update(cx, |session, cx| session.set_saving(false, cx));
                    window.push_notification(
                        crate::report::error_notification(
                            t!(cx, "save-failed", name = &target_name),
                            &error,
                            "Couldn't save",
                        ),
                        cx,
                    );
                }
            });
        })
        .detach();
}

/// Asks before restoring a backup (what's in the slot now is backed up first, and unsaved changes
/// are dropped), then restores it in the background and opens the slot again.
fn confirm_restore(
    workspace: gpui_kit::WeakEntity<Workspace>,
    session: Entity<Session>,
    backup: save::Backup,
    window: &mut Window,
    cx: &mut App,
) {
    let (name, changes) = {
        let session = session.read(cx);
        (
            labels::slot_name(cx, session.slot()),
            session.change_count(),
        )
    };
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let workspace = workspace.clone();
        let session = session.clone();
        let backup = backup.clone();
        alert
            .title(t!(cx, "restore-title", name = &name))
            .description(t!(cx, "restore-body", changes = changes))
            // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
            .footer(crate::ui::confirm_footer(
                t!(cx, "backup-restore"),
                crate::ui::Tone::Main,
                cx,
            ))
            .on_ok(move |_, window, cx| {
                start_restore(
                    workspace.clone(),
                    session.clone(),
                    backup.clone(),
                    window,
                    cx,
                );
                true
            })
    });
}

fn start_restore(
    workspace: gpui_kit::WeakEntity<Workspace>,
    session: Entity<Session>,
    backup: save::Backup,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(root) = backups_root(cx) else {
        return;
    };
    let is_cloud = session.read(cx).profile().location == save::Location::SteamCloud;
    let (game, profile_folder, slot_dir, name) = {
        let session = session.read(cx);
        (
            session.game(),
            session.profile_folder(),
            session.slot().dir.clone(),
            labels::slot_name(cx, session.slot()),
        )
    };
    window
        .spawn(cx, async move |cx| {
            let result = cx
                .background_spawn(async move {
                    refuse_while_running(game, is_cloud, &None)?;
                    save::restore(game, &backup, &slot_dir, &root, &profile_folder)
                })
                .await;
            let _ = cx.update(|window, cx| match result {
                Ok(_) => {
                    window.close_sheet(cx);
                    let _ = workspace.update(cx, |workspace, cx| workspace.reopen(window, cx));
                    window.push_notification(
                        Notification::new()
                            .with_type(NotificationType::Success)
                            .title(t!(cx, "restored-title", name = &name))
                            .message(t!(cx, "restored-body")),
                        cx,
                    );
                }
                Err(error) => window.push_notification(
                    crate::report::error_notification(
                        t!(cx, "restore-failed", name = &name),
                        &error,
                        "Couldn't restore a backup",
                    ),
                    cx,
                ),
            });
        })
        .detach();
}

/// Where backups go: a folder of the editor's own in the folder the player chose in Settings
/// (`backups_in`), or else in the app's own data folder (outside the game's folders, which Steam
/// Cloud uploads).
pub(crate) fn backups_root(cx: &App) -> Option<PathBuf> {
    crate::settings::get(cx)
        .backups_dir
        .map(|chosen| backups_in(&chosen))
        .or_else(default_backups_root)
}

/// The folder backups go in when the player chose `chosen`: never `chosen` itself, which may be a
/// drive or Documents with the player's own files in it, but a folder of the editor's own inside
/// it (`D:\Truck Save Editor backups`), so listing and moving backups only ever touch backups.
/// Picking that folder itself means it, not one more inside it. The name is a path, so it's
/// the same in every language.
pub(crate) fn backups_in(chosen: &std::path::Path) -> PathBuf {
    let name = format!("{APP_NAME} backups");
    if chosen
        .file_name()
        .is_some_and(|folder| folder.to_string_lossy().eq_ignore_ascii_case(&name))
    {
        chosen.to_path_buf()
    } else {
        chosen.join(name)
    }
}

/// The backups folder when the player hasn't chosen one: `backups` in the app's data folder
/// (`%AppData%\Truck Save Editor\backups` on Windows).
pub(crate) fn default_backups_root() -> Option<PathBuf> {
    dirs::data_dir().map(|dir| dir.join(APP_NAME).join("backups"))
}

/// Development builds only: `TSE_PAGE=fleet` opens that page on launch, so a screenshot can show
/// any page without clicking. Release builds always open on Overview.
fn dev_start_page() -> Option<Page> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let wanted = std::env::var("TSE_PAGE").ok()?.to_lowercase();
    Page::ALL.into_iter().find(|page| page.slug() == wanted)
}

/// Development builds only: `TSE_SLOT=<slot folder>` opens that slot on launch. Point it at a copy
/// (like `fixtures/ets2/autosave`), never at the live save folder. The profile is named by its
/// folder (`4C656F6E` → Leon) when that's a profile's name in hex, as for the demo profile the
/// screenshots are taken with (`scripts/screenshots.sh`).
fn dev_start_slot() -> Option<(Profile, Slot)> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let dir = PathBuf::from(std::env::var_os("TSE_SLOT")?);
    let folder = dir.file_name()?.to_string_lossy().into_owned();
    let info = std::fs::read(dir.join("info.sii"))
        .ok()
        .and_then(|bytes| sii_info(&bytes))
        .unwrap_or_default();
    let profile_dir = dir
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or(&dir)
        .to_path_buf();
    let name = profile_dir
        .file_name()
        .and_then(|folder| save::decode_profile_folder(&folder.to_string_lossy()))
        .unwrap_or_else(|| "Development copy".to_string());
    // `TSE_GAME=ats` for an American Truck Simulator save (the folder doesn't say which game).
    let game = match std::env::var("TSE_GAME").as_deref() {
        Ok("ats") => save::Game::Ats,
        _ => save::Game::Ets2,
    };
    let profile = Profile {
        game,
        name,
        dir: profile_dir,
        location: save::Location::Local,
        last_saved: None,
    };
    let slot = Slot {
        kind: save::SlotKind::Other,
        modified: None,
        folder,
        info,
        dir,
    };
    Some((profile, slot))
}

fn sii_info(bytes: &[u8]) -> Option<save::SlotInfo> {
    save::read_info(bytes)
}

/// "Update to 0.2.0…", when a newer version is out that the player hasn't skipped: opens the
/// dialog about it (Download…, Remind me later, Skip this version). On the pages' icon line, with
/// an outline and the theme's main colour on its icon, so it stands out from the rows around it.
fn update_notice(cx: &App) -> Option<impl IntoElement> {
    let (version, _) = crate::updates::reminder(cx)?;
    Some(
        h_flex().pb_1().child(
            crate::ui::button("update-available")
                .outline()
                .small()
                .icon(Icon::new(IconName::ArrowDown).text_color(cx.theme().primary))
                .label(t!(cx, "updates-sidebar", version = version))
                .on_click(|_, window, cx| crate::updates::open_dialog(window, cx)),
        ),
    )
}

/// The tag beside a sidebar entry that's new.
fn new_tag(cx: &App) -> impl IntoElement {
    Tag::primary()
        .outline()
        .small()
        .child(t!(cx, "sidebar-new"))
}

#[cfg(test)]
mod tests {
    use super::RunningGame;

    fn running(
        is_running: bool,
        is_games_own_slot: bool,
        has_profile_changes: bool,
    ) -> RunningGame {
        RunningGame {
            is_running,
            is_games_own_slot,
            has_profile_changes,
            is_cloud: false,
            has_slot_loaded: false,
            has_changed_on_disk: false,
        }
    }

    #[test]
    fn a_closed_game_blocks_nothing() {
        for (own, profile) in [(false, false), (true, false), (false, true), (true, true)] {
            let closed = running(false, own, profile);
            assert!(!closed.blocks_all() && !closed.blocks_this_slot());
        }
    }

    #[test]
    fn a_running_game_blocks_only_what_it_writes_itself() {
        // The player's own slot, no profile changes: saved while the game runs.
        let own = running(true, false, false);
        assert!(!own.blocks_this_slot() && !own.blocks_all());
        // An autosave: not this slot, but another of the player's can still be saved over.
        let autosave = running(true, true, false);
        assert!(autosave.blocks_this_slot() && !autosave.blocks_all());
        // Profile changes: nothing, since they go with every way of saving.
        let profile = running(true, false, true);
        assert!(profile.blocks_this_slot() && profile.blocks_all());
    }

    #[test]
    fn a_running_game_blocks_every_save_in_steam_cloud() {
        let cloud = RunningGame {
            is_cloud: true,
            ..running(true, false, false)
        };
        assert!(cloud.blocks_all() && cloud.blocks_this_slot());
        // With the game closed, Steam Cloud is no reason to wait.
        let closed = RunningGame {
            is_running: false,
            ..cloud
        };
        assert!(!closed.blocks_all() && !closed.blocks_this_slot());
    }

    #[test]
    fn a_save_the_game_has_loaded_waits_for_it_to_save_again() {
        let loaded = RunningGame {
            has_slot_loaded: true,
            ..running(true, false, false)
        };
        // Not this slot, but another the game hasn't loaded can still be saved over.
        assert!(loaded.blocks_this_slot() && !loaded.blocks_all());
    }

    #[test]
    fn a_save_changed_on_disk_blocks_everything_even_with_the_game_closed() {
        for is_running in [false, true] {
            let changed = RunningGame {
                has_changed_on_disk: true,
                ..running(is_running, false, false)
            };
            assert!(changed.blocks_all() && changed.blocks_this_slot() && changed.has_note());
        }
    }
}
