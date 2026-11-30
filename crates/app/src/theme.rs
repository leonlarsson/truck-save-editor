//! The app's look: GPUI Kit's default theme with our amber accent (`themes/truck.json`), in light
//! and dark, and the themes made from those (`themes.rs`): the presets and the player's own. The
//! theme shown is the one chosen, or the one chosen for the system's light or dark. Every colour
//! in the UI comes from these tokens, through `cx.theme()`.

use std::rc::Rc;

use gpui_kit::{
    App, Global, SharedString, Window,
    component::{Theme, ThemeConfig, ThemeMode, ThemeRegistry},
};

use crate::i18n::t;
use crate::settings::Settings;
use crate::themes::{BuiltIn, Colours, OwnTheme, Shape, SharedTheme, ThemeId};

/// The app's own light and dark themes, as `truck.json` has them: every other theme is made from
/// one of them.
struct BaseThemes {
    light: Rc<ThemeConfig>,
    dark: Rc<ThemeConfig>,
}

impl Global for BaseThemes {}

const THEMES: &str = include_str!("../themes/truck.json");
const LIGHT: &str = "Truck Light";
const DARK: &str = "Truck Dark";

/// Registers our themes and shows the one chosen.
pub fn init(cx: &mut App) {
    let registry = ThemeRegistry::global_mut(cx);
    if let Err(error) = registry.load_themes_from_str(THEMES) {
        // The JSON is compiled in, so this only fails if it was edited badly; the defaults still work.
        eprintln!("Couldn't load the app theme, using the default one: {error}");
        return;
    }
    let light = registry.themes().get(LIGHT).cloned();
    let dark = registry.themes().get(DARK).cloned();

    if let (Some(light), Some(dark)) = (light, dark) {
        cx.set_global(BaseThemes { light, dark });
    }
    show(None, cx);

    // Development builds only: `TSE_THEME=dark` or `light` shows the theme for that mode, so a
    // screenshot can show either.
    if cfg!(debug_assertions) {
        match std::env::var("TSE_THEME").as_deref() {
            Ok("dark") => Theme::change(ThemeMode::Dark, None, cx),
            Ok("light") => Theme::change(ThemeMode::Light, None, cx),
            _ => {}
        }
    }
}

thread_local! {
    /// The bevel of the theme shown, its light and dark edges, or `None` when it has none
    /// (`ui::button` reads it): set each time a theme is shown. A plain value, since a button is
    /// built where there's no `App` to ask, and the theme shown only changes through `show` and
    /// `show_mode`.
    static BEVEL: std::cell::Cell<Option<(gpui_kit::Hsla, gpui_kit::Hsla)>> =
        const { std::cell::Cell::new(None) };
}

/// The theme shown's bevel: its light and dark edges, or `None` when its controls are flat.
pub fn bevel() -> Option<(gpui_kit::Hsla, gpui_kit::Hsla)> {
    BEVEL.with(|cell| cell.get())
}

/// Whether the theme shown has bevels on its controls.
#[cfg(test)]
pub fn has_bevels() -> bool {
    bevel().is_some()
}

/// Notes the shown theme's bevel for `bevel`, once the kit shows it.
fn note_bevels(cx: &App) {
    let settings = crate::settings::get(cx);
    let theme = shown(cx);
    let bevel = shape(theme, &settings)
        .has_bevels
        .unwrap_or(false)
        .then(|| {
            let values = colours(theme, &settings);
            (
                crate::themes::app_colour("bevel.light", &values),
                crate::themes::app_colour("bevel.dark", &values),
            )
        });
    BEVEL.with(|cell| cell.set(bevel));
}

/// Shows the theme the settings choose: the one chosen, or the system's light or dark one.
pub fn show(window: Option<&mut Window>, cx: &mut App) {
    install(cx);
    let settings = crate::settings::get(cx);
    if settings.follow_system {
        Theme::sync_system_appearance(window, cx);
    } else {
        let mode = if settings.is_dark(settings.theme) == Some(true) {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, window, cx);
    }
    fit_sheets(cx);
    note_bevels(cx);
}

/// Shows the theme for light or dark, for now: the one chosen if it's of that mode, else the
/// system's choice for it. Not kept (`TSE_SCRIPT`'s `theme dark`, for pictures).
pub fn show_mode(is_dark: bool, window: &mut Window, cx: &mut App) {
    install(cx);
    let mode = if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, Some(window), cx);
    fit_sheets(cx);
    note_bevels(cx);
}

/// Shows a theme for now, whatever the settings say, and keeps nothing (`TSE_SCRIPT`'s
/// `theme night-cab`, for pictures of each theme). The next `show` or `show_mode` puts the
/// settings' themes back.
pub fn show_for_now(theme: ThemeId, window: &mut Window, cx: &mut App) {
    let Some(base) = cx.try_global::<BaseThemes>() else {
        return;
    };
    let settings = crate::settings::get(cx);
    let is_dark = settings.is_dark(theme).unwrap_or(false);
    let base = if is_dark { &base.dark } else { &base.light };
    let config = with_colours(base, &colours(theme, &settings), shape(theme, &settings));
    Theme::update(cx, |shown| {
        if is_dark {
            shown.dark_theme = config;
        } else {
            shown.light_theme = config;
        }
    });
    let mode = if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, Some(window), cx);
    fit_sheets(cx);
    SHOWN_FOR_NOW.with(|cell| cell.set(Some(theme)));
    let has_bevels = shape(theme, &settings).has_bevels.unwrap_or(false);
    let values = colours(theme, &settings);
    BEVEL.with(|cell| {
        cell.set(has_bevels.then(|| {
            (
                crate::themes::app_colour("bevel.light", &values),
                crate::themes::app_colour("bevel.dark", &values),
            )
        }))
    });
}

/// Side panels (sheets) reach the top of the window. The kit leaves room for a title bar drawn by
/// the app; this app uses the system's, so that room was an empty strip.
fn fit_sheets(cx: &mut App) {
    Theme::global_mut(cx).sheet.margin_top = gpui_kit::px(0.);
}

/// Puts the themes for light and dark into the kit, which shows one by its mode: the chosen
/// theme in its mode's place, and the system's choice in the other.
fn install(cx: &mut App) {
    // The settings' themes again, in place of one shown for now.
    SHOWN_FOR_NOW.with(|cell| cell.set(None));
    let Some(base) = cx.try_global::<BaseThemes>() else {
        return;
    };
    let settings = crate::settings::get(cx);
    let (mut for_light, mut for_dark) = (settings.theme_for_light, settings.theme_for_dark);
    if !settings.follow_system {
        match settings.is_dark(settings.theme) {
            Some(true) => for_dark = settings.theme,
            Some(false) => for_light = settings.theme,
            None => {}
        }
    }
    let light = with_colours(
        &base.light,
        &colours(for_light, &settings),
        shape(for_light, &settings),
    );
    let dark = with_colours(
        &base.dark,
        &colours(for_dark, &settings),
        shape(for_dark, &settings),
    );
    Theme::update(cx, |theme| {
        theme.light_theme = light;
        theme.dark_theme = dark;
    });
}

/// Every colour a theme changes from the app's own theme of its mode.
pub fn colours(theme: ThemeId, settings: &Settings) -> Colours {
    match theme {
        ThemeId::BuiltIn(theme) => theme.colours(),
        ThemeId::Own(id) => settings
            .own_theme(id)
            .map(OwnTheme::all_colours)
            .unwrap_or_default(),
    }
}

/// A theme's shape: what it says, the app's own for the rest.
pub fn shape(theme: ThemeId, settings: &Settings) -> Shape {
    let said = match theme {
        ThemeId::BuiltIn(theme) => theme.shape(),
        ThemeId::Own(id) => settings
            .own_theme(id)
            .map(OwnTheme::all_shape)
            .unwrap_or_default(),
    };
    said.over(Shape::USUAL)
}

/// A theme with some of its colours and its shape changed. Through the theme file's JSON, since
/// that's where colours have names; a colour a button or a list takes from another
/// (`button.primary.background` from `primary.background`) follows a change to that one, as in
/// any theme file. Every part of the shape is set, even the app's own: the kit keeps a part a
/// theme doesn't set from the theme shown before, so square corners would outlive their theme.
fn with_colours(base: &Rc<ThemeConfig>, colours: &Colours, shape: Shape) -> Rc<ThemeConfig> {
    let Ok(mut value) = serde_json::to_value(base.as_ref()) else {
        return base.clone();
    };
    if let Some(theme) = value.as_object_mut() {
        theme.extend(shape.to_json());
    }
    if let Some(theme_colours) = value.get_mut("colors").and_then(|c| c.as_object_mut()) {
        // The app's own colours (a bevel's) are the app's to draw, not the kit's.
        for (name, colour) in colours
            .iter()
            .filter(|(name, _)| !crate::themes::is_app_colour(name))
        {
            theme_colours.insert(name.clone(), serde_json::Value::String(colour.clone()));
        }
    }
    match serde_json::from_value::<ThemeConfig>(value) {
        Ok(config) => Rc::new(config),
        Err(error) => {
            eprintln!("Couldn't apply the theme's colours: {error}");
            base.clone()
        }
    }
}

thread_local! {
    /// A theme shown for now by `show_for_now` (for pictures), which `shown` reports until the
    /// next `show` or `show_mode` puts the settings' themes back.
    static SHOWN_FOR_NOW: std::cell::Cell<Option<ThemeId>> = const { std::cell::Cell::new(None) };
}

/// A theme shown for now (for pictures), if one is.
pub fn shown_for_now() -> Option<ThemeId> {
    SHOWN_FOR_NOW.with(|cell| cell.get())
}

/// The theme shown now.
pub fn shown(cx: &App) -> ThemeId {
    if let Some(theme) = SHOWN_FOR_NOW.with(|cell| cell.get()) {
        return theme;
    }
    let settings = crate::settings::get(cx);
    if !settings.follow_system {
        settings.theme
    } else if Theme::global(cx).is_dark() {
        settings.theme_for_dark
    } else {
        settings.theme_for_light
    }
}

/// A theme's name: a built-in one's in the app's language, the player's as they named it.
pub fn name(theme: ThemeId, cx: &App) -> SharedString {
    match theme {
        ThemeId::BuiltIn(theme) => built_in_name(theme, cx),
        ThemeId::Own(id) => crate::settings::get(cx)
            .own_theme(id)
            .map(|theme| SharedString::from(theme.name.clone()))
            .unwrap_or_default(),
    }
}

pub fn built_in_name(theme: BuiltIn, cx: &App) -> SharedString {
    match theme {
        BuiltIn::Light => t!(cx, "theme-builtin-light"),
        BuiltIn::Dark => t!(cx, "theme-builtin-dark"),
        BuiltIn::OldSteam => t!(cx, "theme-old-steam"),
        BuiltIn::Xp => t!(cx, "theme-xp"),
        BuiltIn::Retro => t!(cx, "theme-retro"),
        BuiltIn::RetroLight => t!(cx, "theme-retro-light"),
        BuiltIn::NightCab => t!(cx, "theme-night-cab"),
    }
}

/// Shows a theme, always, whatever the system's light or dark.
pub fn choose(theme: ThemeId, window: &mut Window, cx: &mut App) {
    crate::settings::update(cx, |settings| {
        settings.follow_system = false;
        settings.theme = theme;
    });
    show(Some(window), cx);
}

/// Follows the system's light or dark, with the theme chosen for each.
pub fn follow_system(window: &mut Window, cx: &mut App) {
    crate::settings::update(cx, |settings| settings.follow_system = true);
    show(Some(window), cx);
}

/// Chooses the theme used when the system is light (or dark), and shows it.
pub fn choose_for_system(is_dark: bool, theme: ThemeId, window: &mut Window, cx: &mut App) {
    crate::settings::update(cx, |settings| {
        if is_dark {
            settings.theme_for_dark = theme;
        } else {
            settings.theme_for_light = theme;
        }
        settings.drop_missing_themes();
    });
    show(Some(window), cx);
}

/// Switches to the other mode of the theme shown (Retro to Retro light; a theme of the player's
/// own to the other mode of the one it was made from), or, for a theme with no other mode, to
/// the system's choice for the other mode. From then on, always that one.
pub fn toggle_mode(window: &mut Window, cx: &mut App) {
    let settings = crate::settings::get(cx);
    let built_in = match shown(cx) {
        ThemeId::BuiltIn(theme) => Some(theme),
        ThemeId::Own(id) => settings.own_theme(id).map(|theme| theme.based_on),
    };
    let next = match built_in.and_then(BuiltIn::other_mode) {
        Some(theme) => ThemeId::BuiltIn(theme),
        None if Theme::global(cx).is_dark() => settings.theme_for_light,
        None => settings.theme_for_dark,
    };
    choose(next, window, cx);
}

/// The player's theme a change to the theme shown goes to: the theme shown when it's theirs;
/// for a built-in one, a copy of it, the player's own, shown and chosen in its place.
fn own_to_change(cx: &mut App) -> u32 {
    match shown(cx) {
        ThemeId::Own(id) => id,
        ThemeId::BuiltIn(theme) => {
            let copy_name = t!(cx, "theme-copy-name", theme = built_in_name(theme, cx)).to_string();
            let id = add_own(copy_name, theme, Colours::new(), Shape::default(), cx);
            take_place_of_shown(ThemeId::Own(id), cx);
            id
        }
    }
}

/// Changes one colour of the theme shown (`None`: back to what its theme was made from), and
/// shows it. A built-in theme isn't changed: a copy of it is made, the player's own, and that's
/// shown and changed in its place.
pub fn set_colour(name: &str, colour: Option<String>, window: &mut Window, cx: &mut App) {
    if colour.is_none() && matches!(shown(cx), ThemeId::BuiltIn(_)) {
        return;
    }
    let id = own_to_change(cx);
    crate::settings::update(cx, |settings| {
        if let Some(theme) = settings.own_themes.iter_mut().find(|theme| theme.id == id) {
            match colour {
                Some(colour) => theme.colours.insert(name.to_string(), colour),
                None => theme.colours.remove(name),
            };
        }
    });
    show(Some(window), cx);
}

/// Changes the shape of the theme shown, as `set_colour` changes a colour: `change` gets the
/// player's theme's own shape changes (a part set to `None` goes back to its base's).
pub fn set_shape(change: impl FnOnce(&mut Shape), window: &mut Window, cx: &mut App) {
    let id = own_to_change(cx);
    crate::settings::update(cx, |settings| {
        if let Some(theme) = settings.own_themes.iter_mut().find(|theme| theme.id == id) {
            change(&mut theme.shape);
        }
    });
    show(Some(window), cx);
}

/// Puts a theme where the one shown is chosen: the theme chosen, or the system's choice for its
/// mode.
fn take_place_of_shown(theme: ThemeId, cx: &mut App) {
    let is_dark = Theme::global(cx).is_dark();
    crate::settings::update(cx, |settings| {
        if !settings.follow_system {
            settings.theme = theme;
        } else if is_dark {
            settings.theme_for_dark = theme;
        } else {
            settings.theme_for_light = theme;
        }
    });
}

/// Adds a theme of the player's own, named as no other is, and gives its number.
fn add_own(name: String, based_on: BuiltIn, colours: Colours, shape: Shape, cx: &mut App) -> u32 {
    let settings = crate::settings::get(cx);
    let id = settings
        .own_themes
        .iter()
        .map(|theme| theme.id)
        .max()
        .map_or(1, |id| id + 1);
    let name = unique_name(&name, &settings, cx);
    crate::settings::update(cx, |settings| {
        settings.own_themes.push(OwnTheme {
            id,
            name,
            based_on,
            colours,
            shape,
        })
    });
    id
}

/// `name`, or `name 2`, `name 3` … when another theme has it.
fn unique_name(name: &str, settings: &Settings, cx: &App) -> String {
    let name = name.trim();
    let is_taken = |candidate: &str| {
        settings
            .own_themes
            .iter()
            .any(|theme| theme.name.eq_ignore_ascii_case(candidate))
            || BuiltIn::ALL
                .into_iter()
                .any(|theme| built_in_name(theme, cx).eq_ignore_ascii_case(candidate))
    };
    if !is_taken(name) {
        return name.to_string();
    }
    (2..)
        .map(|number| format!("{name} {number}"))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or_else(|| name.to_string())
}

/// Takes a shared theme as one of the player's own, and shows it.
pub fn add_shared(shared: SharedTheme, window: &mut Window, cx: &mut App) -> ThemeId {
    let name = if shared.name.is_empty() {
        t!(cx, "theme-pasted-name").to_string()
    } else {
        shared.name.clone()
    };
    let id = ThemeId::Own(add_own(
        name,
        BuiltIn::plain(shared.is_dark),
        shared.colours,
        shared.shape,
        cx,
    ));
    choose(id, window, cx);
    id
}

/// A theme as it's shared: every colour it changes from the app's own theme of its mode.
pub fn shared(theme: ThemeId, cx: &App) -> SharedTheme {
    let settings = crate::settings::get(cx);
    SharedTheme {
        name: name(theme, cx).to_string(),
        is_dark: settings.is_dark(theme).unwrap_or(false),
        colours: colours(theme, &settings),
        // Only what differs from the app's own, as with the colours.
        shape: match theme {
            ThemeId::BuiltIn(theme) => theme.shape(),
            ThemeId::Own(id) => settings
                .own_theme(id)
                .map(OwnTheme::all_shape)
                .unwrap_or_default(),
        },
    }
}

/// Names one of the player's themes anew (as typed: an empty name stays empty until they type
/// one).
pub fn rename(id: u32, name: String, cx: &mut App) {
    crate::settings::update(cx, |settings| {
        if let Some(theme) = settings.own_themes.iter_mut().find(|theme| theme.id == id) {
            theme.name = name;
        }
    });
    cx.refresh_windows();
}

/// Deletes one of the player's themes. Where it was chosen, the theme it was made from is.
pub fn delete(id: u32, window: &mut Window, cx: &mut App) {
    crate::settings::update(cx, |settings| {
        let based_on = settings.own_theme(id).map(|theme| theme.based_on);
        settings.own_themes.retain(|theme| theme.id != id);
        if let Some(based_on) = based_on {
            for place in [
                &mut settings.theme,
                &mut settings.theme_for_light,
                &mut settings.theme_for_dark,
            ] {
                if *place == ThemeId::Own(id) {
                    *place = ThemeId::BuiltIn(based_on);
                }
            }
        }
        settings.drop_missing_themes();
    });
    show(Some(window), cx);
}

/// The dark of the game's own panels, which its ADR placards are drawn over (the black half of
/// the corrosive placard is that panel showing through). The same in both themes: it belongs to
/// the sign, not to the app's look, so it's a fixed value rather than a theme colour.
pub const PLACARD_BACKDROP: gpui_kit::Hsla = gpui_kit::Hsla {
    h: 0.,
    s: 0.,
    l: 0.07,
    a: 1.,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Light and Dark, shown through the themes' way of applying colours and shape, are exactly
    /// `truck.json` applied as it is (as the app did before themes): every colour and its
    /// background, the corners, the shadows and the size.
    #[gpui_kit::test]
    fn light_and_dark_are_truck_json_as_it_is(cx: &mut gpui_kit::TestAppContext) {
        use gpui_kit::component::ThemeSet;

        let file: ThemeSet = serde_json::from_str(THEMES).expect("truck.json reads");
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::i18n::init(cx);
            for (index, built_in) in [(0, BuiltIn::Light), (1, BuiltIn::Dark)] {
                let config = Rc::new(file.themes[index].clone());
                Theme::update(cx, |theme| theme.apply_config(&config));
                let look = |theme: &Theme| {
                    (
                        serde_json::to_value(theme.colors).expect("colours"),
                        serde_json::to_value(theme.tokens).expect("tokens"),
                        (theme.radius, theme.radius_lg, theme.shadow, theme.font_size),
                    )
                };
                let as_it_is = look(Theme::global(cx));
                init(cx);
                crate::settings::update(cx, |settings| {
                    settings.follow_system = false;
                    settings.theme = ThemeId::BuiltIn(built_in);
                });
                show(None, cx);
                assert!(
                    look(Theme::global(cx)) == as_it_is,
                    "{built_in:?} isn't truck.json as it is"
                );
                assert!(!has_bevels());
            }
        });
    }

    /// The kit ignores a colour name it doesn't know, without a word: `truck.json` once had
    /// `link.foreground` and `progress_bar.background` (copied from the kit's own example theme),
    /// which never applied.
    #[test]
    fn every_colour_in_the_theme_file_is_one_the_kit_reads() {
        let file: serde_json::Value = serde_json::from_str(THEMES).expect("truck.json is JSON");
        let themes = file["themes"].as_array().expect("a list of themes");
        assert_eq!(themes.len(), 2);
        for theme in themes {
            let colours = theme["colors"].as_object().expect("colours");
            let unknown: Vec<&String> = colours
                .keys()
                .filter(|name| !crate::themes::is_known(name))
                .collect();
            assert!(
                unknown.is_empty(),
                "{} has colours the kit ignores: {unknown:?}",
                theme["name"]
            );
        }
    }
}
