//! A notice that needs the player's attention at the top of a page (a newer version is out, the
//! editor crashed last time): framed and tinted in its tone's colour as GPUI Kit's Alert is, with
//! an icon, a title, a line of text, and what can be done about it inside the frame, where it
//! belongs. The kit's Alert has no room for actions.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Colorize as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
    transparent_white,
};

/// What kind of notice: news (a newer version) or something that went wrong (a crash).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoticeTone {
    Info,
    Warning,
}

#[derive(IntoElement)]
pub struct Notice {
    id: ElementId,
    tone: NoticeTone,
    icon: IconName,
    title: SharedString,
    text: SharedString,
    actions: Vec<AnyElement>,
}

impl Notice {
    pub fn new(
        id: impl Into<ElementId>,
        tone: NoticeTone,
        icon: IconName,
        title: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            tone,
            icon,
            title: title.into(),
            text: text.into(),
            actions: Vec::new(),
        }
    }

    /// A button under the text, inside the frame: the first is the one the notice is for.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for Notice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colour = match self.tone {
            NoticeTone::Info => theme.info,
            NoticeTone::Warning => theme.warning,
        };
        // The frame and the tint as the kit's Alert mixes them from the same colour, so the two
        // look alike wherever both are used.
        let (border, background) = (
            colour.mix_oklab(transparent_white(), 0.3),
            colour.mix_oklab(transparent_white(), 0.04),
        );
        let has_actions = !self.actions.is_empty();
        h_flex()
            .id(self.id)
            .w_full()
            .items_start()
            .gap_3()
            .px_4()
            .py_3()
            .rounded(theme.radius)
            .border_1()
            .border_color(border)
            .bg(background)
            .text_sm()
            .text_color(theme.foreground)
            // On the title's line (the icon is a little shorter than a line of text).
            .child(
                div()
                    .mt(px(2.))
                    .child(Icon::new(self.icon).text_color(colour)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(div().font_semibold().child(self.title))
                    .child(div().child(self.text))
                    .when(has_actions, |this| {
                        this.child(h_flex().pt_2().gap_2().flex_wrap().children(self.actions))
                    }),
            )
    }
}
