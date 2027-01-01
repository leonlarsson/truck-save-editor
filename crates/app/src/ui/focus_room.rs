//! Room for the outline of a focused control. The kit draws it just outside the control, so an area
//! that scrolls or clips cuts it off where a control sits right at its edge. Every scrolling area
//! with controls in it, and every dialog's content with a control at its top or foot, takes its
//! room from here.

use gpui_kit::{Pixels, Styled, px};

/// As wide as the outline, and a pixel to spare.
const ROOM: Pixels = px(4.);

pub trait FocusRoom: Styled + Sized {
    /// For an area that scrolls: room inside its edges, taken back outside them, so what's in it
    /// stays where it was. Not for one with padding or margins of its own.
    fn focus_room(self) -> Self {
        self.p(ROOM).m(-ROOM)
    }

    /// For a dialog's content: room above and below it (the dialog has its own at the sides).
    fn dialog_focus_room(self) -> Self {
        self.py(ROOM)
    }
}

impl<T: Styled> FocusRoom for T {}
