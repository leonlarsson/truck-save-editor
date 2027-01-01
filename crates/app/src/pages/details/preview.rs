//! A truck, coach or trailer in 3D, at the top of its panel: the game's own models, put together
//! from the vehicle's parts and drawn by the `model3d` crate. It follows the session's preview of
//! the save, so a new colour or part shows at once. Dragging, or the arrow keys, turn it, and the
//! wheel zooms: in the panel only once it's been clicked, so it doesn't stop the panel scrolling.
//! `open_large` shows it nearly as large as the window.
//!
//! Reading, putting together and drawing all run in the background: one at a time, the newest
//! wanted last, so a fast drag never piles up work.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, WindowExt as _, button::ButtonGroup, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AppContext as _, Bounds, Context, DispatchPhase, Entity, FocusHandle, HitboxBehavior,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement as _, Pixels, Point, Render,
    RenderImage, ScrollEvent, SharedString, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Subscription, Task, Window, canvas, div, img, px, rems,
};
use model3d::{Library, Paint, Scene, View};
use save::VehicleAccessory;

use crate::game_data;
use crate::i18n::t;
use crate::session::Session;
use crate::ui::{FocusRoom as _, Tip as _, to_rgb8};

/// How far a pixel of dragging, a press of an arrow key and a press of a zoom button go.
const TURN_PER_PIXEL: f32 = 0.011;
const TURN_PER_KEY: f32 = 0.2;
const ZOOM_STEP: f32 = 1.25;
/// How much a pixel of scrolling zooms (a notch of a wheel is about 60), and how long after the
/// last of it the picture is drawn finely.
/// The most pixels drawn while it moves: more would show as jerks on a large screen.
const MOVING_PIXELS: f32 = 1_200_000.0;

const ZOOM_PER_PIXEL: f32 = 0.0025;
const SCROLL_SETTLES: Duration = Duration::from_millis(180);

/// Where a vehicle is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// At the top of its panel, which scrolls.
    Panel,
    /// In a window of its own, or beside its list of parts.
    Large,
}

/// The game's files as the preview and the list of parts share them. Opened on first use, in the
/// background, and let go of with the panel (the textures take memory).
#[derive(Clone)]
pub struct Models {
    install_dir: PathBuf,
    library: Arc<Mutex<Option<Library>>>,
}

impl Models {
    /// `None` without the game's data.
    pub fn new(cx: &gpui_kit::App) -> Option<Self> {
        Some(Self {
            install_dir: game_data::install_dir(cx)?,
            library: Arc::default(),
        })
    }

    /// Runs something with the files. Slow: only in the background.
    pub fn with<T>(&self, work: impl FnOnce(&mut Library) -> T) -> T {
        // A panic while reading leaves nothing half done that matters: what was read stays good.
        let mut library = self.library.lock().unwrap_or_else(PoisonError::into_inner);
        work(library.get_or_insert_with(|| Library::open(&self.install_dir)))
    }
}

/// What a picture was drawn for.
#[derive(Clone, PartialEq)]
struct Look {
    /// Counts the scenes and paints made, so a picture of an earlier one is drawn again.
    version: u64,
    view: View,
    size: (usize, usize),
    background: [u8; 3],
    is_smooth: bool,
}

/// A vehicle put together, in its paint.
#[derive(Clone)]
struct Built {
    scene: Arc<Scene>,
    /// Each vehicle's: a trailer's, then those of the ones it pulls.
    paint: Arc<[Paint]>,
}

pub struct VehiclePreview {
    session: Entity<Session>,
    vehicle: String,
    place: Place,
    models: Option<Models>,
    /// The parts and paint `built` was made from (or is being made from).
    parts: Vec<Vec<VehicleAccessory>>,
    paint: Vec<Option<save::Paint>>,
    built: Option<Built>,
    /// In a panel: the picture was clicked and the pointer hasn't left it, so the wheel zooms.
    takes_wheel: bool,
    version: u64,
    is_building: bool,
    /// The save changed while building: build again after.
    is_stale: bool,
    view: View,
    /// Where a drag started, and the view then.
    drag: Option<(Point<Pixels>, View)>,
    /// Runs while the wheel is zooming, and a moment after.
    scrolling: Option<Task<()>>,
    picture: Option<Arc<RenderImage>>,
    /// What the picture was drawn for.
    drawn: Option<Look>,
    /// The one being drawn, and whether it still is wanted: unset to give it up.
    drawing: Option<(Look, Arc<AtomicBool>)>,
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
    focus: FocusHandle,
    /// How tall it's shown.
    height: gpui_kit::DefiniteLength,
    _subscriptions: Vec<Subscription>,
}

impl VehiclePreview {
    pub fn new(
        session: Entity<Session>,
        vehicle: String,
        models: Option<Models>,
        cx: &mut Context<Self>,
    ) -> Self {
        let _subscriptions = vec![
            cx.observe(&session, |this, _, cx| this.build(cx)),
            cx.on_release(|this: &mut Self, cx| {
                if let Some(picture) = this.picture.take() {
                    cx.drop_image(picture, None);
                }
            }),
        ];
        let mut this = Self {
            session,
            vehicle,
            place: Place::Panel,
            models,
            parts: Vec::new(),
            paint: Vec::new(),
            built: None,
            takes_wheel: false,
            version: 0,
            is_building: false,
            is_stale: false,
            view: View::default(),
            drag: None,
            scrolling: None,
            picture: None,
            drawn: None,
            drawing: None,
            area: Rc::default(),
            focus: cx.focus_handle().tab_stop(true),
            height: rems(15.).into(),
            _subscriptions,
        };
        this.build(cx);
        this
    }

    /// For a window with room for it: the wheel zooms without a click first.
    pub fn large(mut self) -> Self {
        self.place = Place::Large;
        self
    }

    /// The same vehicle from the same side, for a larger window: already put together, so it
    /// shows at once.
    fn larger(&self, cx: &mut Context<Self>) -> Self {
        let (session, vehicle) = (self.session.clone(), self.vehicle.clone());
        let mut larger = Self::new(session, vehicle, None, cx).large();
        larger.models = self.models.clone();
        larger.parts = self.parts.clone();
        larger.paint = self.paint.clone();
        larger.built = self.built.clone();
        larger.view = self.view;
        larger.build(cx);
        larger
    }

    /// Puts the vehicle together as the save has it now, when its parts or paint changed.
    fn build(&mut self, cx: &mut Context<Self>) {
        let Some(models) = self.models.clone() else {
            return;
        };
        if self.is_building {
            self.is_stale = true;
            return;
        }
        let preview = self.session.read(cx).preview();
        // A trailer comes with the ones it pulls, each with its own parts and paint.
        let mut row = save::trailer_chain(&preview, &self.vehicle);
        if row.is_empty() {
            // A truck or a coach.
            row.push(self.vehicle.clone());
        }
        let parts: Vec<_> = row
            .iter()
            .map(|id| save::vehicle_accessories(&preview, id))
            .collect();
        let paint: Vec<_> = row
            .iter()
            .map(|id| save::vehicle_paint(&preview, id))
            .collect();
        // A new colour leaves the truck as it's put together: only its paint is made again.
        let scene = self
            .built
            .as_ref()
            .filter(|_| parts == self.parts)
            .map(|built| built.scene.clone());
        if scene.is_some() && paint == self.paint {
            return;
        }
        self.parts = parts.clone();
        self.paint = paint.clone();
        self.is_building = true;
        cx.spawn(async move |this, cx| {
            let built = cx
                .background_spawn(async move {
                    models.with(|library| Built {
                        scene: scene
                            .unwrap_or_else(|| Arc::new(Scene::assemble_row(library, &parts))),
                        paint: paint
                            .iter()
                            .map(|paint| Paint::new(library, paint.as_ref()))
                            .collect(),
                    })
                })
                .await;
            // The panel may have been closed meanwhile.
            let _ = this.update(cx, |this, cx| {
                this.built = Some(built);
                this.version += 1;
                this.is_building = false;
                if std::mem::take(&mut this.is_stale) {
                    this.build(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Draws the picture wanted now, unless it's the one there is or another is being drawn (when
    /// that's done, this is asked again).
    fn draw(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(built), Some(area)) = (&self.built, self.area.get()) else {
            return;
        };
        if built.scene.is_empty() {
            return;
        }
        // Quicker and coarser while it's being turned or zoomed.
        let is_smooth = self.drag.is_none() && self.scrolling.is_none();
        let scale = window.scale_factor();
        let shown = f32::from(area.size.width) * f32::from(area.size.height) * scale * scale;
        let scale = match is_smooth {
            true => scale,
            false => scale * (MOVING_PIXELS / shown.max(1.0)).sqrt().min(1.0),
        };
        let pixels = |length: Pixels| (f32::from(length) * scale).round() as usize;
        let look = Look {
            version: self.version,
            view: self.view,
            size: (pixels(area.size.width), pixels(area.size.height)),
            background: to_rgb8(cx.theme().muted),
            is_smooth,
        };
        if look.size.0 == 0 || look.size.1 == 0 || self.drawn.as_ref() == Some(&look) {
            return;
        }
        if let Some((drawing, is_wanted)) = &self.drawing {
            // A still picture takes longest, and is no use once the vehicle moves again. One drawn
            // while it moves is shown, or there'd be none until it stopped.
            if drawing.is_smooth && *drawing != look {
                is_wanted.store(false, Ordering::Relaxed);
            }
            return;
        }
        let (scene, paint) = (built.scene.clone(), built.paint.clone());
        let is_wanted = Arc::new(AtomicBool::new(true));
        self.drawing = Some((look.clone(), is_wanted.clone()));
        cx.spawn(async move |this, cx| {
            let wanted = look.clone();
            let picture = cx
                .background_spawn(async move {
                    let (width, height) = look.size;
                    let pixels = scene.draw_while(
                        &paint,
                        &look.view,
                        [width, height],
                        look.background,
                        look.is_smooth,
                        &|| is_wanted.load(Ordering::Relaxed),
                    )?;
                    Some(render_image(width, height, pixels))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.drawing = None;
                // Given up part way: the one wanted now is next.
                let Some(picture) = picture else {
                    cx.notify();
                    return;
                };
                this.drawn = Some(wanted);
                if let Some(picture) = picture
                    && let Some(old) = this.picture.replace(Arc::new(picture))
                {
                    // Each picture is a new one: the one before is done with.
                    cx.drop_image(old, None);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Shows it at another height, from the next time it's drawn.
    pub fn set_height(&mut self, height: Pixels) {
        self.height = height.into();
    }

    fn turn(&mut self, yaw: f32, pitch: f32, cx: &mut Context<Self>) {
        self.view = turned(self.view, yaw, pitch);
        cx.notify();
    }

    fn zoom(&mut self, by: f32, cx: &mut Context<Self>) {
        self.view.zoom = zoomed(self.view.zoom, by);
        cx.notify();
    }

    /// The wheel over the picture. In a panel it scrolls the panel, unless the picture was
    /// clicked first.
    fn scroll(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let is_taken = self.place == Place::Large || self.takes_wheel;
        if !is_taken || self.message(cx).is_some() {
            return;
        }
        cx.stop_propagation();
        let pixels = f32::from(event.delta.pixel_delta(px(20.)).y).clamp(-180.0, 180.0);
        if pixels == 0.0 {
            return;
        }
        self.scrolling = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SCROLL_SETTLES).await;
            let _ = this.update(cx, |this, cx| {
                this.scrolling = None;
                cx.notify();
            });
        }));
        self.zoom((pixels * ZOOM_PER_PIXEL).exp(), cx);
    }

    fn press(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        match event.keystroke.key.as_str() {
            "left" => self.turn(-TURN_PER_KEY, 0.0, cx),
            "right" => self.turn(TURN_PER_KEY, 0.0, cx),
            "up" => self.turn(0.0, TURN_PER_KEY, cx),
            "down" => self.turn(0.0, -TURN_PER_KEY, cx),
            "+" | "=" => self.zoom(ZOOM_STEP, cx),
            "-" => self.zoom(1.0 / ZOOM_STEP, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// What to say in the picture's place, when there's none to show.
    fn message(&self, cx: &gpui_kit::App) -> Option<SharedString> {
        if self.models.is_none() {
            return Some(if game_data::is_loading(cx) {
                t!(cx, "truck-part-loading")
            } else {
                t!(cx, "preview-needs-game")
            });
        }
        match &self.built {
            None => Some(t!(cx, "truck-part-loading")),
            Some(built) if built.scene.is_empty() => Some(t!(cx, "preview-unknown")),
            Some(_) => None,
        }
    }
}

/// A view turned around and tipped, never upside down or from below the ground.
fn turned(view: View, yaw: f32, pitch: f32) -> View {
    View {
        yaw: (view.yaw + yaw).rem_euclid(std::f32::consts::TAU),
        pitch: (view.pitch + pitch).clamp(0.0, 1.3),
        ..view
    }
}

/// Closer or further, never further than the whole vehicle.
fn zoomed(zoom: f32, by: f32) -> f32 {
    (zoom * by).clamp(1.0, 4.0)
}

fn render_image(width: usize, height: usize, pixels: Vec<u8>) -> Option<RenderImage> {
    let (width, height) = (u32::try_from(width).ok()?, u32::try_from(height).ok()?);
    let buffer = image::RgbaImage::from_raw(width, height, pixels)?;
    Some(RenderImage::new(vec![image::Frame::new(buffer)]))
}

impl Render for VehiclePreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The game's data was still being read when the panel opened.
        if self.models.is_none()
            && let Some(models) = Models::new(cx)
        {
            self.models = Some(models);
            self.build(cx);
        }
        self.draw(window, cx);
        let message = self.message(cx);
        let is_shown = message.is_none();
        let missing = self
            .built
            .as_ref()
            .map_or(0, |built| built.scene.missing.len());
        let theme = cx.theme();
        let (muted, ring, border) = (theme.muted_foreground, theme.ring, theme.border);
        let area = self.area.clone();
        let entity = cx.entity().downgrade();
        let wheel = entity.clone();
        let measure = canvas(
            move |bounds, window, cx| {
                // Its size decides the picture's.
                if area.get().map(|area| area.size) != Some(bounds.size) {
                    let _ = entity.update(cx, |_, cx| cx.notify());
                }
                area.set(Some(bounds));
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            // A side panel scrolls in the capture phase, before any `on_scroll` in it is asked: the
            // wheel has to be taken in that phase too, where what's inside goes first.
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && hitbox.should_handle_scroll(window) {
                        let _ = wheel.update(cx, |this, cx| this.scroll(event, cx));
                    }
                });
            },
        );
        let stage = div()
            .id("vehicle-preview")
            .relative()
            .w_full()
            .h(self.height)
            .overflow_hidden()
            .rounded(theme.radius)
            .border_1()
            .border_color(border)
            .bg(theme.muted)
            .child(measure.absolute().size_full())
            .children(message.map(|message| {
                h_flex()
                    .absolute()
                    .size_full()
                    .p_4()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_center()
                    .text_color(muted)
                    .child(message)
            }));
        let stage = if !is_shown {
            stage
        } else {
            stage
                .track_focus(&self.focus)
                .aria_label(t!(cx, "preview-label"))
                .focus_visible(|style| style.border_color(ring))
                .cursor_grab()
                .on_key_down(cx.listener(|this, event, _, cx| this.press(event, cx)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        this.drag = Some((event.position, this.view));
                        this.takes_wheel = true;
                        // For the arrow keys. The panel around it would take the focus for itself
                        // otherwise.
                        this.focus.focus(window, cx);
                        window.prevent_default();
                    }),
                )
                .on_hover(cx.listener(|this, is_over: &bool, _, _| {
                    // Scrolling the panel past the picture never turns into zooming.
                    this.takes_wheel &= *is_over;
                }))
                .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                    let Some((from, start)) = this.drag else {
                        return;
                    };
                    if event.pressed_button != Some(MouseButton::Left) {
                        // Let go outside: the drag is over, and the picture is drawn finely.
                        this.drag = None;
                    } else {
                        let moved = event.position - from;
                        this.view = turned(
                            start,
                            f32::from(moved.x) * TURN_PER_PIXEL,
                            f32::from(moved.y) * TURN_PER_PIXEL,
                        );
                    }
                    cx.notify();
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::let_go))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Self::let_go))
                .children(self.picture.clone().map(|picture| {
                    img(picture)
                        .absolute()
                        .size_full()
                        .object_fit(ObjectFit::Fill)
                }))
                .children((missing > 0).then(|| {
                    // In the picture, where it moves nothing.
                    div()
                        .absolute()
                        .top_2()
                        .left_2()
                        .right_2()
                        .text_xs()
                        .text_color(muted)
                        .child(t!(cx, "preview-missing", count = missing))
                }))
                .children((self.place == Place::Panel).then(|| {
                    div().absolute().left_2().bottom_2().child(
                        crate::ui::button("preview-large")
                            .outline()
                            .xsmall()
                            .icon(Icon::new(IconName::Maximize2))
                            .tip(t!(cx, "preview-large"))
                            .accessibility_label(t!(cx, "preview-large"))
                            .on_click({
                                let preview = cx.entity();
                                move |_, window, cx| open_large(&preview, window, cx)
                            }),
                    )
                }))
                .child(
                    div().absolute().right_2().bottom_2().child(
                        ButtonGroup::new("preview-zoom")
                            .outline()
                            .xsmall()
                            .child(
                                crate::ui::button("preview-zoom-in")
                                    .label("+")
                                    .tip(t!(cx, "map-view-zoom-in"))
                                    .accessibility_label(t!(cx, "map-view-zoom-in")),
                            )
                            .child(
                                crate::ui::button("preview-zoom-out")
                                    .label("−")
                                    .tip(t!(cx, "map-view-zoom-out"))
                                    .accessibility_label(t!(cx, "map-view-zoom-out")),
                            )
                            .on_click(cx.listener(|this, clicked: &Vec<usize>, _, cx| {
                                match clicked.first() {
                                    Some(0) => this.zoom(ZOOM_STEP, cx),
                                    Some(1) => this.zoom(1.0 / ZOOM_STEP, cx),
                                    _ => {}
                                }
                            })),
                    ),
                )
        };
        v_flex()
            .gap_1()
            .child(stage)
            // Always there, so nothing below moves when the picture comes.
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .when(!is_shown, |hint| hint.invisible())
                    .child(match self.place {
                        Place::Panel => t!(cx, "preview-hint"),
                        Place::Large => t!(cx, "preview-hint-large"),
                    }),
            )
    }
}

impl VehiclePreview {
    fn let_go(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            cx.notify();
        }
    }
}

/// Opens a vehicle in 3D over the page, nearly as large as the window, as it's shown in
/// `smaller` now.
pub fn open_large(smaller: &Entity<VehiclePreview>, window: &mut Window, cx: &mut gpui_kit::App) {
    let larger = smaller.update(cx, |smaller, cx| cx.new(|cx| smaller.larger(cx)));
    let name = {
        let preview = larger.read(cx);
        let vehicles = preview.session.read(cx).vehicles();
        vehicles
            .iter()
            .find(|vehicle| vehicle.id == preview.vehicle)
            .and_then(|vehicle| game_data::model_name(cx, vehicle))
    };
    let title = name.map_or_else(|| t!(cx, "preview-title"), SharedString::from);
    let focus = larger.read(cx).focus.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let room = window.viewport_size();
        // Under the title, with the hint below it.
        let height = (room.height - px(190.)).max(px(200.));
        larger.update(cx, |larger, _| larger.set_height(height));
        dialog
            .title(title.clone())
            .margin_top(px(48.))
            .width(room.width - px(64.))
            .child(div().dialog_focus_room().child(larger.clone()))
    });
    // So the arrow keys turn it right away.
    window.defer(cx, move |window, cx| focus.focus(window, cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_goes_around_but_never_under() {
        let view = View {
            yaw: 0.1,
            pitch: 0.2,
            zoom: 2.0,
        };
        let around = turned(view, -0.3, -5.0);
        assert!(around.yaw > 6.0 && around.yaw < std::f32::consts::TAU);
        assert_eq!((around.pitch, around.zoom), (0.0, 2.0));
        assert_eq!(turned(view, 0.0, 9.0).pitch, 1.3);
    }

    #[test]
    fn a_notch_of_the_wheel_zooms_a_little_and_back() {
        let notch = (60.0 * ZOOM_PER_PIXEL).exp();
        let closer = zoomed(2.0, notch);
        assert!(closer > 2.2 && closer < 2.5);
        assert!((zoomed(closer, 1.0 / notch) - 2.0).abs() < 0.001);
        assert_eq!((zoomed(1.0, 0.5), zoomed(4.0, 2.0)), (1.0, 4.0));
    }
}
