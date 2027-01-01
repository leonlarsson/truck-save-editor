//! Support the creator: the page (on Buy Me a Coffee) where players can support the editor. The link and its button are in
//! one place, since it's offered from the sidebar, the start screen, Settings and the palette.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, button::Button};
use gpui_kit::{App, ElementId, Styled as _};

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
