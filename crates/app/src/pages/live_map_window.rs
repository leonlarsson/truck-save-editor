//! Live's map in a window of its own: the same map as on Live, following the truck, for a second
//! screen or for a stream to capture (an OBS window capture, say). It has its own settings, in
//! the same menu as Live's: north up, what the map shows, and which of Live's panels sit over it
//! (none at first: the map alone). The zoom buttons, Follow player and the settings show only
//! while the window is in use (it's the active window, or the pointer is over it), so a capture
//! of it while you drive shows just what was chosen. Clicks don't open detail panels here (no
//! room for them), but dragging and the mouse wheel move and zoom the map as on Live.
//!
//! Live opens it (its button beside Follow player, or the palette) and closes it when the save
//! closes. Its panels are Live's own, drawn by the Live page (`LivePage::render_panels`).

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, TitlebarOptions, WeakEntity, Window,
    WindowBounds, WindowOptions, div, px, rems, size,
};

use crate::i18n::t;
use crate::pages::live::{self, LivePage, LiveView};
use crate::pages::map_view::MapView;
use crate::session::Session;
use crate::ui::MapCard;

/// The window's size when it opens: wide, as a stream's picture is. Any size from the smallest
/// up works: the map fills it.
const OPENS_AT: (f32, f32) = (800., 450.);
const SMALLEST: (f32, f32) = (320., 200.);

/// Development builds only: `TSE_MAP_WINDOW_CONTROLS=1` shows the controls whether the window is
/// in use or not, for pictures (a screen with no window manager has no active window).
fn shows_controls_always() -> bool {
    cfg!(debug_assertions) && std::env::var_os("TSE_MAP_WINDOW_CONTROLS").is_some()
}

/// Development builds only: `TSE_MAP_WINDOW_COVERS=1` opens the window at the main window's size
/// (`TSE_WINDOW`), centred as it is, so it covers it and `scripts/drive.sh` takes its picture.
fn size_covering_main() -> Option<gpui_kit::Size<gpui_kit::Pixels>> {
    if !cfg!(debug_assertions) || std::env::var_os("TSE_MAP_WINDOW_COVERS").is_none() {
        return None;
    }
    crate::dev_window_size()
}

/// The map window, as Live keeps it while it's open.
pub struct MapWindow {
    handle: AnyWindowHandle,
    view: WeakEntity<LiveMapWindow>,
}

impl MapWindow {
    /// Opens the window on the map of `session`'s game, the job's city flagged. `None` when the
    /// system won't open another window (said in the log; Live's button just does nothing).
    pub fn open(
        session: Entity<Session>,
        page: WeakEntity<LivePage>,
        destination: Option<String>,
        cx: &mut App,
    ) -> Option<Self> {
        let title = t!(cx, "live-map-window-title", app = crate::APP_NAME);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size_covering_main().unwrap_or(size(px(OPENS_AT.0), px(OPENS_AT.1))),
                cx,
            ))),
            window_min_size: Some(size(px(SMALLEST.0), px(SMALLEST.1))),
            titlebar: Some(TitlebarOptions {
                title: Some(title),
                ..Default::default()
            }),
            ..Default::default()
        };
        // `open_window` puts the kit's `Root` around the view, which draws its tooltips.
        let opened = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| LiveMapWindow::new(session, page, destination, window, cx))
        });
        match opened {
            Ok((handle, view)) => Some(Self {
                handle,
                view: view.downgrade(),
            }),
            Err(error) => {
                eprintln!("Couldn't open the Live map window: {error}");
                None
            }
        }
    }

    /// Whether the window is still open (the player may have closed it).
    pub fn is_open(&self, cx: &App) -> bool {
        self.view.upgrade().is_some() && cx.windows().contains(&self.handle)
    }

    /// Brings the window to the front.
    pub fn activate(&self, cx: &mut App) {
        let _ = self
            .handle
            .update(cx, |_, window, _| window.activate_window());
    }

    /// Flags the city the job goes to, as on Live.
    pub fn set_destination(&self, city: Option<String>, cx: &mut App) {
        let _ = self.view.update(cx, |view, cx| {
            view.map_view
                .update(cx, |map, cx| map.set_destination(city, cx));
        });
    }

    /// Closes the window (the save it shows was closed).
    pub fn close(&self, cx: &mut App) {
        let _ = self
            .handle
            .update(cx, |_, window, _| window.remove_window());
    }
}

/// The window's content: the map, the panels its settings choose, its controls while in use, and
/// a note when the game isn't heard or the wrong game runs.
pub struct LiveMapWindow {
    session: Entity<Session>,
    /// The Live page, which draws the panels (it's there for as long as the window is: it closes
    /// the window when it goes).
    page: WeakEntity<LivePage>,
    map_view: Entity<MapView>,
    _subscriptions: Vec<Subscription>,
}

impl LiveMapWindow {
    fn new(
        session: Entity<Session>,
        page: WeakEntity<LivePage>,
        destination: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let map_view = cx.new(|cx| {
            let mut map = MapView::new(session.clone(), cx)
                .bare()
                .without_panels()
                .logged_as("map window");
            map.follow_live(true, cx);
            map.set_destination(destination, cx);
            live::apply_settings(&mut map, LiveView::Window, cx);
            map
        });
        let _subscriptions = vec![
            // The game says something new: the notes may change (the map redraws by itself).
            crate::live::observe(cx),
            // Follow player says whether the map still follows (dragging lets go).
            cx.observe(&map_view, |_, _, cx| cx.notify()),
            // Its settings changed (in its menu): the map shows them.
            cx.observe_global::<crate::settings::Settings>(|this, cx| {
                this.map_view.update(cx, |map, cx| {
                    live::apply_settings(map, LiveView::Window, cx)
                });
            }),
            // The controls show while the window is in use (hovering redraws it already).
            cx.observe_window_activation(window, |_, _, cx| cx.notify()),
        ];
        Self {
            session,
            page,
            map_view,
            _subscriptions,
        }
    }
}

impl Render for LiveMapWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The colours copied out: drawing the panels below needs `cx` to itself.
        let (background, foreground) = (cx.theme().background, cx.theme().foreground);
        let snapshot = crate::live::snapshot(cx);
        // Not heard: the map has no truck to follow. The wrong game: the map has no position on
        // it. Either way said on the map, as Live says it.
        let note = match &snapshot {
            None => Some(t!(cx, "live-map-window-waiting")),
            Some(snapshot) => {
                let running = crate::live::game_of(snapshot);
                let open = self.session.read(cx).game();
                (running != open).then(|| {
                    t!(
                        cx,
                        "live-other-game",
                        running = running.name(),
                        open = open.name()
                    )
                })
            }
        };
        // In use: the active window, or the pointer over it. Not while a stream captures it from
        // behind the game.
        let is_in_use =
            window.is_window_active() || window.is_window_hovered() || shows_controls_always();
        let has_position = snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.has_position);
        // The controls while in use: zoom, Follow player, and the window's own settings.
        let controls = is_in_use.then(|| {
            MapCard::new()
                .px_3()
                .py_2()
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(live::map_controls(&self.map_view, has_position, cx))
                        .child(live::settings_menu(LiveView::Window, cx)),
                )
                .into_any_element()
        });
        // The panels its settings choose, drawn by Live as on its page. Without a game, the
        // controls alone.
        let panels = match &snapshot {
            Some(snapshot) => self
                .page
                .update(cx, |page, cx| {
                    page.render_panels(LiveView::Window, snapshot, controls, cx)
                })
                .unwrap_or_default(),
            None => controls
                .map(|controls| {
                    v_flex()
                        .absolute()
                        .top(px(16.))
                        .right(px(16.))
                        .child(controls)
                        .into_any_element()
                })
                .into_iter()
                .collect(),
        };
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(background)
            .text_color(foreground)
            .child(div().absolute().inset_0().child(self.map_view.clone()))
            .children(note.map(|note| {
                div()
                    .absolute()
                    .left(px(16.))
                    .right(px(16.))
                    .bottom(px(16.))
                    .child(
                        MapCard::new()
                            .max_w(rems(26.))
                            .child(div().text_sm().child(note)),
                    )
            }))
            .children(panels)
    }
}
