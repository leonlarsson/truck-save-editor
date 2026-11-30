//! A pair of buttons that take away or add one step ("−1M" / "+1M"), joined as one control so the
//! two directions always sit together.

use std::rc::Rc;

use gpui_kit::component::{Disableable as _, Sizable as _, button::ButtonGroup};
use gpui_kit::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

type OnStep = Rc<dyn Fn(&i64, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct StepButtons {
    id: ElementId,
    label: SharedString,
    on_step: Option<OnStep>,
    /// Whether each way is open: off at a limit (0 px can't go lower).
    can_step_down: bool,
    can_step_up: bool,
}

impl StepButtons {
    /// `label` is the step without a sign: "1M", "1 level".
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_step: None,
            can_step_down: true,
            can_step_up: true,
        }
    }

    /// Which ways can be stepped: a way that would pass a limit is shown off rather than doing
    /// nothing when pressed.
    pub fn can_step(mut self, down: bool, up: bool) -> Self {
        self.can_step_down = down;
        self.can_step_up = up;
        self
    }

    /// Called with -1 for the minus button and +1 for the plus button.
    pub fn on_step(mut self, handler: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for StepButtons {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let on_step = self.on_step;
        let (can_step_down, can_step_up) = (self.can_step_down, self.can_step_up);
        ButtonGroup::new(self.id)
            .small()
            // Through `children`, not `child`: the group's `child` sets each button's disabled
            // state to the group's own, which would turn the side at its limit back on.
            .children([
                crate::ui::button("minus")
                    .outline()
                    .label(format!("−{}", self.label))
                    .disabled(!self.can_step_down),
                crate::ui::button("plus")
                    .outline()
                    .label(format!("+{}", self.label))
                    .disabled(!self.can_step_up),
            ])
            .on_click(move |clicked: &Vec<usize>, window, cx| {
                let (Some(handler), Some(&index)) = (on_step.as_ref(), clicked.first()) else {
                    return;
                };
                let direction = if index == 0 { -1 } else { 1 };
                // A way that's off does nothing, even if a click reaches the group.
                let is_open = if direction < 0 {
                    can_step_down
                } else {
                    can_step_up
                };
                if is_open {
                    handler(&direction, window, cx);
                }
            })
    }
}
