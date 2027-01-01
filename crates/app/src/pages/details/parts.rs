//! A truck's or coach's parts, in a window of their own: the vehicle in 3D on the left, and on
//! the right, one area at a time (bumpers, lights, wheels), every slot with its name, its part's
//! picture and a list of the parts that fit there. The game has names and pictures for its parts
//! but none for the slots: those are the editor's own (`labels::part_slot_name`).
//!
//! Only what fits is offered (`model3d::Workshop`), from the base game and the DLCs the save was
//! made with. Where a part brings others along (a bumper its fenders), all of it is one change.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use gamedata::{GameIcon, MountedPart};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, WindowExt as _, h_flex,
    select::{SearchableVec, SelectEvent, SelectItem, SelectState},
    v_flex,
};
use gpui_kit::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    px, rems,
};
use model3d::{Scene, Workshop};
use save::VehicleAccessory;

use super::preview::{Models, VehiclePreview};
use crate::game_data;
use crate::i18n::t;
use crate::labels::{PartArea, part_area, part_slot_name};
use crate::session::Session;
use crate::ui::{FocusRoom as _, GameIconView};

/// The value of the list's "None".
const NOTHING: &str = "";

/// What the background reads for the vehicle's parts as they are.
struct Stock {
    workshop: Workshop,
    /// The vehicle's parts now, with their definitions.
    worn: Vec<MountedPart>,
    /// A picture for every slot: its part's, or one that could go there.
    pictures: HashMap<String, Arc<GameIcon>>,
    /// The DLCs' names, by id.
    dlc_names: HashMap<String, String>,
}

/// One slot of the area shown.
struct SlotRow {
    slot: String,
    select: Entity<SelectState<SearchableVec<PartOption>>>,
    _subscription: Subscription,
}

#[derive(Clone)]
struct PartOption {
    path: SharedString,
    title: SharedString,
}

impl SelectItem for PartOption {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.title.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.path
    }
}

#[derive(Clone)]
struct AreaOption(PartArea, SharedString);

impl SelectItem for AreaOption {
    type Value = PartArea;

    fn title(&self) -> SharedString {
        self.1.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

pub struct PartsWindow {
    session: Entity<Session>,
    vehicle: String,
    models: Models,
    preview: Entity<VehiclePreview>,
    /// The parts `stock` was read for (or is being read for).
    parts: Vec<VehicleAccessory>,
    stock: Option<Stock>,
    is_reading: bool,
    is_stale: bool,
    area: PartArea,
    areas: Entity<SelectState<SearchableVec<AreaOption>>>,
    rows: Vec<SlotRow>,
    /// Every slot that has had a row: it keeps it, so none disappears as its part is chosen.
    shown: HashSet<String>,
    /// The DLCs with more parts for the area shown that the save doesn't have.
    other_dlcs: Vec<String>,
    /// The rows are for earlier parts, or another area.
    needs_rows: bool,
    /// A part to put on once the parts are read (`r_grill/shape1`), for the development script.
    wanted: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl PartsWindow {
    fn new(
        session: Entity<Session>,
        vehicle: String,
        models: Models,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let preview = {
            let (session, vehicle, models) = (session.clone(), vehicle.clone(), models.clone());
            cx.new(|cx| VehiclePreview::new(session, vehicle, Some(models), cx).large())
        };
        let areas = cx.new(|cx| SelectState::new(SearchableVec::new(Vec::new()), None, window, cx));
        let _subscriptions = vec![
            cx.observe(&session, |this, _, cx| this.read(cx)),
            cx.subscribe(
                &areas,
                |this, _, event: &SelectEvent<SearchableVec<AreaOption>>, cx| {
                    if let SelectEvent::Confirm(Some(area)) = event {
                        this.area = *area;
                        this.needs_rows = true;
                        cx.notify();
                    }
                },
            ),
        ];
        let mut this = Self {
            session,
            vehicle,
            models,
            preview,
            parts: Vec::new(),
            stock: None,
            is_reading: false,
            is_stale: false,
            area: PartArea::Bumpers,
            areas,
            rows: Vec::new(),
            shown: HashSet::new(),
            other_dlcs: Vec::new(),
            needs_rows: false,
            wanted: None,
            _subscriptions,
        };
        this.read(cx);
        this
    }

    /// Reads what fits the vehicle as it is now, when its parts changed.
    fn read(&mut self, cx: &mut Context<Self>) {
        if self.is_reading {
            self.is_stale = true;
            return;
        }
        let parts = save::vehicle_accessories(&self.session.read(cx).preview(), &self.vehicle);
        if self.stock.is_some() && parts == self.parts {
            return;
        }
        self.parts = parts.clone();
        self.is_reading = true;
        let models = self.models.clone();
        cx.spawn(async move |this, cx| {
            let stock = cx
                .background_spawn(async move {
                    models.with(|library| {
                        let scene = Scene::assemble(library, &parts);
                        let workshop = Workshop::read(library, &parts, &scene);
                        let worn = model3d::worn_parts(library, &parts);
                        let pictures = workshop
                            .slots()
                            .iter()
                            .filter_map(|slot| {
                                let now = worn.iter().find(|part| part.slot == *slot);
                                let icon = match now {
                                    Some(part) => part.definition.icon.clone(),
                                    None => workshop.example(slot)?.definition.icon.clone(),
                                };
                                let icon = library.part_icon(&icon)?;
                                Some((slot.clone(), Arc::new(icon)))
                            })
                            .collect();
                        Stock {
                            workshop,
                            worn,
                            pictures,
                            dlc_names: library.dlc_names(),
                        }
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                // The names, for the changes listed before saving.
                let worn = stock.worn.iter().map(|part| (&part.path, &part.definition));
                let others = stock.workshop.parts();
                let others = others.iter().map(|part| (&part.path, &part.definition));
                game_data::remember_accessories(
                    cx,
                    worn.chain(others)
                        .map(|(path, part)| (path.clone(), part.name.clone())),
                );
                this.stock = Some(stock);
                this.needs_rows = true;
                this.is_reading = false;
                if std::mem::take(&mut this.is_stale) {
                    this.read(cx);
                } else {
                    this.put_on_wanted(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Puts a part in a slot, or empties it, with what has to change along.
    fn choose(&mut self, slot: &str, path: &str, cx: &mut Context<Self>) {
        let Some(stock) = self.stock.as_ref().filter(|_| !self.is_reading) else {
            return;
        };
        let session = self.session.read(cx);
        let is_allowed = |dlc: Option<&str>| session.has_dlc(dlc);
        let mut changes: Vec<(String, Option<MountedPart>)> = Vec::new();
        if path == NOTHING {
            if !stock.workshop.can_be_empty(&stock.worn, slot) {
                return;
            }
            changes.push((slot.to_string(), None));
        } else {
            let choices = stock.workshop.choices(&stock.worn, slot, &is_allowed);
            let Some(choice) = choices.into_iter().find(|choice| choice.part.path == path) else {
                return;
            };
            let chosen = MountedPart {
                slot: slot.to_string(),
                path: choice.part.path.clone(),
                definition: choice.part.definition.clone(),
            };
            for part in std::iter::once(chosen).chain(choice.also) {
                changes.push((part.slot.clone(), Some(part)));
            }
        }
        let vehicle = self.vehicle.clone();
        let models = self.models.clone();
        cx.spawn(async move |this, cx| {
            // A new part's mounting points say what stays of what was on the one before.
            let edits: Vec<save::VehicleEdit> = cx
                .background_spawn(async move {
                    models.with(|library| {
                        changes
                            .into_iter()
                            .map(|(slot, part)| save::VehicleEdit::Accessory {
                                vehicle: vehicle.clone(),
                                slot,
                                part: part.map(|part| save::NewAccessory {
                                    mounts: library.mounts(&part.definition),
                                    price: part.definition.price,
                                    data_path: part.path,
                                }),
                            })
                            .collect()
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.session
                    .update(cx, |session, cx| session.edit_accessories(edits, cx));
            });
        })
        .detach();
    }

    /// The areas this vehicle has slots in, in the order they're listed.
    fn slots_by_area(&self) -> BTreeMap<PartArea, Vec<String>> {
        let mut areas: BTreeMap<PartArea, Vec<String>> = BTreeMap::new();
        for slot in self.stock.iter().flat_map(|stock| stock.workshop.slots()) {
            areas.entry(part_area(slot)).or_default().push(slot.clone());
        }
        areas
    }

    /// Makes the rows of the area shown, for the parts as they are.
    fn fill_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.needs_rows) {
            return;
        }
        let areas = self.slots_by_area();
        if !areas.contains_key(&self.area)
            && let Some(first) = areas.keys().next()
        {
            self.area = *first;
        }
        let options: Vec<AreaOption> = areas
            .keys()
            .map(|area| AreaOption(*area, crate::labels::part_area_name(cx, *area)))
            .collect();
        let area = self.area;
        self.areas.update(cx, |select, cx| {
            select.set_items(SearchableVec::new(options), window, cx);
            select.set_selected_value(&area, window, cx);
        });

        let mut rows = Vec::new();
        for slot in areas.get(&self.area).into_iter().flatten() {
            let Some((options, selected)) = self.options(slot, cx) else {
                continue;
            };
            let select = cx.new(|cx| {
                let mut select = SelectState::new(SearchableVec::new(options), None, window, cx)
                    .searchable(true);
                if let Some(selected) = &selected {
                    select.set_selected_value(selected, window, cx);
                }
                select
            });
            let chosen = slot.clone();
            let _subscription = cx.subscribe(
                &select,
                move |this, _, event: &SelectEvent<SearchableVec<PartOption>>, cx| {
                    if let SelectEvent::Confirm(Some(path)) = event {
                        this.choose(&chosen, path, cx);
                    }
                },
            );
            rows.push(SlotRow {
                slot: slot.to_string(),
                select,
                _subscription,
            });
        }
        self.shown.extend(rows.iter().map(|row| row.slot.clone()));
        self.rows = rows;
        let slots = areas.get(&self.area).map(Vec::as_slice).unwrap_or_default();
        self.other_dlcs = self.dlcs_not_in_save(slots, cx);
    }

    /// The names of the DLCs whose parts would fit these slots, but that the save doesn't have.
    fn dlcs_not_in_save(&self, slots: &[String], cx: &gpui_kit::App) -> Vec<String> {
        let Some(stock) = &self.stock else {
            return Vec::new();
        };
        let session = self.session.read(cx);
        let mut names: Vec<String> = slots
            .iter()
            .flat_map(|slot| stock.workshop.choices(&stock.worn, slot, &|_| true))
            .filter_map(|choice| choice.part.dlc.as_deref())
            .filter(|dlc| !session.has_dlc(Some(dlc)))
            .map(|dlc| stock.dlc_names.get(dlc).map_or(dlc, String::as_str))
            .map(str::to_string)
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Puts on the part the development script asked for, and shows its area.
    fn put_on_wanted(&mut self, cx: &mut Context<Self>) {
        let Some(wanted) = self.wanted.take() else {
            return;
        };
        let (slot, _) = wanted.split_once('/').unwrap_or((&wanted, ""));
        self.area = part_area(slot);
        let parts = self.stock.iter().flat_map(|stock| stock.workshop.parts());
        let end = format!("/{wanted}.sii");
        let path = parts
            .map(|part| part.path.clone())
            .find(|path| path.ends_with(&end));
        match path {
            Some(path) => self.choose(slot, &path, cx),
            None => eprintln!("TSE_SCRIPT: no part is {wanted}"),
        }
    }

    /// A slot's list: what fits, and the one on now. `None` for a slot with nothing to offer (every part of it from a DLC the save doesn't have).
    fn options(
        &self,
        slot: &str,
        cx: &gpui_kit::App,
    ) -> Option<(Vec<PartOption>, Option<SharedString>)> {
        let stock = self.stock.as_ref()?;
        let session = self.session.read(cx);
        let now = stock.worn.iter().find(|part| part.slot == slot);
        let choices = stock
            .workshop
            .choices(&stock.worn, slot, &|dlc| session.has_dlc(dlc));
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut options: Vec<PartOption> = choices
            .iter()
            .map(|choice| {
                let name = game_data::accessory_name(cx, &choice.part.path);
                // Some parts share a name (a light bar with and without lights): numbered.
                let times = seen.entry(name.clone()).or_default();
                *times += 1;
                PartOption {
                    path: choice.part.path.clone().into(),
                    title: if *times == 1 {
                        name.into()
                    } else {
                        format!("{name} ({times})").into()
                    },
                }
            })
            .collect();
        let is_only_choice = options.len() == 1 && now.is_some();
        if options.is_empty() && now.is_none() {
            return None;
        }
        if now.is_some() && stock.workshop.can_be_empty(&stock.worn, slot) {
            options.insert(
                0,
                PartOption {
                    path: NOTHING.into(),
                    title: t!(cx, "parts-none"),
                },
            );
        } else if is_only_choice && !self.shown.contains(slot) {
            // The one it has, and nothing else: no choice to show.
            return None;
        }
        Some((options, now.map(|part| part.path.clone().into())))
    }
}

impl Render for PartsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.fill_rows(window, cx);
        // As tall as the window leaves room for, so both sides are always in view.
        let height = (window.viewport_size().height - px(260.)).clamp(px(240.), px(560.));
        self.preview
            .update(cx, |preview, _| preview.set_height(height));
        let theme = cx.theme();
        let (muted, radius) = (theme.muted_foreground, theme.radius);
        // Between black and chrome, so both show on it, in light and dark.
        let surface = theme.muted_foreground.opacity(0.45);
        let list = match &self.stock {
            None => v_flex().child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(t!(cx, "truck-part-loading")),
            ),
            Some(stock) => v_flex()
                .gap_2()
                .children(self.rows.iter().map(|row| {
                    let has_part = stock.worn.iter().any(|part| part.slot == row.slot);
                    let picture = stock.pictures.get(&row.slot).cloned();
                    let name = part_slot_name(cx, &row.slot);
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(
                            h_flex()
                                .w(rems(5.))
                                .h(rems(3.))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .overflow_hidden()
                                .rounded(radius)
                                .bg(surface)
                                .children(picture.map(|picture| {
                                    let size = (4.6 / picture.aspect().max(0.1)).min(2.8);
                                    GameIconView::new(picture).size(size).opacity(if has_part {
                                        1.
                                    } else {
                                        0.35
                                    })
                                })),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(div().text_sm().child(name.clone()))
                                .child(
                                    crate::ui::select(&row.select)
                                        .small()
                                        .accessibility_label(name)
                                        .placeholder(t!(cx, "parts-none")),
                                ),
                        )
                }))
                .children((!self.other_dlcs.is_empty()).then(|| {
                    let dlcs = crate::labels::list(cx, &self.other_dlcs);
                    div().pt_1().text_sm().text_color(muted).child(t!(
                        cx,
                        "parts-other-dlcs",
                        dlcs = dlcs
                    ))
                })),
        };
        v_flex().gap_3().dialog_focus_room().child(
            h_flex()
                .gap_4()
                .items_start()
                .child(div().flex_1().min_w_0().child(self.preview.clone()))
                .child(
                    v_flex()
                        .w(rems(21.))
                        .flex_shrink_0()
                        .gap_3()
                        .child(
                            crate::ui::select(&self.areas)
                                .accessibility_label(t!(cx, "parts-area"))
                                .placeholder(t!(cx, "parts-area")),
                        )
                        .child(
                            div()
                                .id("parts-list")
                                .h(height - px(48.))
                                .overflow_y_scroll()
                                .focus_room()
                                .pr_2()
                                .child(list),
                        ),
                ),
        )
    }
}

/// Opens a vehicle's parts over its panel. `wanted` puts a part on right away (`r_grill/shape1`),
/// for the development script.
pub fn open(
    session: Entity<Session>,
    vehicle: String,
    wanted: Option<String>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) {
    let Some(models) = Models::new(cx) else {
        return;
    };
    let name = {
        let vehicles = session.read(cx).vehicles();
        vehicles
            .iter()
            .find(|known| known.id == vehicle)
            .and_then(|vehicle| game_data::model_name(cx, vehicle))
    };
    let title = name.map_or_else(
        || t!(cx, "parts-title"),
        |name| t!(cx, "parts-title-of", name = name),
    );
    let view = cx.new(|cx| {
        let mut view = PartsWindow::new(session, vehicle, models, window, cx);
        view.wanted = wanted;
        view
    });
    window.open_dialog(cx, move |dialog, window, _| {
        let width = (window.viewport_size().width - px(64.)).min(px(1080.));
        dialog.title(title.clone()).width(width).child(view.clone())
    });
}
