//! Theme: every colour of the theme shown, changeable, in a side panel (Settings: Edit theme…, or
//! the palette). Every change shows at once beside the panel. A built-in theme isn't changed: the
//! first change makes a copy of it, the player's own, which is named here. A changed colour has
//! its own Reset (back to the built-in theme's); a theme is copied and pasted as one line of text
//! to share (`themes.rs`). Also here: the menu that chooses a theme, which Settings has too.

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
    button::ButtonVariants as _,
    checkbox::Checkbox,
    color_picker::{ColorPickerEvent, ColorPickerState},
    h_flex,
    input::{InputEvent, InputState},
    menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    notification::{Notification, NotificationType},
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, ClipboardItem, Context, Entity, Hsla, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Subscription, Window, div, px,
};

use crate::i18n::t;
use crate::settings;
use crate::theme;
use crate::themes::{
    self, BuiltIn, Direction, Shape, ShapeLimits, SharedTheme, ThemeId, colour_names, to_hex,
};
use crate::ui::{Divided, EmptyState, FilterBar, FilterChanged, StepButtons, Tip as _};

/// The groups the colours are shown in, in order, by the start of their names. A name no group
/// claims (a colour a newer kit adds) goes under Other, last.
const GROUPS: [&[&str]; 8] = [
    // General
    &[
        "background",
        "foreground",
        "border",
        "ring",
        "caret",
        "selection",
        "overlay",
        "window",
        "link",
        "input",
        "popover",
        "accordion",
        "group_box",
        "description_list",
        "skeleton",
        "scrollbar",
        "drag",
        "drop_target",
        "title_bar",
        "status_bar",
    ],
    // Accents
    &["primary", "secondary", "accent", "muted"],
    // Status
    &["danger", "warning", "success", "info"],
    // Buttons
    &["button"],
    // Lists and tables
    &["list", "table"],
    // Sidebar and tabs
    &["sidebar", "tab", "tab_bar"],
    // Controls and charts
    &["switch", "slider", "progress", "chart", "bevel"],
    // Palette
    &["base"],
];

/// Which of `GROUPS` a colour is in (`GROUPS.len()`: Other).
fn group_of(name: &str) -> usize {
    let start = name.split('.').next().unwrap_or(name);
    GROUPS
        .iter()
        .position(|starts| starts.contains(&start))
        .unwrap_or(GROUPS.len())
}

/// Where a colour comes in its group: the place of its name's start in the group's list.
fn place_in_group(name: &str) -> usize {
    let start = name.split('.').next().unwrap_or(name);
    GROUPS
        .get(group_of(name))
        .and_then(|starts| starts.iter().position(|known| *known == start))
        .unwrap_or(0)
}

/// A group's title, by its place in `GROUPS`.
fn group_title(group: usize, cx: &App) -> SharedString {
    match group {
        0 => t!(cx, "theme-group-general"),
        1 => t!(cx, "theme-group-accents"),
        2 => t!(cx, "theme-group-status"),
        3 => t!(cx, "theme-group-buttons"),
        4 => t!(cx, "theme-group-lists"),
        5 => t!(cx, "theme-group-navigation"),
        6 => t!(cx, "theme-group-controls"),
        7 => t!(cx, "theme-group-palette"),
        _ => t!(cx, "theme-group-other"),
    }
}

/// One colour's row: its name, and the picker that shows and changes it.
struct Row {
    name: &'static str,
    group: usize,
    /// The colour, or a gradient's first colour.
    picker: Entity<ColorPickerState>,
    /// A gradient's second colour, for a colour that can be a gradient (`None` for one that
    /// can't).
    to_picker: Option<Entity<ColorPickerState>>,
}

pub struct ThemeEditor {
    rows: Vec<Row>,
    filter: Entity<FilterBar>,
    /// The name of the player's theme shown (built-in ones aren't named here).
    name: Entity<InputState>,
    /// The theme the name field was last filled from: a different one shown fills it again.
    named: Option<ThemeId>,
    /// The bevel's two colours, shown again under Bevels in Shape and size: pickers of their own,
    /// since one picker shown twice would open its popup in both places.
    bevel_pickers: Vec<(&'static str, Entity<ColorPickerState>)>,
    _subscriptions: Vec<Subscription>,
}

/// The filter bar's one toggle: only the colours changed.
const CHANGED_ONLY: usize = 0;

impl ThemeEditor {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| {
            FilterBar::new(
                t!(cx, "theme-search"),
                vec![t!(cx, "theme-changed")],
                window,
                cx,
            )
        });
        let name = cx.new(|cx| InputState::new(window, cx));
        let mut _subscriptions = vec![
            cx.subscribe(&filter, |_, _, _: &FilterChanged, cx| cx.notify()),
            cx.subscribe(&name, |this, input, event: &InputEvent, cx| {
                if let (InputEvent::Change, Some(ThemeId::Own(id))) = (event, this.named) {
                    let typed = input.read(cx).value().to_string();
                    theme::rename(id, typed, cx);
                }
            }),
        ];
        let mut rows: Vec<Row> = colour_names()
            .iter()
            .map(|colour| Row {
                name: colour.name,
                group: group_of(colour.name),
                picker: cx.new(|cx| ColorPickerState::new(window, cx)),
                to_picker: colour
                    .can_be_gradient
                    .then(|| cx.new(|cx| ColorPickerState::new(window, cx))),
            })
            .collect();
        // Grouped, and within a group in the order `GROUPS` names them (background before
        // border), then by name: the kit's list is alphabetical, which put accordion first.
        rows.sort_by_key(|row| (row.group, place_in_group(row.name), row.name));
        for row in &rows {
            let name = row.name;
            _subscriptions.push(cx.subscribe_in(
                &row.picker,
                window,
                move |_, _, event: &ColorPickerEvent, window, cx| {
                    // A picker cleared (no colour at all) isn't a colour: left as it is.
                    if let ColorPickerEvent::Change(Some(colour)) = event {
                        change_stop(name, Stop::From, *colour, window, cx);
                    }
                },
            ));
            if let Some(to_picker) = &row.to_picker {
                _subscriptions.push(cx.subscribe_in(
                    to_picker,
                    window,
                    move |_, _, event: &ColorPickerEvent, window, cx| {
                        if let ColorPickerEvent::Change(Some(colour)) = event {
                            change_stop(name, Stop::To, *colour, window, cx);
                        }
                    },
                ));
            }
        }
        let bevel_pickers: Vec<(&'static str, Entity<ColorPickerState>)> =
            ["bevel.light", "bevel.dark"]
                .into_iter()
                .map(|name| (name, cx.new(|cx| ColorPickerState::new(window, cx))))
                .collect();
        for (name, picker) in &bevel_pickers {
            let name: &'static str = name;
            _subscriptions.push(cx.subscribe_in(
                picker,
                window,
                move |_, _, event: &ColorPickerEvent, window, cx| {
                    if let ColorPickerEvent::Change(Some(colour)) = event {
                        theme::set_colour(name, Some(to_hex(*colour)), window, cx);
                    }
                },
            ));
        }
        Self {
            rows,
            filter,
            name,
            named: None,
            bevel_pickers,
            _subscriptions,
        }
    }

    /// A gradient's second-colour picker, and the bevel's pickers under Bevels (by the colour's
    /// name), for tests to use as the player would.
    #[cfg(test)]
    pub fn second_picker(&self, name: &str) -> Option<Entity<ColorPickerState>> {
        self.rows
            .iter()
            .find(|row| row.name == name)
            .and_then(|row| row.to_picker.clone())
            .or_else(|| {
                self.bevel_pickers
                    .iter()
                    .find(|(bevel, _)| *bevel == name)
                    .map(|(_, picker)| picker.clone())
            })
    }

    /// A colour's picker, for tests to use as the player would.
    #[cfg(test)]
    pub fn picker(&self, name: &str) -> Option<Entity<ColorPickerState>> {
        self.rows
            .iter()
            .find(|row| row.name == name)
            .map(|row| row.picker.clone())
    }

    /// Shows each colour as it's applied now, in the pickers not being used: a change to one
    /// colour can change others that follow it (buttons follow Primary), and another theme shown
    /// changes them all. Fills the name field when the theme shown is another one.
    fn sync(&mut self, shown: ThemeId, window: &mut Window, cx: &mut Context<Self>) {
        let settings = settings::get(cx);
        let values = theme::colours(shown, &settings);
        let applied = themes::applied(&cx.theme().colors, &values);
        // Shows a colour in a picker not being used: an open picker is the player's, and setting
        // it would fight a drag in progress.
        let show = |picker: &Entity<ColorPickerState>,
                    colour: Hsla,
                    window: &mut Window,
                    cx: &mut Context<Self>| {
            let state = picker.read(cx);
            let is_shown = state.value().map(to_hex) == Some(to_hex(colour));
            if !state.is_open() && !is_shown {
                picker.update(cx, |picker, cx| picker.set_value(colour, window, cx));
            }
        };
        for row in &self.rows {
            if let Some(colour) = applied.get(row.name).copied() {
                show(&row.picker, colour, window, cx);
            }
            // A gradient's second colour; a plain colour's own, ready for when it becomes one.
            if let Some(to_picker) = &row.to_picker {
                let to = values
                    .get(row.name)
                    .and_then(|value| themes::gradient_stops(value))
                    .map(|(_, to)| to)
                    .or_else(|| applied.get(row.name).copied());
                if let Some(to) = to {
                    show(to_picker, to, window, cx);
                }
            }
        }
        for (name, picker) in &self.bevel_pickers {
            if let Some(colour) = applied.get(name).copied() {
                show(picker, colour, window, cx);
            }
        }
        if self.named != Some(shown) {
            // Before filling the field: its change event mustn't rename the theme left.
            self.named = None;
            let name = theme::name(shown, cx);
            self.name
                .update(cx, |input, cx| input.set_value(name, window, cx));
            self.named = Some(shown);
        }
    }
}

impl Render for ThemeEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = theme::shown(cx);
        self.sync(shown, window, cx);
        let muted = cx.theme().muted_foreground;
        let settings = settings::get(cx);
        // The colours the theme shown changes from the built-in theme it was made from.
        let changed = match shown {
            ThemeId::Own(id) => settings
                .own_theme(id)
                .map(|theme| theme.colours.clone())
                .unwrap_or_default(),
            ThemeId::BuiltIn(_) => Default::default(),
        };
        // Every colour the theme changes from the app's own, to tell its gradients.
        let values = theme::colours(shown, &settings);

        let filter = self.filter.read(cx);
        let changed_only = filter.is_on(CHANGED_ONLY);
        let shown_rows: Vec<&Row> = self
            .rows
            .iter()
            .filter(|row| !changed_only || changed.contains_key(row.name))
            .filter(|row| filter.matches(&[row.name], cx))
            .collect();
        let (shown_count, total) = (shown_rows.len(), self.rows.len());
        self.filter
            .update(cx, |filter, cx| filter.set_counts(shown_count, total, cx));

        // The shown rows, under their groups' titles.
        let mut groups: Vec<(usize, Vec<&Row>)> = Vec::new();
        for row in shown_rows {
            match groups.last_mut() {
                Some((group, rows)) if *group == row.group => rows.push(row),
                _ => groups.push((row.group, vec![row])),
            }
        }
        let list = if groups.is_empty() {
            EmptyState::new(t!(cx, "filter-no-matches"))
                .description(t!(cx, "filter-no-matches-body"))
                .into_any_element()
        } else {
            Divided::groups()
                .children(groups.into_iter().map(|(group, rows)| {
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .child(group_title(group, cx)),
                        )
                        .child(
                            Divided::rows().children(
                                rows.into_iter()
                                    .map(|row| colour_row(row, &changed, &values, cx)),
                            ),
                        )
                }))
                .into_any_element()
        };

        // Which theme: chosen here as on Settings. A built-in one says how it's changed; the
        // player's own is named here.
        let identity = match shown {
            // Named, since the menu above can say Same as the system rather than the theme.
            ThemeId::BuiltIn(_) => v_flex()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(theme::name(shown, cx)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!(cx, "theme-built-in")),
                )
                // Named after what they recall, so said plainly not to be the real thing.
                .children(
                    matches!(shown, ThemeId::BuiltIn(BuiltIn::OldSteam | BuiltIn::Xp)).then(|| {
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(t!(cx, "theme-unofficial"))
                    }),
                )
                .into_any_element(),
            ThemeId::Own(_) => v_flex()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!(cx, "theme-name")),
                )
                .child(crate::ui::input(&self.name).small())
                .into_any_element(),
        };

        v_flex()
            .pt_2()
            // A gutter on the right for the panel's scrollbar, which the kit draws over the
            // content: without it, it covered the rows' Reset.
            .pr_3()
            .gap_5()
            .child(
                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(t!(cx, "theme-description")),
                    )
                    .child(h_flex().child(theme_menu("theme-panel-menu", cx)))
                    .child(identity)
                    .child(theme_actions(shown, cx)),
            )
            .child(shape_group(shown, &self.bevel_pickers, cx))
            .child(self.filter.clone())
            .child(list)
    }
}

/// Which part of a shape a row changes.
#[derive(Clone, Copy)]
enum ShapePart {
    Radius,
    RadiusLarge,
    Size,
}

impl ShapePart {
    fn get(self, shape: &Shape) -> Option<u8> {
        match self {
            ShapePart::Radius => shape.radius,
            ShapePart::RadiusLarge => shape.radius_large,
            ShapePart::Size => shape.size,
        }
    }

    fn set(self, shape: &mut Shape, value: Option<u8>) {
        match self {
            ShapePart::Radius => shape.radius = value,
            ShapePart::RadiusLarge => shape.radius_large = value,
            ShapePart::Size => shape.size = value,
        }
    }

    fn limits(self) -> std::ops::RangeInclusive<u8> {
        match self {
            ShapePart::Radius => ShapeLimits::RADIUS,
            ShapePart::RadiusLarge => ShapeLimits::RADIUS_LARGE,
            ShapePart::Size => ShapeLimits::SIZE,
        }
    }

    fn id(self) -> &'static str {
        match self {
            ShapePart::Radius => "radius",
            ShapePart::RadiusLarge => "radius-large",
            ShapePart::Size => "size",
        }
    }
}

/// Shape and size: the theme's corners, shadows and size, each with its value, a step either
/// way, and Reset (off until the player's theme changes it). A change to a built-in theme makes a copy,
/// as a colour's does.
fn shape_group(
    shown: ThemeId,
    bevel_pickers: &[(&'static str, Entity<ColorPickerState>)],
    cx: &App,
) -> impl IntoElement {
    let settings = settings::get(cx);
    let applied = theme::shape(shown, &settings);
    // What the player's theme changes of its base's shape (nothing, for a built-in one).
    let changed = match shown {
        ThemeId::Own(id) => settings
            .own_theme(id)
            .map(|theme| theme.shape)
            .unwrap_or_default(),
        ThemeId::BuiltIn(_) => Shape::default(),
    };
    let muted = cx.theme().muted_foreground;
    // Always there, off until the part is changed: appearing would move what's beside it out
    // from under the pointer mid-click.
    let reset = |id: &'static str, is_changed: bool, change: fn(&mut Shape)| {
        crate::ui::button(id)
            .xsmall()
            .ghost()
            .label(t!(cx, "theme-reset-colour"))
            .disabled(!is_changed)
            .on_click(move |_, window, cx| theme::set_shape(change, window, cx))
    };
    let number_row = |part: ShapePart, label: SharedString, value: SharedString| {
        let current = part.get(&applied).unwrap_or_default();
        let is_changed = part.get(&changed).is_some();
        h_flex()
            .gap_3()
            .items_center()
            .min_h(gpui_kit::rems(2.))
            .child(div().flex_1().min_w_0().text_sm().child(label))
            // As wide for "0 px" as for "24 px", so the steps beside it never move.
            .child(
                div()
                    .w(gpui_kit::rems(3.5))
                    .flex_shrink_0()
                    .text_right()
                    .text_sm()
                    .text_color(muted)
                    .child(value),
            )
            .child(
                StepButtons::new(SharedString::from(format!("shape-{}", part.id())), "1")
                    .can_step(
                        current > *part.limits().start(),
                        current < *part.limits().end(),
                    )
                    .on_step(move |step: &i64, window, cx| {
                        let limits = part.limits();
                        let next = (i64::from(current) + step)
                            .clamp(i64::from(*limits.start()), i64::from(*limits.end()))
                            as u8;
                        theme::set_shape(move |shape| part.set(shape, Some(next)), window, cx);
                    }),
            )
            .child(reset(
                match part {
                    ShapePart::Radius => "reset-shape-radius",
                    ShapePart::RadiusLarge => "reset-shape-radius-large",
                    ShapePart::Size => "reset-shape-size",
                },
                is_changed,
                match part {
                    ShapePart::Radius => |shape: &mut Shape| shape.radius = None,
                    ShapePart::RadiusLarge => |shape: &mut Shape| shape.radius_large = None,
                    ShapePart::Size => |shape: &mut Shape| shape.size = None,
                },
            ))
    };
    let pixels = |value: Option<u8>| t!(cx, "theme-shape-pixels", value = value.unwrap_or(0));
    let has_shadows = applied.has_shadows.unwrap_or(true);
    v_flex()
        .gap_2()
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t!(cx, "theme-group-shape")),
        )
        .child(
            Divided::rows()
                .child(number_row(
                    ShapePart::Radius,
                    t!(cx, "theme-shape-radius"),
                    pixels(applied.radius),
                ))
                .child(number_row(
                    ShapePart::RadiusLarge,
                    t!(cx, "theme-shape-radius-large"),
                    pixels(applied.radius_large),
                ))
                .child(number_row(
                    ShapePart::Size,
                    t!(cx, "theme-shape-size"),
                    pixels(applied.size),
                ))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .min_h(gpui_kit::rems(2.))
                        .child(
                            div().flex_1().child(
                                Checkbox::new("shape-shadows")
                                    .label(t!(cx, "theme-shape-shadows"))
                                    .checked(has_shadows)
                                    .on_click(|is_on: &bool, window, cx| {
                                        let is_on = *is_on;
                                        theme::set_shape(
                                            move |shape| shape.has_shadows = Some(is_on),
                                            window,
                                            cx,
                                        );
                                    }),
                            ),
                        )
                        .child(reset(
                            "reset-shape-shadows",
                            changed.has_shadows.is_some(),
                            |shape: &mut Shape| shape.has_shadows = None,
                        )),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .min_h(gpui_kit::rems(2.))
                        .child(
                            div().flex_1().child(
                                Checkbox::new("shape-bevels")
                                    .label(t!(cx, "theme-shape-bevels"))
                                    .checked(applied.has_bevels.unwrap_or(false))
                                    .on_click(|is_on: &bool, window, cx| {
                                        let is_on = *is_on;
                                        theme::set_shape(
                                            move |shape| shape.has_bevels = Some(is_on),
                                            window,
                                            cx,
                                        );
                                    }),
                            ),
                        )
                        .child(reset(
                            "reset-shape-bevels",
                            changed.has_bevels.is_some(),
                            |shape: &mut Shape| shape.has_bevels = None,
                        )),
                )
                // The bevel's colours, under it: they're in the colour list too, where a search
                // finds them, but they mean something only here.
                .children(bevel_pickers.iter().map(|(name, picker)| {
                    let label = if *name == "bevel.light" {
                        t!(cx, "theme-bevel-light")
                    } else {
                        t!(cx, "theme-bevel-dark")
                    };
                    let own_colours = match shown {
                        ThemeId::Own(id) => settings
                            .own_theme(id)
                            .map(|theme| theme.colours.clone())
                            .unwrap_or_default(),
                        ThemeId::BuiltIn(_) => Default::default(),
                    };
                    plain_colour_row(
                        name,
                        SharedString::from(format!("bevel-{name}")),
                        picker,
                        label,
                        own_colours.contains_key(*name),
                        cx,
                    )
                })),
        )
}

/// A row of one plain colour, by a label of its own: its picker, the label and the colour, and
/// Reset (off until the colour is changed). For colours shown outside the colour list.
fn plain_colour_row(
    name: &'static str,
    reset_id: SharedString,
    picker: &Entity<ColorPickerState>,
    label: SharedString,
    is_changed: bool,
    cx: &App,
) -> gpui_kit::AnyElement {
    let hex = picker.read(cx).value().map(to_hex).unwrap_or_default();
    h_flex()
        .gap_3()
        .items_center()
        .min_h(gpui_kit::rems(2.))
        .child(
            crate::ui::colour_picker(picker, cx)
                .small()
                .accessibility_label(label.clone()),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().text_sm().truncate().child(label))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(if is_changed {
                            t!(cx, "theme-colour-changed", colour = hex)
                        } else {
                            SharedString::from(hex)
                        }),
                ),
        )
        .child(
            crate::ui::button(reset_id)
                .xsmall()
                .ghost()
                .label(t!(cx, "theme-reset-colour"))
                .disabled(!is_changed)
                .on_click(move |_, window, cx| theme::set_colour(name, None, window, cx)),
        )
        .into_any_element()
}

/// Which colour of a gradient a picker changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// The first; for a plain colour, the colour.
    From,
    /// The second.
    To,
}

/// Changes one colour of the theme shown: a gradient keeps being one, with the colour picked in
/// its place, and a plain colour is the colour picked.
fn change_stop(name: &'static str, stop: Stop, colour: Hsla, window: &mut Window, cx: &mut App) {
    let value = theme::colours(theme::shown(cx), &settings::get(cx))
        .get(name)
        .cloned()
        .unwrap_or_default();
    let new_value = match themes::gradient_stops(&value) {
        Some((from, to)) => {
            // A gradient at an angle the panel doesn't offer keeps going down from here.
            let direction = themes::gradient_direction(&value).unwrap_or(Direction::Down);
            match stop {
                Stop::From => themes::gradient(direction, colour, to),
                Stop::To => themes::gradient(direction, from, colour),
            }
        }
        // The second colour of what isn't a gradient yet changes nothing.
        None if stop == Stop::To => return,
        None => to_hex(colour),
    };
    theme::set_colour(name, Some(new_value), window, cx);
}

/// Makes a colour a gradient, down from the colour it is to a shade of it a little darker (or
/// lighter, for one near black) so the change shows at once; or makes a gradient its first colour.
pub(crate) fn set_gradient(
    name: &'static str,
    is_on: bool,
    from: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    let value = if is_on {
        let shade = if from.l > 0.2 {
            Hsla {
                l: from.l - 0.12,
                ..from
            }
        } else {
            Hsla {
                l: from.l + 0.12,
                ..from
            }
        };
        themes::gradient(Direction::Down, from, shade)
    } else {
        to_hex(from)
    };
    theme::set_colour(name, Some(value), window, cx);
}

/// Turns a gradient to run another way, keeping its colours.
fn set_direction(name: &'static str, direction: Direction, window: &mut Window, cx: &mut App) {
    let value = theme::colours(theme::shown(cx), &settings::get(cx))
        .get(name)
        .cloned()
        .unwrap_or_default();
    if let Some((from, to)) = themes::gradient_stops(&value) {
        theme::set_colour(
            name,
            Some(themes::gradient(direction, from, to)),
            window,
            cx,
        );
    }
}

/// One colour: its picker, its name and colour, and Reset (off until it's changed).
/// `values` is every colour the theme changes, to tell a gradient: its picker shows its first
/// colour, and picking a colour makes it plain.
fn colour_row(
    row: &Row,
    changed: &themes::Colours,
    values: &themes::Colours,
    cx: &App,
) -> gpui_kit::AnyElement {
    let name = row.name;
    let first = row.picker.read(cx).value();
    let hex = first.map(to_hex).unwrap_or_default();
    let is_changed = changed.contains_key(name);
    let value = values.get(name).cloned().unwrap_or_default();
    let stops = themes::gradient_stops(&value);
    let shown_value: SharedString = match stops {
        Some((from, to)) => t!(
            cx,
            "theme-colour-gradient",
            from = to_hex(from),
            to = to_hex(to)
        ),
        None => SharedString::from(hex),
    };
    let main = h_flex()
        .gap_3()
        .items_center()
        .min_h(gpui_kit::rems(2.))
        .child(
            crate::ui::colour_picker(&row.picker, cx)
                .small()
                .accessibility_label(name),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().text_sm().truncate().child(name))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        // Changed is said in words, not only by the Reset beside it.
                        .child(if is_changed {
                            t!(cx, "theme-colour-changed", colour = shown_value)
                        } else {
                            shown_value
                        }),
                ),
        )
        // What turns a colour into a gradient, for a colour that can be one: on, the row's picker
        // is the first colour, and the second and the direction show under it.
        .children(row.to_picker.as_ref().map(|_| {
            Checkbox::new(SharedString::from(format!("gradient-{name}")))
                .small()
                .label(t!(cx, "theme-gradient"))
                .checked(stops.is_some())
                .on_click(move |is_on: &bool, window, cx| {
                    if let Some(first) = first {
                        set_gradient(name, *is_on, first, window, cx);
                    }
                })
        }))
        // Always there, off until the colour is changed: appearing would move the row's text and
        // shift what's under the pointer.
        .child(
            crate::ui::button(SharedString::from(format!("reset-{name}")))
                .xsmall()
                .ghost()
                .label(t!(cx, "theme-reset-colour"))
                .disabled(!is_changed)
                .on_click(move |_, window, cx| theme::set_colour(name, None, window, cx)),
        );
    // A gradient's second colour and its direction, under the row, lined up with its name.
    let gradient_line = match (&row.to_picker, stops) {
        (Some(to_picker), Some(_)) => {
            let direction = themes::gradient_direction(&value);
            let way = |id: &'static str, label: SharedString, way: Direction| {
                crate::ui::segment(
                    SharedString::from(format!("{id}-{name}")),
                    direction == Some(way),
                    cx,
                )
                .xsmall()
                .outline()
                .label(label)
                .on_click(move |_, window, cx| set_direction(name, way, window, cx))
            };
            Some(
                h_flex()
                    .gap_3()
                    .items_center()
                    .flex_wrap()
                    // The width of the picker and the gap beside it, so this line starts under
                    // the colour's name.
                    .pl(gpui_kit::rems(2.25))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(t!(cx, "theme-gradient-to")),
                    )
                    .child(
                        crate::ui::colour_picker(to_picker, cx)
                            .small()
                            .accessibility_label(t!(cx, "theme-gradient-to-colour", colour = name)),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(way(
                                "gradient-down",
                                t!(cx, "theme-gradient-down"),
                                Direction::Down,
                            ))
                            .child(way(
                                "gradient-across",
                                t!(cx, "theme-gradient-across"),
                                Direction::Across,
                            )),
                    ),
            )
        }
        _ => None,
    };
    v_flex()
        .gap_1()
        .child(main)
        .children(gradient_line)
        .into_any_element()
}

/// Every theme, the player's own last.
fn all_themes(cx: &App) -> Vec<ThemeId> {
    BuiltIn::ALL
        .into_iter()
        .map(ThemeId::BuiltIn)
        .chain(
            settings::get(cx)
                .own_themes
                .iter()
                .map(|theme| ThemeId::Own(theme.id)),
        )
        .collect()
}

/// The themes as menu items, the chosen one ticked (a check mark, not only a colour), with a
/// line before the player's own. `pick` is what choosing one does.
fn theme_items(
    menu: PopupMenu,
    themes: Vec<ThemeId>,
    chosen: Option<ThemeId>,
    pick: impl Fn(ThemeId, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> PopupMenu {
    let mut menu = menu;
    let mut was_built_in = true;
    for theme in themes {
        let is_own = matches!(theme, ThemeId::Own(_));
        if is_own && was_built_in {
            menu = menu.separator();
        }
        was_built_in = !is_own;
        let pick = pick.clone();
        menu = menu.item(
            PopupMenuItem::new(theme::name(theme, cx))
                .checked(chosen == Some(theme))
                .on_click(move |_, window, cx| pick(theme, window, cx)),
        );
    }
    menu
}

/// Whether a menu of this many items scrolls. Past 20, as the kit's own menus do: a scrolling
/// menu draws its scrollbar over the items and opens scrolled to the ticked one, which suits a
/// long list but hides part of a short one (the built-in themes and a few of the player's).
fn is_long(items: usize) -> bool {
    items > 20
}

/// The menu that chooses the theme: Same as the system, or any theme, always.
pub fn theme_menu(id: &'static str, cx: &App) -> impl IntoElement {
    let settings = settings::get(cx);
    // A theme shown for a picture is the one the menu names.
    let label = if let Some(theme) = theme::shown_for_now() {
        theme::name(theme, cx)
    } else if settings.follow_system {
        t!(cx, "settings-appearance-system")
    } else {
        theme::name(settings.theme, cx)
    };
    crate::ui::dropdown_button(id)
        .small()
        .outline()
        .label(label)
        .dropdown_menu(|menu, _, cx| chooser_items(menu, cx))
}

/// The items that choose the theme: Same as the system, then every theme (Settings, the theme
/// panel, and the sidebar's theme button).
pub fn chooser_items(menu: PopupMenu, cx: &App) -> PopupMenu {
    let settings = settings::get(cx);
    let themes = all_themes(cx);
    // Same as the system and the themes.
    let menu = menu
        .scrollable(is_long(themes.len() + 1))
        .item(
            PopupMenuItem::new(t!(cx, "settings-appearance-system"))
                .checked(settings.follow_system)
                .on_click(|_, window, cx| theme::follow_system(window, cx)),
        )
        .separator();
    let chosen = (!settings.follow_system).then_some(settings.theme);
    theme_items(menu, themes, chosen, theme::choose, cx)
}

/// The menu that chooses the theme for the system's light (or dark): the themes of that mode.
pub fn system_theme_menu(is_dark: bool, cx: &App) -> impl IntoElement {
    let settings = settings::get(cx);
    let chosen = if is_dark {
        settings.theme_for_dark
    } else {
        settings.theme_for_light
    };
    let id = if is_dark {
        "theme-for-dark"
    } else {
        "theme-for-light"
    };
    crate::ui::dropdown_button(id)
        .small()
        .outline()
        .label(theme::name(chosen, cx))
        .dropdown_menu(move |menu, _, cx| {
            let settings = settings::get(cx);
            let themes: Vec<ThemeId> = all_themes(cx)
                .into_iter()
                .filter(|theme| settings.is_dark(*theme) == Some(is_dark))
                .collect();
            theme_items(
                menu.scrollable(is_long(themes.len())),
                themes,
                Some(chosen),
                move |theme, window, cx| theme::choose_for_system(is_dark, theme, window, cx),
                cx,
            )
        })
}

/// Copy theme, Paste theme and, for the player's own, Delete theme…: in the panel, and on
/// Settings. They act on the theme shown.
pub fn theme_actions(shown: ThemeId, cx: &App) -> impl IntoElement {
    let delete = crate::ui::button("delete-theme")
        .small()
        .ghost()
        .label(t!(cx, "theme-delete"))
        .disabled(!matches!(shown, ThemeId::Own(_)))
        .on_click(move |_, window, cx| {
            if let ThemeId::Own(id) = shown {
                confirm_delete(id, window, cx);
            }
        });
    // Why it can't be used, rather than what it does (the label says that).
    let delete = match shown {
        ThemeId::BuiltIn(_) => delete.tip(t!(cx, "theme-delete-built-in")),
        ThemeId::Own(_) => delete,
    };
    h_flex()
        .gap_2()
        .flex_wrap()
        .child(
            crate::ui::button("copy-theme")
                .small()
                .ghost()
                .label(t!(cx, "theme-copy"))
                .tip(t!(cx, "theme-copy-tooltip"))
                .on_click(|_, window, cx| copy(window, cx)),
        )
        .child(
            crate::ui::button("paste-theme")
                .small()
                .ghost()
                .label(t!(cx, "theme-paste"))
                .tip(t!(cx, "theme-paste-tooltip"))
                .on_click(|_, window, cx| paste(window, cx)),
        )
        .child(delete)
}

/// Copies the theme shown as one line of text to share.
fn copy(window: &mut Window, cx: &mut App) {
    let text = theme::shared(theme::shown(cx), cx).to_text();
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    window.push_notification(
        Notification::new()
            .with_type(NotificationType::Success)
            .title(t!(cx, "theme-copied")),
        cx,
    );
}

/// Adds a theme shared as text, from the clipboard, to the player's own, and shows it. Nothing
/// is replaced, so nothing needs asking.
fn paste(window: &mut Window, cx: &mut App) {
    let pasted = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .and_then(|text| SharedTheme::from_text(&text));
    let Some(pasted) = pasted else {
        window.push_notification(
            Notification::new()
                .with_type(NotificationType::Error)
                .title(t!(cx, "theme-not-a-theme")),
            cx,
        );
        return;
    };
    let added = theme::add_shared(pasted, window, cx);
    window.push_notification(
        Notification::new()
            .with_type(NotificationType::Success)
            .title(t!(cx, "theme-added", theme = theme::name(added, cx))),
        cx,
    );
}

/// Asks before deleting one of the player's themes.
fn confirm_delete(id: u32, window: &mut Window, cx: &mut App) {
    let settings = settings::get(cx);
    let Some(own) = settings.own_theme(id) else {
        return;
    };
    let name = SharedString::from(own.name.clone());
    let based_on = theme::built_in_name(own.based_on, cx);
    window.open_alert_dialog(cx, move |alert, _, cx| {
        alert
            .title(t!(cx, "theme-delete-confirm-title", theme = name.clone()))
            .description(t!(
                cx,
                "theme-delete-confirm-description",
                based_on = based_on.clone()
            ))
            // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
            .footer(crate::ui::confirm_footer(
                t!(cx, "theme-delete-confirm"),
                crate::ui::Tone::Main,
                cx,
            ))
            .on_ok(move |_, window, cx| {
                theme::delete(id, window, cx);
                true
            })
    });
}

/// Opens the theme shown in a side panel.
pub fn open(window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| ThemeEditor::new(window, cx));
    window.open_sheet(cx, move |sheet, _, cx| {
        sheet
            .title(t!(cx, "theme"))
            // A side panel's width, and the gutter kept clear for its scrollbar (`pr_3`).
            .size(px(crate::pages::details::SHEET_WIDTH + 12.))
            .child(view.clone())
    });
}
