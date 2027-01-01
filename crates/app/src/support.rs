//! Support the creator: the page (on Buy Me a Coffee) where players can support the editor. The link and its button are in
//! one place, since it's offered from the sidebar, the start screen, Settings and the palette, and once, after
//! a few saves, in a thank-you of its own.

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, StyledExt as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex,
};
use gpui_kit::{App, ElementId, ParentElement as _, Styled as _, Window, div, px, rems};

use crate::i18n::t;
use crate::ui::Tip as _;

const PAGE: &str = "https://buymeacoffee.com/mozzy";

/// Opens the page in the browser. Nothing about the player or their saves is sent.
pub fn open(cx: &mut App) {
    cx.open_url(PAGE);
}

/// The button that opens it, its cup in the theme's accent so it stands out from the buttons
/// around it. Its size and look are the caller's.
pub fn button(id: impl Into<ElementId>, cx: &App) -> Button {
    crate::ui::button(id)
        .icon(Icon::new(IconName::Coffee).text_color(cx.theme().primary))
        .label(t!(cx, "support"))
        .tip(t!(cx, "support-tip"))
        .on_click(|_, _, cx| open(cx))
}

/// Counts a finished save, and after the third shows the thank-you: once, ever. Later rather than
/// at the first start, when the editor has done nothing for the player yet.
pub fn after_save(window: &mut Window, cx: &mut App) {
    match crate::settings::get(cx).saves_until_thanks {
        0 => {}
        1 => window
            .spawn(cx, async move |cx| {
                // The notice that the save worked is read first.
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let _ = cx.update(|window, cx| {
                    // Never over something the player has opened: the next save tries again.
                    let is_shown = crate::settings::get(cx).saves_until_thanks == 0;
                    if is_shown || window.has_active_dialog(cx) || window.has_active_sheet(cx) {
                        return;
                    }
                    crate::settings::update(cx, |settings| settings.saves_until_thanks = 0);
                    open_thanks(window, cx);
                });
            })
            .detach(),
        saves => crate::settings::update(cx, |settings| settings.saves_until_thanks = saves - 1),
    }
}

/// The thank-you: what the editor costs, and the one button. Enter and Escape only close it, so a
/// key pressed for the save before it opens no browser.
pub fn open_thanks(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        let theme = cx.theme();
        dialog.width(px(420.)).child(
            v_flex()
                .items_center()
                .gap_4()
                .pt_4()
                .text_center()
                .child(
                    h_flex()
                        .size(rems(3.5))
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(theme.primary.opacity(0.15))
                        .child(
                            Icon::new(IconName::Coffee)
                                .size(rems(1.75))
                                .text_color(theme.primary),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_lg()
                                .font_semibold()
                                .child(t!(cx, "thanks-title")),
                        )
                        .child(div().text_sm().text_color(theme.muted_foreground).child(t!(
                            cx,
                            "thanks-body",
                            app = crate::APP_NAME
                        ))),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .pt_2()
                        .child(
                            crate::ui::button("thanks-close")
                                .outline()
                                .label(t!(cx, "thanks-close"))
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            crate::ui::button("thanks-support")
                                .primary()
                                .icon(IconName::Coffee)
                                .label(t!(cx, "support"))
                                .tip(t!(cx, "support-tip"))
                                .on_click(|_, window, cx| {
                                    window.close_dialog(cx);
                                    open(cx);
                                }),
                        ),
                ),
        )
    });
}
