//! Every button, text field and dropdown in the app starts here: the kit's `Button`, `Input` and
//! `Select`, with the theme's bevel when it has one, as controls were drawn on desktops of the
//! early 2000s. A button is raised (a light edge top and left, a dark one bottom and right); a
//! field, a dropdown, or a button that opens a menu of choices (`dropdown_button`) is sunken (the
//! other way round). The kit can't draw a bevel itself: its own shadow under a control is fixed,
//! and a theme only turns it on or off.

use gpui_kit::component::{
    button::Button,
    input::{Input, InputState},
    select::{Select, SelectDelegate, SelectItem, SelectState},
};
use gpui_kit::{BoxShadow, ElementId, Entity, Hsla, Styled, hsla, point, px};

/// A button, raised when the theme shown has bevels. Use it in place of `Button::new`.
pub fn button(id: impl Into<ElementId>) -> Button {
    bevelled(Button::new(id), true)
}

/// A button that opens a menu of choices (the theme, a language), with the kit's caret: sunken
/// like a dropdown when the theme shown has bevels.
pub fn dropdown_button(id: impl Into<ElementId>) -> Button {
    bevelled(Button::new(id), false).dropdown_caret(true)
}

/// A text field, sunken when the theme shown has bevels. Use it in place of `Input::new`.
pub fn input(state: &Entity<InputState>) -> Input {
    bevelled(Input::new(state), false)
}

/// A dropdown, sunken like a text field when the theme shown has bevels. Use it in place of
/// `Select::new`.
pub fn select<D>(state: &Entity<SelectState<D>>) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    bevelled(Select::new(state), false)
}

/// A control with the theme's bevel, raised or sunken; as it is when the theme has none.
///
/// The bevel is two shadows inside the control, each a band a pixel wide along two sides (moved
/// a pixel down and right, a shadow shows along the top and left; up and left, the bottom and
/// right). Its border is made see-through: drawn over the bevel's band, it hid it on every
/// outlined control, and the bevel is the control's edge, as on the old desktops.
fn bevelled<T: Styled>(control: T, is_raised: bool) -> T {
    let Some((light, dark)) = crate::theme::bevel() else {
        return control;
    };
    let (top_left, bottom_right): (Hsla, Hsla) = if is_raised {
        (light, dark)
    } else {
        (dark, light)
    };
    let edge = |color: Hsla, toward: f32| BoxShadow {
        color,
        offset: point(px(toward), px(toward)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    };
    control
        .border_color(hsla(0., 0., 0., 0.))
        .shadow(vec![edge(top_left, 1.), edge(bottom_right, -1.)])
}
