//! The editor's themes. A theme is one set of colours, light or dark: the built-in ones
//! (`BuiltIn`: Light and Dark, the app's own, and presets in `themes/presets/`), and the player's
//! own (`OwnTheme`), each made from a built-in one with some of its colours changed. A theme
//! keeps only the colours it changes, by the kit's name for each colour (`background`,
//! `sidebar.background`, `button.primary.hover.background` …: the names of a GPUI Kit theme
//! file), over the app's own light or dark theme (`truck.json`).
//!
//! A theme is shared as one line of JSON (`SharedTheme`):
//! `{"version":2,"name":"…","mode":"dark","colours":{…}}`.
//! This module is the data only; `theme.rs` applies it and `pages/theme_editor.rs` edits it.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use gpui_kit::Hsla;
use gpui_kit::component::{ThemeColor, ThemeConfigColors, try_parse_background, try_parse_color};

/// What a theme changes: a colour's name, and its colour as `#RRGGBB` (or `#RRGGBBAA` when it's
/// see-through).
pub type Colours = BTreeMap<String, String>;

/// What a theme changes of its shape, beyond colours: each `None` leaves it as the app has it
/// (`Shape::USUAL`). Named in a theme file as the kit names them: `radius`, `radius.lg`,
/// `shadow`, `font.size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    /// How round controls' corners are, in pixels.
    pub radius: Option<u8>,
    /// How round larger surfaces' corners are (dialogs, notifications), in pixels.
    pub radius_large: Option<u8>,
    /// Whether buttons and fields cast a slight shadow.
    pub has_shadows: Option<bool>,
    /// How large everything is: the base text size in pixels, which spacing follows.
    pub size: Option<u8>,
    /// Whether buttons are raised: a light edge top and left, a dark one bottom and right. The
    /// app draws these (`ui::button`), not the kit, so the key `bevel` is the app's own.
    pub has_bevels: Option<bool>,
}

/// The values a shape takes when it doesn't say, and what each can be.
pub struct ShapeLimits;

impl ShapeLimits {
    pub const RADIUS: std::ops::RangeInclusive<u8> = 0..=16;
    pub const RADIUS_LARGE: std::ops::RangeInclusive<u8> = 0..=24;
    pub const SIZE: std::ops::RangeInclusive<u8> = 14..=18;
}

impl Shape {
    /// The app's own shape: the kit's.
    pub const USUAL: Shape = Shape {
        radius: Some(6),
        radius_large: Some(8),
        has_shadows: Some(true),
        size: Some(16),
        has_bevels: Some(false),
    };

    pub fn is_empty(&self) -> bool {
        *self == Shape::default()
    }

    /// This shape, with what it doesn't say taken from `under`.
    pub fn over(self, under: Shape) -> Shape {
        Shape {
            radius: self.radius.or(under.radius),
            radius_large: self.radius_large.or(under.radius_large),
            has_shadows: self.has_shadows.or(under.has_shadows),
            size: self.size.or(under.size),
            has_bevels: self.has_bevels.or(under.has_bevels),
        }
    }

    /// As a theme file's JSON has it (only what it says).
    pub fn to_json(self) -> serde_json::Map<String, serde_json::Value> {
        let mut map = serde_json::Map::new();
        if let Some(radius) = self.radius {
            map.insert("radius".into(), radius.into());
        }
        if let Some(radius) = self.radius_large {
            map.insert("radius.lg".into(), radius.into());
        }
        if let Some(has_shadows) = self.has_shadows {
            map.insert("shadow".into(), has_shadows.into());
        }
        if let Some(size) = self.size {
            map.insert("font.size".into(), size.into());
        }
        if let Some(has_bevels) = self.has_bevels {
            map.insert("bevel".into(), has_bevels.into());
        }
        map
    }

    /// From a theme file's JSON: what's there and within its limits.
    pub fn from_json(value: &serde_json::Value) -> Shape {
        let number = |name: &str, limits: std::ops::RangeInclusive<u8>| {
            value
                .get(name)
                .and_then(|n| n.as_f64())
                .map(|n| n.round())
                .filter(|n| (0.0..=255.0).contains(n))
                .map(|n| n as u8)
                .filter(|n| limits.contains(n))
        };
        Shape {
            radius: number("radius", ShapeLimits::RADIUS),
            radius_large: number("radius.lg", ShapeLimits::RADIUS_LARGE),
            has_shadows: value.get("shadow").and_then(|shadow| shadow.as_bool()),
            size: number("font.size", ShapeLimits::SIZE),
            has_bevels: value.get("bevel").and_then(|bevel| bevel.as_bool()),
        }
    }

    /// Reads the settings file's `name value` for one part of a shape.
    pub fn read_part(&mut self, name: &str, value: &str) {
        let mut map = serde_json::Map::new();
        let value = match value {
            "true" => serde_json::Value::Bool(true),
            "false" => serde_json::Value::Bool(false),
            number => match number.parse::<u8>() {
                Ok(number) => number.into(),
                Err(_) => return,
            },
        };
        map.insert(name.to_string(), value);
        *self = Shape::from_json(&serde_json::Value::Object(map)).over(*self);
    }

    /// Each part it says, as the settings file writes it: `radius 4`.
    pub fn parts(self) -> Vec<(String, String)> {
        self.to_json()
            .into_iter()
            .map(|(name, value)| (name, value.to_string()))
            .collect()
    }
}

/// The themes that come with the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuiltIn {
    Light,
    Dark,
    /// A navy dashboard with amber instruments and glowing gradients.
    NightCab,
    /// Olive and gold, as desktop game launchers looked in the early 2000s.
    OldSteam,
    /// Beige windows and bright blue, as desktops looked in the early 2000s.
    Xp,
    /// Warm 70s and 80s: mustard and burnt orange on slate.
    Retro,
    /// Burnt orange on sun-faded cream.
    RetroLight,
}

impl BuiltIn {
    pub const ALL: [BuiltIn; 7] = [
        BuiltIn::Light,
        BuiltIn::Dark,
        BuiltIn::NightCab,
        BuiltIn::OldSteam,
        BuiltIn::Xp,
        BuiltIn::Retro,
        BuiltIn::RetroLight,
    ];

    /// Its name in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            BuiltIn::Light => "light",
            BuiltIn::Dark => "dark",
            BuiltIn::OldSteam => "old-steam",
            BuiltIn::Xp => "xp",
            BuiltIn::Retro => "retro",
            BuiltIn::RetroLight => "retro-light",
            BuiltIn::NightCab => "night-cab",
        }
    }

    fn file(self) -> Option<&'static str> {
        match self {
            BuiltIn::Light | BuiltIn::Dark => None,
            BuiltIn::OldSteam => Some(include_str!("../themes/presets/old-steam.json")),
            BuiltIn::Xp => Some(include_str!("../themes/presets/xp.json")),
            BuiltIn::Retro => Some(include_str!("../themes/presets/retro.json")),
            BuiltIn::RetroLight => Some(include_str!("../themes/presets/retro-light.json")),
            BuiltIn::NightCab => Some(include_str!("../themes/presets/night-cab.json")),
        }
    }

    pub fn is_dark(self) -> bool {
        !matches!(self, BuiltIn::Light | BuiltIn::Xp | BuiltIn::RetroLight)
    }

    /// What it changes from the app's own light or dark theme (nothing, for those two).
    pub fn colours(self) -> Colours {
        self.file()
            .and_then(SharedTheme::from_text)
            .map(|theme| theme.colours)
            .unwrap_or_default()
    }

    /// What it changes of the app's shape (nothing, for most).
    pub fn shape(self) -> Shape {
        self.file()
            .and_then(SharedTheme::from_text)
            .map(|theme| theme.shape)
            .unwrap_or_default()
    }

    /// The same theme in the other mode, when there's one (Retro and Retro light).
    pub fn other_mode(self) -> Option<BuiltIn> {
        match self {
            BuiltIn::Light => Some(BuiltIn::Dark),
            BuiltIn::Dark => Some(BuiltIn::Light),
            BuiltIn::Retro => Some(BuiltIn::RetroLight),
            BuiltIn::RetroLight => Some(BuiltIn::Retro),
            BuiltIn::OldSteam | BuiltIn::Xp | BuiltIn::NightCab => None,
        }
    }

    /// The app's own theme of a mode: what a pasted theme is made from.
    pub fn plain(is_dark: bool) -> BuiltIn {
        if is_dark {
            BuiltIn::Dark
        } else {
            BuiltIn::Light
        }
    }
}

/// A theme of the player's own: a built-in one with some colours changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnTheme {
    /// Its number, for the settings to point at it (never used again once it's deleted, within
    /// what the settings hold).
    pub id: u32,
    pub name: String,
    /// The built-in theme it was made from: its mode, and the colours a Reset goes back to.
    pub based_on: BuiltIn,
    /// The colours it changes from `based_on`.
    pub colours: Colours,
    /// What it changes of `based_on`'s shape.
    pub shape: Shape,
}

impl OwnTheme {
    /// Every colour it changes from the app's own light or dark theme: its base's, then its own.
    pub fn all_colours(&self) -> Colours {
        let mut colours = self.based_on.colours();
        colours.extend(self.colours.clone());
        colours
    }

    /// Its shape: its own changes over its base's.
    pub fn all_shape(&self) -> Shape {
        self.shape.over(self.based_on.shape())
    }
}

/// Which theme: a built-in one, or one of the player's own by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeId {
    BuiltIn(BuiltIn),
    Own(u32),
}

impl ThemeId {
    /// Its name in the settings file: a built-in theme's code, or `own-` and the number.
    pub fn code(self) -> String {
        match self {
            ThemeId::BuiltIn(theme) => theme.code().to_string(),
            ThemeId::Own(id) => format!("own-{id}"),
        }
    }

    pub fn from_code(code: &str) -> Option<ThemeId> {
        if let Some(id) = code.strip_prefix("own-") {
            return id.parse().ok().map(ThemeId::Own);
        }
        BuiltIn::ALL
            .into_iter()
            .find(|theme| theme.code() == code)
            .map(ThemeId::BuiltIn)
    }
}

/// The version of the shared text this app writes. Read leniently: what a newer one adds that
/// this one doesn't know is left out.
const TEXT_VERSION: u32 = 2;

/// A theme as it's shared: its name, light or dark, and every colour it changes from the app's
/// own theme of that mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedTheme {
    pub name: String,
    pub is_dark: bool,
    pub colours: Colours,
    pub shape: Shape,
}

impl SharedTheme {
    /// The theme as one line of text to share.
    pub fn to_text(&self) -> String {
        // Written by hand rather than through a map, so it reads in this order (serde_json sorts
        // a map's keys).
        format!(
            "{{\"version\":{TEXT_VERSION},\"name\":{},\"mode\":\"{}\",\"colours\":{}{}}}",
            // A string and a map of strings always turn into JSON.
            serde_json::to_string(&self.name).unwrap_or_else(|_| "\"\"".into()),
            if self.is_dark { "dark" } else { "light" },
            serde_json::to_string(&self.colours).unwrap_or_else(|_| "{}".into()),
            // Only when it changes the shape, so a theme of colours alone reads as before.
            if self.shape.is_empty() {
                String::new()
            } else {
                format!(
                    ",\"shape\":{}",
                    serde_json::Value::Object(self.shape.to_json())
                )
            },
        )
    }

    /// A theme from shared text, or `None` when the text holds none. The JSON may come with words
    /// around it (pasted from a message). Colours this app doesn't know, or can't read, are left
    /// out; colours in any form a theme file takes (`#fff`, `red-500`) are kept as `#RRGGBB`.
    /// The first version's text, a light and a dark half, gives its dark half (its light one
    /// when that's all it has).
    pub fn from_text(text: &str) -> Option<Self> {
        let start = text.find('{')?;
        let end = text.rfind('}')?;
        let value: serde_json::Value = serde_json::from_str(text.get(start..=end)?).ok()?;
        let name = value
            .get("name")
            .and_then(|name| name.as_str())
            .map(|name| name.trim().to_string())
            .unwrap_or_default();
        let (colours, is_dark) = if let Some(colours) = value.get("colours") {
            let is_dark = value.get("mode").and_then(|mode| mode.as_str()) != Some("light");
            (colours.as_object()?, is_dark)
        } else {
            let half = |mode: &str| {
                value
                    .get(mode)
                    .and_then(|half| half.as_object())
                    .filter(|half| !half.is_empty())
            };
            match (half("dark"), half("light")) {
                (Some(dark), _) => (dark, true),
                (None, Some(light)) => (light, false),
                (None, None) => return None,
            }
        };
        let colours = colours
            .iter()
            .filter(|(name, _)| is_known(name))
            .filter_map(|(name, colour)| {
                Some((name.clone(), colour_value(name, colour.as_str()?)?))
            })
            .collect();
        let shape = value.get("shape").map(Shape::from_json).unwrap_or_default();
        Some(Self {
            name,
            is_dark,
            colours,
            shape,
        })
    }
}

/// A colour as this module keeps it: `#RRGGBB`, or `#RRGGBBAA` when it's see-through.
pub fn to_hex(colour: Hsla) -> String {
    let rgba = gpui_kit::Rgba::from(colour);
    // Rounded, not cut off: a colour read from `#808080` gives `#808080` back.
    let byte = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
    let (r, g, b, a) = (byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a));
    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

/// Any colour a theme file takes (`#fff`, `#3b82f640`, `red-500`, `neutral-200/60`), as
/// `to_hex` writes it; `None` when it isn't a colour.
pub fn normalise(colour: &str) -> Option<String> {
    try_parse_color(colour.trim()).ok().map(to_hex)
}

/// One colour a theme can change: its name in a theme file, and the field of the kit's
/// `ThemeColor` that holds it once applied (to show what it is now).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColourName {
    pub name: &'static str,
    /// The kit's `ThemeColor` field that holds it; `None` for the app's own colours
    /// (`APP_COLOURS`), which the kit doesn't know.
    field: Option<&'static str>,
    /// Whether the kit draws it as a gradient when a theme gives it one (`GRADIENT_FIELDS`).
    pub can_be_gradient: bool,
}

/// The kit's colours that a theme can give a gradient, `linear-gradient(180deg, #A, #B)`: those
/// it reads as a background (`apply_background_color!` in its `theme/schema.rs`). Any other takes
/// only a colour, and a gradient given to one would be dropped by the kit for its default.
const GRADIENT_FIELDS: [&str; 52] = [
    "background",
    "muted",
    "button",
    "primary",
    "button_primary",
    "button_primary_hover",
    "button_primary_active",
    "secondary",
    "button_secondary",
    "button_secondary_hover",
    "button_secondary_active",
    "success",
    "info",
    "info_active",
    "warning",
    "accent",
    "accordion",
    "danger",
    "danger_active",
    "drop_target",
    "list",
    "list_even",
    "list_head",
    "list_hover",
    "popover",
    "progress_bar",
    "scrollbar",
    "scrollbar_thumb",
    "scrollbar_thumb_hover",
    "selection",
    "sidebar_accent",
    "sidebar_primary",
    "skeleton",
    "slider_bar",
    "slider_thumb",
    "switch",
    "switch_thumb",
    "tab",
    "tab_active",
    "tab_bar",
    "tab_bar_segmented",
    "table",
    "table_active",
    "table_even",
    "table_head",
    "table_foot",
    "table_hover",
    "title_bar",
    "status_bar",
    "overlay",
    "success_hover",
    "warning_hover",
];

/// Whether this colour can be a gradient.
pub fn can_be_gradient(name: &str) -> bool {
    colour_names()
        .iter()
        .any(|colour| colour.name == name && colour.can_be_gradient)
}

/// A value for a colour as a theme keeps it: a colour as `to_hex` writes it, or, for a colour
/// that can be one, a gradient as the kit reads it (spaces tidied). `None` when it's neither.
pub fn colour_value(name: &str, value: &str) -> Option<String> {
    if let Some(colour) = normalise(value) {
        return Some(colour);
    }
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let is_gradient = value.to_ascii_lowercase().starts_with("linear-gradient(");
    (is_gradient && can_be_gradient(name) && try_parse_background(&value).is_ok()).then_some(value)
}

/// Which way a gradient runs, as the theme panel offers it: down the control or across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// From the top to the bottom (`180deg`).
    Down,
    /// From the left to the right (`90deg`).
    Across,
}

impl Direction {
    fn degrees(self) -> u16 {
        match self {
            Direction::Down => 180,
            Direction::Across => 90,
        }
    }
}

/// A gradient as a theme keeps it: `linear-gradient(180deg, #FROM, #TO)`.
pub fn gradient(direction: Direction, from: Hsla, to: Hsla) -> String {
    format!(
        "linear-gradient({}deg, {}, {})",
        direction.degrees(),
        to_hex(from),
        to_hex(to)
    )
}

/// Which way a gradient runs, when it's one the panel offers (`None` for another angle, as a
/// pasted theme can have, or for a plain colour).
pub fn gradient_direction(value: &str) -> Option<Direction> {
    gradient_stops(value)?;
    let inner = value.trim().strip_prefix("linear-gradient(")?;
    let first = inner.split(',').next()?.trim().to_ascii_lowercase();
    match first.as_str() {
        "180deg" | "to bottom" => Some(Direction::Down),
        "90deg" | "to right" => Some(Direction::Across),
        // No angle: the kit's default, top to bottom.
        _ if first.starts_with('#') || try_parse_color(&first).is_ok() => Some(Direction::Down),
        _ => None,
    }
}

/// A gradient's two colours, from and to; `None` for a plain colour or what isn't one.
pub fn gradient_stops(value: &str) -> Option<(Hsla, Hsla)> {
    let inner = value
        .trim()
        .strip_prefix("linear-gradient(")?
        .strip_suffix(')')?;
    // Commas inside a stop's own brackets (none in hex colours, but `rgb(…)` would have them)
    // aren't the gradient's.
    let mut parts: Vec<&str> = Vec::new();
    let (mut depth, mut start) = (0usize, 0usize);
    for (at, ch) in inner.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(inner[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(inner[start..].trim());
    let stops = &parts[parts.len().checked_sub(2)?..];
    // A stop is a colour, then perhaps where it stands (`#fff 20%`).
    let colour = |stop: &str| try_parse_color(stop.split_whitespace().next()?).ok();
    Some((colour(stops[0])?, colour(stops[1])?))
}

/// Every colour a theme can change, by name, in the kit's order. Taken from the kit's own types
/// (`ThemeConfigColors`, the theme file, and `ThemeColor`, the applied colours), so a kit upgrade
/// brings its new colours along. A name that changes nothing in this kit version
/// (`group_box.title.foreground`) isn't offered.
pub fn colour_names() -> &'static [ColourName] {
    static NAMES: LazyLock<Vec<ColourName>> = LazyLock::new(|| {
        let fields = applied_fields();
        theme_file_names()
            .into_iter()
            .filter_map(|name| {
                let field = field_for(&name);
                // Leaked once: the list lives as long as the app, and `&'static str` keeps it
                // cheap to hand around.
                let field: &'static str = fields.iter().find(|known| **known == field)?;
                Some(ColourName {
                    name: name.leak(),
                    field: Some(field),
                    can_be_gradient: GRADIENT_FIELDS.contains(&field),
                })
            })
            .chain(APP_COLOURS.iter().map(|(name, _)| ColourName {
                name,
                field: None,
                can_be_gradient: false,
            }))
            .collect()
    });
    &NAMES
}

/// Colours the app draws itself, beyond the kit's, and what they are when a theme doesn't say:
/// a bevel's light and dark edges (`ui::button`), see-through white and black by default so they
/// light and shade whatever colour a control is. Named like the kit's, and kept and shared with
/// them; the kit is never given them.
pub const APP_COLOURS: [(&str, &str); 2] =
    [("bevel.light", "#FFFFFF59"), ("bevel.dark", "#00000073")];

/// Whether a colour is one of the app's own, not the kit's.
pub fn is_app_colour(name: &str) -> bool {
    APP_COLOURS.iter().any(|(known, _)| *known == name)
}

/// One of the app's own colours in a theme: the theme's, or its usual one.
pub fn app_colour(name: &str, values: &Colours) -> Hsla {
    let usual = APP_COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map_or("#00000000", |(_, usual)| *usual);
    values
        .get(name)
        .and_then(|value| try_parse_color(value).ok())
        .or_else(|| try_parse_color(usual).ok())
        .unwrap_or_default()
}

/// Whether the app knows this colour name.
pub fn is_known(name: &str) -> bool {
    colour_names().iter().any(|known| known.name == name)
}

/// Every colour name a theme file takes, from the kit's type for it.
fn theme_file_names() -> Vec<String> {
    match serde_json::to_value(ThemeConfigColors::default()) {
        Ok(serde_json::Value::Object(map)) => map.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

/// Every field of the kit's applied colours.
fn applied_fields() -> Vec<&'static str> {
    match serde_json::to_value(ThemeColor::default()) {
        Ok(serde_json::Value::Object(map)) => map
            .keys()
            .map(|field| -> &'static str { field.clone().leak() })
            .collect(),
        _ => Vec::new(),
    }
}

/// The `ThemeColor` field a theme file's name sets. The kit names them alike: dots become
/// underscores, the base palette drops `base.`, and a `.background` at the end is left off
/// (`list.active.background` → `list_active`). Two don't follow that.
fn field_for(name: &str) -> String {
    match name {
        "input.border" => "input".into(),
        "slider.background" => "slider_bar".into(),
        _ => {
            let name = name.strip_prefix("base.").unwrap_or(name);
            let name = name.strip_suffix(".background").unwrap_or(name);
            name.replace('.', "_")
        }
    }
}

/// Every colour as it's applied now, by name: the kit's from its applied colours, the app's own
/// from the theme's `values` (every colour it changes).
pub fn applied(colours: &ThemeColor, values: &Colours) -> HashMap<&'static str, Hsla> {
    let Ok(serde_json::Value::Object(fields)) = serde_json::to_value(colours) else {
        return HashMap::new();
    };
    colour_names()
        .iter()
        .filter_map(|colour| {
            let Some(field) = colour.field else {
                return Some((colour.name, app_colour(colour.name, values)));
            };
            let value = fields.get(field)?.clone();
            let rgba: gpui_kit::Rgba = serde_json::from_value(value).ok()?;
            Some((colour.name, Hsla::from(rgba)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_applied_colour_has_one_name() {
        let names = colour_names();
        assert!(names.len() > 100, "only {} colours found", names.len());
        let fields = applied_fields();
        for field in &fields {
            let count = names
                .iter()
                .filter(|name| name.field == Some(*field))
                .count();
            assert_eq!(count, 1, "the kit's colour `{field}` has {count} names");
        }
        assert!(!is_known("group_box.title.foreground"));
        assert!(is_known("sidebar.background"));
        assert!(is_known("input.border"));
        assert!(is_known("bevel.light") && is_app_colour("bevel.dark"));
    }

    #[test]
    fn reads_what_it_writes() {
        let mut colours = Colours::new();
        colours.insert("background".into(), "#FFF8E7".into());
        colours.insert("overlay".into(), "#00000040".into());
        let theme = SharedTheme {
            name: "Night \"shift\"".into(),
            is_dark: true,
            colours,
            shape: Shape {
                radius: Some(0),
                has_shadows: Some(false),
                ..Shape::default()
            },
        };
        let text = theme.to_text();
        assert!(text.starts_with("{\"version\":2,\"name\":"));
        assert!(!text.contains('\n'));
        assert_eq!(SharedTheme::from_text(&text), Some(theme));
    }

    #[test]
    fn reads_leniently() {
        let pasted = r##"My theme: {"version":2,"mode":"light","colours":{"background":"#fff","sidebar.background":"red-500","nonsense":"#000","border":"not a colour"}} enjoy!"##;
        let theme = SharedTheme::from_text(pasted).expect("a theme");
        assert!(!theme.is_dark);
        assert_eq!(theme.name, "");
        assert_eq!(
            theme.colours.get("background").map(String::as_str),
            Some("#FFFFFF")
        );
        assert!(theme.colours.contains_key("sidebar.background"));
        assert!(!theme.colours.contains_key("nonsense"));
        assert!(!theme.colours.contains_key("border"));

        // The first version's halves: the dark one, or the light one when that's all.
        let both =
            r##"{"version":1,"light":{"background":"#FFFFFF"},"dark":{"background":"#000000"}}"##;
        let theme = SharedTheme::from_text(both).expect("a theme");
        assert!(theme.is_dark);
        assert_eq!(
            theme.colours.get("background").map(String::as_str),
            Some("#000000")
        );
        let light = r##"{"version":1,"light":{"background":"#FFFFFF"},"dark":{}}"##;
        assert!(!SharedTheme::from_text(light).expect("a theme").is_dark);

        assert_eq!(SharedTheme::from_text("hello"), None);
        assert_eq!(SharedTheme::from_text("{\"name\":\"x\"}"), None);
        assert_eq!(SharedTheme::from_text("{broken"), None);
    }

    #[test]
    fn every_built_in_theme_reads_whole() {
        for theme in BuiltIn::ALL {
            assert_eq!(
                ThemeId::from_code(theme.code()),
                Some(ThemeId::BuiltIn(theme))
            );
            let Some(file) = theme.file() else {
                assert!(theme.colours().is_empty());
                continue;
            };
            let read = SharedTheme::from_text(file).expect("a theme");
            assert_eq!(read.is_dark, theme.is_dark(), "{theme:?}'s mode");
            // Nothing in the file was left out as unknown or unreadable, and it sets most
            // colours, not a handful (an `if`, as the key check in `i18n` takes an `assert!`
            // message for a text key).
            let file: serde_json::Value = serde_json::from_str(file).expect("JSON");
            let written = file["colours"]
                .as_object()
                .map_or(0, |colours| colours.len());
            assert_eq!(read.colours.len(), written, "{theme:?} lost colours");
            if written <= 50 {
                panic!("{theme:?} has only {written} colours");
            }
            // The kit draws the scrollbar over the content: a track that isn't see-through
            // covers the edge of whatever scrolls.
            let track = read.colours.get("scrollbar.background").map(String::as_str);
            assert!(
                track.is_none_or(|track| track.len() == 9 && track.ends_with("00")),
                "{theme:?}'s scrollbar track covers what scrolls: {track:?}"
            );
        }
        assert_eq!(ThemeId::from_code("own-12"), Some(ThemeId::Own(12)));
        assert_eq!(ThemeId::from_code("nope"), None);
    }

    /// How well two colours tell apart, 1 (not at all) to 21 (black on white), as WCAG counts it.
    /// A see-through text colour is taken over its ground, and a see-through ground over `under`.
    fn contrast(text: &str, ground: &str, under: &str) -> f32 {
        let channels = |hex: &str| -> [f32; 4] {
            let rgba = gpui_kit::Rgba::from(try_parse_color(hex).expect("a colour"));
            [rgba.r, rgba.g, rgba.b, rgba.a]
        };
        // A gradient is as hard to read as its worse end: callers pass each end in turn.
        debug_assert!(!text.starts_with("linear") && !ground.starts_with("linear"));
        let over = |top: [f32; 4], below: [f32; 4]| -> [f32; 4] {
            let a = top[3];
            [
                top[0] * a + below[0] * (1. - a),
                top[1] * a + below[1] * (1. - a),
                top[2] * a + below[2] * (1. - a),
                1.,
            ]
        };
        let lightness = |c: [f32; 4]| {
            let linear = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
        };
        let ground = over(channels(ground), channels(under));
        let text = over(channels(text), ground);
        let (a, b) = (lightness(text), lightness(ground));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Every preset's text reads on what it's drawn on: 4.5 to 1 for text, 3 to 1 for marks
    /// (the accent drawn on the page: tags, checks, a selected row's line).
    #[test]
    fn every_preset_reads_well() {
        // (text, ground, at least)
        let pairs = [
            ("foreground", "background", 4.5),
            ("muted.foreground", "background", 4.5),
            ("sidebar.foreground", "sidebar.background", 4.5),
            ("muted.foreground", "sidebar.background", 4.5),
            (
                "sidebar.accent.foreground",
                "sidebar.accent.background",
                4.5,
            ),
            ("muted.foreground", "sidebar.accent.background", 4.5),
            ("primary.foreground", "primary.background", 4.5),
            ("primary.background", "background", 3.0),
            ("primary.background", "sidebar.accent.background", 3.0),
            ("secondary.foreground", "secondary.background", 4.5),
            ("accent.foreground", "accent.background", 4.5),
            ("foreground", "list.active.background", 4.5),
            ("foreground", "table.active.background", 4.5),
            ("foreground", "list.hover.background", 4.5),
            ("foreground", "table.even.background", 4.5),
            ("table.head.foreground", "table.head.background", 4.5),
            ("tab.foreground", "tab_bar.background", 4.5),
            ("tab.active.foreground", "tab.active.background", 4.5),
            ("popover.foreground", "popover.background", 4.5),
            ("danger.background", "background", 3.0),
        ];
        let mut failing = Vec::new();
        for theme in BuiltIn::ALL {
            let colours = theme.colours();
            let Some(page) = colours.get("background") else {
                continue;
            };
            for (text, ground, least) in pairs {
                let (Some(text_colour), Some(ground_colour)) =
                    (colours.get(text), colours.get(ground))
                else {
                    continue;
                };
                // Each end of a gradient, against each end of the other.
                let ends = |value: &str| -> Vec<String> {
                    match gradient_stops(value) {
                        Some((from, to)) => vec![to_hex(from), to_hex(to)],
                        None => vec![value.to_string()],
                    }
                };
                let page_ends = ends(page);
                for text_end in ends(text_colour) {
                    for ground_end in ends(ground_colour) {
                        let ratio = contrast(&text_end, &ground_end, &page_ends[0]);
                        if ratio < least {
                            failing
                                .push(format!("{theme:?}: {text} on {ground} is {ratio:.1} to 1"));
                        }
                    }
                }
            }
        }
        assert!(failing.is_empty(), "{failing:#?}");
    }

    #[test]
    fn reads_a_shape_within_its_limits() {
        let shape = Shape::from_json(&serde_json::json!({
            "radius": 3, "radius.lg": 99, "shadow": false, "font.size": 12
        }));
        assert_eq!(shape.radius, Some(3));
        assert_eq!(shape.radius_large, None, "past its limit");
        assert_eq!(shape.has_shadows, Some(false));
        assert_eq!(shape.size, None, "past its limit");
        let mut read = Shape::default();
        read.read_part("radius", "4");
        read.read_part("shadow", "true");
        read.read_part("font.size", "nonsense");
        read.read_part("bevel", "true");
        assert_eq!(read.has_bevels, Some(true));
        assert_eq!(read.radius, Some(4));
        assert_eq!(read.has_shadows, Some(true));
        assert_eq!(read.size, None);
        // What a shape doesn't say comes from under it.
        assert_eq!(read.over(Shape::USUAL).size, Some(16));
    }

    #[test]
    fn takes_gradients_only_where_the_kit_draws_them() {
        let gradient = "linear-gradient(180deg,  #FFFFFF, #C6D3F7)";
        assert_eq!(
            colour_value("table.head.background", gradient).as_deref(),
            Some("linear-gradient(180deg, #FFFFFF, #C6D3F7)")
        );
        // The kit reads the border as a colour only.
        assert_eq!(colour_value("border", gradient), None);
        assert_eq!(
            colour_value("table.head.background", "linear-gradient(nonsense)"),
            None
        );
        let (from, to) = gradient_stops(gradient).expect("two colours");
        assert_eq!(
            (to_hex(from), to_hex(to)),
            ("#FFFFFF".into(), "#C6D3F7".into())
        );
        assert_eq!(gradient_stops("#FFFFFF"), None);
        assert_eq!(gradient_direction(gradient), Some(Direction::Down));
        assert_eq!(
            gradient_direction("linear-gradient(to right, #000, #fff)"),
            Some(Direction::Across)
        );
        assert_eq!(
            gradient_direction("linear-gradient(#000, #fff)"),
            Some(Direction::Down)
        );
        assert_eq!(
            gradient_direction("linear-gradient(45deg, #000, #fff)"),
            None
        );
        let made = super::gradient(Direction::Across, from, to);
        assert_eq!(made, "linear-gradient(90deg, #FFFFFF, #C6D3F7)");
        assert_eq!(
            colour_value("table.head.background", &made).as_deref(),
            Some(made.as_str())
        );
    }

    #[test]
    fn hex_round_trips() {
        for hex in ["#808080", "#F59E0B", "#000000", "#FFFFFF", "#3B82F640"] {
            assert_eq!(normalise(hex).as_deref(), Some(hex));
        }
        assert_eq!(normalise("#abc").as_deref(), Some("#AABBCC"));
        assert_eq!(normalise("banana"), None);
    }
}
