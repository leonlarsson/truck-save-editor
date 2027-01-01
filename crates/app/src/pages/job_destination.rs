//! Change destination…: sends the job being driven to another company when saving. The company it
//! came from is first and chosen from the start, since that ends the job where it is (issue #15);
//! then every company that takes the cargo.

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
    button::ButtonVariants as _,
    select::{SearchableVec, SelectEvent, SelectState},
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, px,
};

use super::new_job::{companies, company_choice};
use crate::game_data;
use crate::i18n::t;
use crate::session::Session;
use crate::ui::Choice;

struct JobDestination {
    session: Entity<Session>,
    target: Entity<SelectState<SearchableVec<Choice>>>,
    /// Whether the companies that take the cargo are in the list (once the game's data is read).
    is_filled: bool,
    _subscription: Subscription,
}

impl JobDestination {
    fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let target = cx.new(|cx| {
            SelectState::new(SearchableVec::new(Vec::new()), None, window, cx).searchable(true)
        });
        let _subscription = cx.subscribe(
            &target,
            |_, _, _: &SelectEvent<SearchableVec<Choice>>, cx| cx.notify(),
        );
        let mut form = Self {
            session,
            target,
            is_filled: false,
            _subscription,
        };
        // The company it came from needs nothing from the game's data, so it's there at once.
        form.set_choices(None, window, cx);
        form
    }

    /// Lists where the job started, then (with the game's data) every company that takes its cargo.
    fn set_choices(
        &mut self,
        company_cargo: Option<&gamedata::CompanyCargo>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let session = self.session.read(cx);
        let Some((job, _)) = session.saved_job() else {
            return;
        };
        let start = Choice {
            value: format!("{}.{}", job.from_company, job.from_city).into(),
            name: t!(
                cx,
                "job-destination-start",
                company = game_data::company_name(cx, &job.from_company),
                city = game_data::city_name(cx, &job.from_city)
            ),
        };
        let mut others: Vec<Choice> = company_cargo
            .map(|company_cargo| {
                companies(&session.preview())
                    .iter()
                    .filter(|(company, _)| company_cargo.takes(company, &job.cargo))
                    .map(|(company, city)| company_choice(company, city, cx))
                    .filter(|choice| choice.value != start.value)
                    .collect()
            })
            .unwrap_or_default();
        others.sort_by(|a, b| a.name.cmp(&b.name));
        let chosen = self
            .target
            .read(cx)
            .selected_value()
            .cloned()
            .unwrap_or_else(|| start.value.clone());
        let choices: Vec<Choice> = std::iter::once(start).chain(others).collect();
        self.target.update(cx, |select, cx| {
            select.set_items(SearchableVec::new(choices), window, cx);
            select.set_selected_value(&chosen, window, cx);
        });
    }

    fn change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.target.read(cx).selected_value().cloned() else {
            return;
        };
        let Some((company, city)) = target.split_once('.') else {
            return;
        };
        self.session
            .update(cx, |session, cx| session.redirect_job(company, city, cx));
        window.close_sheet(cx);
    }
}

impl Render for JobDestination {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.is_filled
            && let Some(company_cargo) = game_data::company_cargo(cx)
        {
            self.is_filled = true;
            self.set_choices(Some(&company_cargo), window, cx);
        }
        let current = self
            .session
            .read(cx)
            .current_job()
            .map(|job| SharedString::from(format!("{}.{}", job.to_company, job.to_city)));
        let chosen = self.target.read(cx).selected_value().cloned();
        let is_same = chosen.is_none() || chosen == current;
        v_flex()
            .py_2()
            .gap_4()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(t!(cx, "job-destination-description")),
            )
            .child(
                v_flex()
                    .gap_1p5()
                    .child(div().text_sm().child(t!(cx, "new-job-to")))
                    .child(crate::ui::select(&self.target).small()),
            )
            .child(
                v_flex().items_start().child(
                    crate::ui::button("change-destination")
                        .small()
                        .primary()
                        .label(t!(cx, "job-destination-title"))
                        .disabled(is_same)
                        .on_click(cx.listener(|this, _, window, cx| this.change(window, cx))),
                ),
            )
    }
}

/// Opens Change destination in a side panel. Nothing opens without a job that can be redirected.
pub fn open(session: Entity<Session>, window: &mut Window, cx: &mut App) {
    let can_redirect = session
        .read(cx)
        .current_job()
        .is_some_and(|job| job.kind.can_redirect());
    if !can_redirect {
        return;
    }
    let view = cx.new(|cx| JobDestination::new(session, window, cx));
    window.open_sheet(cx, move |sheet, _, cx| {
        sheet
            .title(t!(cx, "job-destination-title"))
            .size(px(crate::pages::details::SHEET_WIDTH))
            .child(view.clone())
    });
}
