//! A dialog's foot: its buttons, in one place, so every dialog's buttons look the same and take the
//! theme's bevel (the kit's own footer builds its buttons itself, where `ui::button` can't reach).
//!
//! `confirm_footer` is the usual one: Cancel, then the dialog's one action. Dialogs with more to
//! offer (Save) put `dialog_cancel` and their own `ui::button`s in a `dialog_footer`.

use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariants as _},
    dialog::Confirm,
    h_flex,
};
use gpui_kit::{App, Div, ParentElement as _, SharedString, Styled as _};

use crate::i18n::t;

/// How a dialog's action reads: the usual (the main button), or one that can't be taken back
/// (Quit without saving), drawn as danger.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Main,
    Danger,
}

/// The row at a dialog's foot: its buttons, on the right, the main one last.
pub fn dialog_footer() -> Div {
    h_flex().w_full().justify_end().gap_2()
}

/// The dialog's Cancel: closes it, as Escape does. In the app's language (the kit's own Cancel
/// is English).
pub fn dialog_cancel(cx: &App) -> Button {
    crate::ui::button("dialog-cancel")
        .outline()
        .label(t!(cx, "cancel"))
        .on_click(|_, window, cx| window.close_dialog(cx))
}

/// Cancel and the dialog's one action. The action sends the dialog's own Confirm, as Enter does,
/// so the dialog's `on_ok` runs either way and closes it as the kit's own button would.
pub fn confirm_footer(label: impl Into<SharedString>, tone: Tone, cx: &App) -> Div {
    let action = crate::ui::button("dialog-confirm").label(label.into());
    let action = match tone {
        Tone::Main => action.primary(),
        Tone::Danger => action.danger(),
    };
    dialog_footer()
        .child(dialog_cancel(cx))
        .child(action.on_click(|_, window, cx| {
            window.dispatch_action(Box::new(Confirm { secondary: false }), cx)
        }))
}
