//! Add a driver: one of the drivers the save still has for hire (`save::drivers_for_hire`), added
//! to the company when saving, in a garage with a free driver slot, for nothing. The save holds
//! every driver the game will ever offer, so there are only so many: when they've all been added,
//! the panel says so.

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
    button::ButtonVariants as _,
    h_flex,
    notification::{Notification, NotificationType},
    select::{SearchableVec, SelectEvent, SelectState},
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, px, rems,
};
use save::Driver;

use crate::game_data;
use crate::i18n::t;
use crate::session::Session;
use crate::ui::{Choice, DetailChoice, GameIconView};

pub struct HireForm {
    session: Entity<Session>,
    garage: Entity<SelectState<SearchableVec<Choice>>>,
    driver: Entity<SelectState<SearchableVec<DetailChoice>>>,
    /// The garage the panel was opened for (a garage's own panel), chosen from the start.
    for_garage: Option<String>,
    /// Whether the lists have been filled (it needs the window, so on the first draw).
    is_filled: bool,
    _subscriptions: Vec<Subscription>,
}

/// A driver for hire as a choice: how skilled on the first line, in what on the second.
fn driver_choice(cx: &App, driver: &Driver) -> DetailChoice {
    let levels = driver.skills.levels();
    let total: u32 = levels.iter().map(|(_, level)| u32::from(*level)).sum();
    // Each skill the driver has a level in, by the game's name for it, then the hazard classes.
    let mut skills: Vec<String> = levels
        .iter()
        .enumerate()
        .filter(|(_, (_, level))| *level > 0)
        .map(|(index, (_, level))| {
            t!(
                cx,
                "hire-driver-skill",
                skill = crate::labels::skill_name(cx, index),
                level = *level
            )
            .to_string()
        })
        .collect();
    if driver.skills.adr != 0 {
        skills.push(
            t!(
                cx,
                "hire-driver-hazard",
                game = crate::labels::current_game_key(cx),
                classes = crate::labels::adr_summary(cx, driver.skills.adr)
            )
            .to_string(),
        );
    }
    DetailChoice {
        value: driver.id.clone().into(),
        name: t!(
            cx,
            "hire-driver-option",
            levels = total,
            experience = crate::format::thousands(driver.experience)
        ),
        detail: if skills.is_empty() {
            t!(cx, "hire-driver-no-skills")
        } else {
            // A list of separate facts, not a sentence: joined as the tables join them.
            skills.join(" · ").into()
        },
    }
}

impl HireForm {
    fn new(
        session: Entity<Session>,
        for_garage: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let garage = cx.new(|cx| {
            SelectState::new(SearchableVec::new(Vec::new()), None, window, cx).searchable(true)
        });
        let driver = cx.new(|cx| {
            SelectState::new(SearchableVec::new(Vec::new()), None, window, cx).searchable(true)
        });
        // Picking (the only event) changes whether Add can be pressed, and the face shown.
        let _subscriptions = vec![
            cx.subscribe(
                &garage,
                |_, _, _: &SelectEvent<SearchableVec<Choice>>, cx| cx.notify(),
            ),
            cx.subscribe(
                &driver,
                |_, _, _: &SelectEvent<SearchableVec<DetailChoice>>, cx| cx.notify(),
            ),
        ];
        Self {
            session,
            garage,
            driver,
            for_garage,
            is_filled: false,
            _subscriptions,
        }
    }

    /// Fills both lists: the garages with a free driver slot, and the drivers for hire, best
    /// first, with the best one chosen.
    fn fill(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_filled {
            return;
        }
        self.is_filled = true;
        let (targets, drivers) = {
            let session = self.session.read(cx);
            (session.hire_targets(), session.drivers_for_hire())
        };
        let mut garages: Vec<Choice> = targets
            .into_iter()
            .map(|garage| Choice {
                name: game_data::city_name(cx, garage.strip_prefix("garage.").unwrap_or(&garage))
                    .into(),
                value: garage.into(),
            })
            .collect();
        garages.sort_by(|a, b| a.name.cmp(&b.name));
        // The garage asked for, or the only one with room, is chosen already.
        let chosen_garage: Option<SharedString> = self
            .for_garage
            .as_ref()
            .and_then(|asked| garages.iter().find(|garage| garage.value == *asked))
            .or(if garages.len() == 1 {
                garages.first()
            } else {
                None
            })
            .map(|garage| garage.value.clone());
        let choices: Vec<DetailChoice> = drivers
            .iter()
            .map(|driver| driver_choice(cx, driver))
            .collect();
        let best = choices.first().map(|choice| choice.value.clone());
        self.garage.update(cx, |select, cx| {
            select.set_items(SearchableVec::new(garages), window, cx);
            if let Some(garage) = &chosen_garage {
                select.set_selected_value(garage, window, cx);
            }
        });
        self.driver.update(cx, |select, cx| {
            select.set_items(SearchableVec::new(choices), window, cx);
            if let Some(best) = &best {
                select.set_selected_value(best, window, cx);
            }
        });
    }

    /// The driver and garage picked, or why Add can't be pressed yet.
    fn choice(&self, cx: &App) -> Result<(String, String), SharedString> {
        let session = self.session.read(cx);
        if session.drivers_for_hire().is_empty() {
            return Err(t!(cx, "hire-driver-none-left"));
        }
        if session.hire_targets().is_empty() {
            return Err(t!(cx, "hire-driver-no-room"));
        }
        let picked = |value: Option<&SharedString>| value.map(|value| value.to_string());
        let driver = picked(self.driver.read(cx).selected_value());
        let garage = picked(self.garage.read(cx).selected_value());
        match (driver, garage) {
            (Some(driver), Some(garage)) => Ok((driver, garage)),
            _ => Err(t!(cx, "hire-driver-choose")),
        }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok((driver, garage)) = self.choice(cx) else {
            return;
        };
        self.session
            .update(cx, |session, cx| session.hire_driver(&driver, &garage, cx));
        window.close_sheet(cx);
        window.push_notification(
            Notification::new()
                .with_type(NotificationType::Success)
                .title(t!(cx, "hire-driver-added")),
            cx,
        );
    }
}

impl Render for HireForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.fill(window, cx);
        let choice = self.choice(cx);
        let why_not = choice.as_ref().err().cloned();
        // The picked driver's face, as the game shows it (none without the game's data).
        let picked_driver = self
            .driver
            .read(cx)
            .selected_value()
            .map(|driver| driver.to_string());
        let face = picked_driver.and_then(|driver| game_data::driver_face(cx, &driver));
        let placeholder = t!(cx, "new-job-pick");
        let field = |label: SharedString, select: gpui_kit::AnyElement| {
            v_flex()
                .gap_1p5()
                .child(div().text_sm().child(label))
                .child(select)
        };
        v_flex()
            .pt_2()
            .gap_4()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(t!(cx, "hire-driver-description")),
            )
            .child(field(
                t!(cx, "column-garage"),
                crate::ui::select(&self.garage)
                    .small()
                    .placeholder(placeholder.clone())
                    .into_any_element(),
            ))
            .child(field(
                t!(cx, "detail-driver"),
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_none()
                            .size(rems(1.75))
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().muted)
                            .children(face.map(|face| {
                                GameIconView::new(face)
                                    .size(1.75)
                                    .rounded(cx.theme().radius)
                            })),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            crate::ui::select(&self.driver)
                                .small()
                                .placeholder(placeholder),
                        ),
                    )
                    .into_any_element(),
            ))
            .child(
                v_flex()
                    .gap_2()
                    .items_start()
                    .child(
                        crate::ui::button("hire")
                            .small()
                            .primary()
                            .label(t!(cx, "buy-button"))
                            .disabled(choice.is_err())
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                    )
                    .children(why_not.map(|why| {
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(why)
                    })),
            )
    }
}

/// Opens Add a driver in a side panel, with `garage` chosen when it has room.
pub fn open(session: Entity<Session>, garage: Option<String>, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| HireForm::new(session, garage, window, cx));
    window.open_sheet(cx, move |sheet, _, cx| {
        sheet
            .title(t!(cx, "hire-driver-title"))
            .size(px(crate::pages::details::SHEET_WIDTH))
            .child(view.clone())
    });
}

/// Fills the garages with drivers and says how it went: how many were added, and whether the
/// drivers ran out before the slots did.
/// With `only`, in those garages alone (one garage's panel, or the garages picked in the list).
pub fn fill_garages(
    session: &Entity<Session>,
    only: Option<&[String]>,
    window: &mut Window,
    cx: &mut App,
) {
    let added = session.update(cx, |session, cx| session.fill_garages(only, cx));
    if added == 0 {
        return;
    }
    // Room left in the garages asked for means the drivers ran out.
    let has_room_left = session
        .read(cx)
        .hire_targets()
        .iter()
        .any(|garage| only.is_none_or(|ids| ids.contains(garage)));
    let mut notification = Notification::new()
        .with_type(NotificationType::Success)
        .title(t!(cx, "hire-fill-done", count = added));
    if has_room_left {
        notification = notification.message(t!(cx, "hire-fill-ran-out"));
    }
    window.push_notification(notification, cx);
}

/// Why Fill the garages has nothing to do, if it hasn't.
pub fn fill_problem(session: &Session, only: Option<&[String]>, cx: &App) -> Option<SharedString> {
    if session.fill_garages_count(only) > 0 {
        None
    } else if session.drivers_for_hire().is_empty() {
        Some(t!(cx, "hire-driver-none-left"))
    } else if only.is_some() {
        Some(t!(cx, "hire-fill-these-no-room"))
    } else {
        Some(t!(cx, "hire-driver-no-room"))
    }
}
