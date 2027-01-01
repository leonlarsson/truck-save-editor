//! The app's settings: language, light or dark, where the game is when it isn't found by itself,
//! and whether to check for a new version. Kept in a small text file (`settings.txt`, one `name = value` a line) in the user's
//! config folder, so they're easy to read or reset by hand.

use std::path::PathBuf;

use gpui_kit::{App, Global};

use crate::APP_NAME;
use crate::i18n::Language;
use crate::themes::{BuiltIn, OwnTheme, ThemeId};

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub language: Language,
    /// Whether the theme follows the system's light or dark (`theme_for_light`,
    /// `theme_for_dark`), or is always `theme`.
    pub follow_system: bool,
    pub theme: ThemeId,
    /// The themes used when following the system: one light, one dark.
    pub theme_for_light: ThemeId,
    pub theme_for_dark: ThemeId,
    /// The player's own themes (`own_theme` lines, and an `own_colour` line for each colour).
    pub own_themes: Vec<OwnTheme>,
    /// Each game's folder, when the player picked it (otherwise it's found through Steam).
    pub ets2_game_dir: Option<PathBuf>,
    pub ats_game_dir: Option<PathBuf>,
    /// Folders of profiles the player added on the start screen, looked in as well as the usual
    /// places.
    pub profile_dirs: Vec<PathBuf>,
    /// Whether to ask GitHub for the latest version when the editor starts (`updates.rs`).
    pub check_for_updates: bool,
    /// The newer version the player chose not to be reminded of (Skip this version), or empty.
    /// A later version reminds again.
    pub skipped_update: String,
    /// How many more saves until the thank-you that says how to support the editor
    /// (`support::after_save`). 0 once it has been shown: it never is again.
    pub saves_until_thanks: u8,
    /// Whether the editor writes Live's log (`live_log.rs`), for a report about Live: off unless
    /// the player turns it on in Settings.
    pub writes_live_log: bool,
    /// Whether maps draw each road as a dot where it is, as they did before they drew roads as
    /// lines (the legend's Roads as dots).
    pub map_roads_as_dots: bool,
    /// Whether maps leave out the roads a truck can't drive, as the game's own map does (the
    /// roads and junctions its map hides: `gamedata::hidden_roads`). On unless turned off.
    pub map_hides_undrivable: bool,
    /// Whether Live's map, while it follows the player, keeps north up rather than turning as
    /// the player drives (Live's settings: North up).
    pub live_north_up: bool,
    /// What Live doesn't show (its panels and the map's layers), by their names there (see
    /// `pages::live::Part`). Some start hidden (`LIVE_HIDDEN_AT_FIRST`); once the player has
    /// chosen, the file holds the whole list (`live_hidden_chosen` says so, as an empty list
    /// writes no lines).
    pub live_hidden: Vec<String>,
    /// The same two for Live's map window (`pages::live_map_window`), chosen in its own
    /// settings menu: it can show less than Live (only the map, or the speed over it, for a
    /// stream). It starts with no panels (`MAP_WINDOW_HIDDEN_AT_FIRST`).
    pub map_window_north_up: bool,
    pub map_window_hidden: Vec<String>,
    /// The game of the save opened last: the start screen opens on it. `None` until a save has
    /// been opened (then the start screen opens on the game saved in most recently).
    pub last_game: Option<save::Game>,
    /// Wrapped: the story's accent colour, by its name there (empty: the usual one), and the
    /// slides left out of the story, by theirs.
    pub wrapped_accent: String,
    pub wrapped_hidden: Vec<String>,
    /// Wrapped: a light story (dark is the usual), a title in place of the save's name (empty:
    /// the save's), the story's language when it isn't the app's (a language's code, or empty),
    /// and whether the bank balance is left out.
    pub wrapped_light: bool,
    pub wrapped_title: String,
    pub wrapped_language: String,
    pub wrapped_hide_bank: bool,
    /// Wrapped: the folders pictures and films were last exported to, where the next Export asks
    /// first (`None`: Pictures and Videos).
    pub wrapped_picture_dir: Option<PathBuf>,
    pub wrapped_film_dir: Option<PathBuf>,
    /// All data's Text: the folder a copy was last saved to (`None`: Documents).
    pub text_copy_dir: Option<PathBuf>,
    /// The folder the player chose for backups (`None`: the app's own data folder). Backups go in
    /// a folder of the editor's own inside it (`workspace::backups_in`), never straight into it.
    pub backups_dir: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            follow_system: true,
            theme: ThemeId::BuiltIn(BuiltIn::Light),
            theme_for_light: ThemeId::BuiltIn(BuiltIn::Light),
            theme_for_dark: ThemeId::BuiltIn(BuiltIn::Dark),
            own_themes: Vec::new(),
            ets2_game_dir: None,
            ats_game_dir: None,
            profile_dirs: Vec::new(),
            // On unless turned off: a game update can need a new version of the editor.
            check_for_updates: true,
            skipped_update: String::new(),
            saves_until_thanks: 3,
            writes_live_log: false,
            map_roads_as_dots: false,
            map_hides_undrivable: true,
            // North up, as the map has always been.
            live_north_up: true,
            live_hidden: LIVE_HIDDEN_AT_FIRST
                .iter()
                .map(|part| part.to_string())
                .collect(),
            map_window_north_up: true,
            map_window_hidden: MAP_WINDOW_HIDDEN_AT_FIRST
                .iter()
                .map(|part| part.to_string())
                .collect(),
            last_game: None,
            wrapped_accent: String::new(),
            wrapped_hidden: Vec::new(),
            wrapped_light: false,
            wrapped_title: String::new(),
            wrapped_language: String::new(),
            wrapped_hide_bank: false,
            wrapped_picture_dir: None,
            wrapped_film_dir: None,
            text_copy_dir: None,
            backups_dir: None,
        }
    }
}

/// What Live hides until the player chooses otherwise: the vehicle's wear, and where the save
/// left the vehicle (by their names in `pages::live::Part`).
const LIVE_HIDDEN_AT_FIRST: [&str; 2] = ["truck", "saved_truck"];
/// The map window starts as the map alone: every panel hidden, and on the map what Live starts
/// without.
const MAP_WINDOW_HIDDEN_AT_FIRST: [&str; 6] =
    ["speed", "drive", "truck", "session", "job", "saved_truck"];

impl Global for Settings {}

impl Settings {
    /// Reads `name = value` lines; anything unknown or unreadable keeps its default.
    fn parse(text: &str) -> Self {
        let mut settings = Settings::default();
        // Own themes' colours, put with their themes once every line is read.
        let mut own_colours: Vec<(u32, String, String)> = Vec::new();
        let mut own_shapes: Vec<(u32, String, String)> = Vec::new();
        // Whether the file has the player's own list of what Live hides yet.
        let mut has_live_hidden = false;
        let mut has_map_window_hidden = false;
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match name.trim() {
                "language" => {
                    if let Some(language) = Language::from_code(value) {
                        settings.language = language;
                    }
                }
                // `light` and `dark`: a theme of each, as written before a theme was one of
                // many (0.7.0).
                "appearance" => match value {
                    "system" => settings.follow_system = true,
                    "theme" => settings.follow_system = false,
                    "light" | "dark" => {
                        settings.follow_system = false;
                        settings.theme = ThemeId::from_code(value).unwrap_or(settings.theme);
                    }
                    _ => {}
                },
                "theme" => settings.theme = ThemeId::from_code(value).unwrap_or(settings.theme),
                "theme_for_light" => {
                    settings.theme_for_light =
                        ThemeId::from_code(value).unwrap_or(settings.theme_for_light)
                }
                "theme_for_dark" => {
                    settings.theme_for_dark =
                        ThemeId::from_code(value).unwrap_or(settings.theme_for_dark)
                }
                // `own_theme = 3 retro My retro`: its number, what it's made from, its name.
                "own_theme" => {
                    let mut parts = value.splitn(3, ' ');
                    let id = parts.next().and_then(|id| id.parse().ok());
                    // Acid and Acid light were built in for a while (unreleased): a theme made
                    // from one is made from Dark or Light now, keeping its own colours.
                    let based_on = parts.next().and_then(|code| match code {
                        "acid" => Some(ThemeId::BuiltIn(BuiltIn::Dark)),
                        "acid-light" => Some(ThemeId::BuiltIn(BuiltIn::Light)),
                        code => ThemeId::from_code(code),
                    });
                    if let (Some(id), Some(ThemeId::BuiltIn(based_on))) = (id, based_on) {
                        settings.own_themes.push(OwnTheme {
                            id,
                            name: parts.next().unwrap_or_default().to_string(),
                            based_on,
                            colours: Default::default(),
                            shape: Default::default(),
                        });
                    }
                }
                // `own_shape = 3 radius 4`: one part of an own theme's shape.
                "own_shape" => {
                    let mut parts = value.splitn(3, ' ');
                    let id: Option<u32> = parts.next().and_then(|id| id.parse().ok());
                    if let (Some(id), Some(name), Some(part)) = (id, parts.next(), parts.next()) {
                        own_shapes.push((id, name.to_string(), part.trim().to_string()));
                    }
                }
                // `own_colour = 3 background #101010`: one colour of an own theme.
                "own_colour" => {
                    let mut parts = value.splitn(3, ' ');
                    let id: Option<u32> = parts.next().and_then(|id| id.parse().ok());
                    let name = parts.next().unwrap_or_default();
                    // A colour, or a gradient (`linear-gradient(180deg, #A, #B)`, spaces and all).
                    let colour = parts
                        .next()
                        .and_then(|colour| crate::themes::colour_value(name, colour));
                    if let (Some(id), Some(colour)) = (id, colour)
                        && crate::themes::is_known(name)
                    {
                        own_colours.push((id, name.to_string(), colour));
                    }
                }
                // `game_dir`: ETS2's, as written before ATS had a folder of its own (0.3.0).
                "ets2_game_dir" | "game_dir" if !value.is_empty() => {
                    settings.ets2_game_dir = Some(PathBuf::from(value))
                }
                "ats_game_dir" if !value.is_empty() => {
                    settings.ats_game_dir = Some(PathBuf::from(value))
                }
                // One line for each folder (a path can hold any separator a list would use).
                "profile_dir" if !value.is_empty() => {
                    settings.profile_dirs.push(PathBuf::from(value))
                }
                "check_for_updates" => settings.check_for_updates = value != "false",
                "skipped_update" => settings.skipped_update = value.to_string(),
                "saves_until_thanks" => {
                    if let Ok(saves) = value.parse() {
                        settings.saves_until_thanks = saves;
                    }
                }
                "live_log" => settings.writes_live_log = value == "true",
                "map_roads_as_dots" => settings.map_roads_as_dots = value == "true",
                "map_hides_undrivable" => settings.map_hides_undrivable = value != "false",
                "live_north_up" => settings.live_north_up = value != "false",
                // The player's own list replaces the one Live starts with.
                "live_hidden_chosen" | "live_hide" if !has_live_hidden => {
                    has_live_hidden = true;
                    settings.live_hidden.clear();
                    if name.trim() == "live_hide" && !value.is_empty() {
                        settings.live_hidden.push(value.to_string());
                    }
                }
                "live_hide" if !value.is_empty() => settings.live_hidden.push(value.to_string()),
                "map_window_north_up" => settings.map_window_north_up = value != "false",
                // As Live's: the player's own list replaces the one the window starts with.
                "map_window_hidden_chosen" | "map_window_hide" if !has_map_window_hidden => {
                    has_map_window_hidden = true;
                    settings.map_window_hidden.clear();
                    if name.trim() == "map_window_hide" && !value.is_empty() {
                        settings.map_window_hidden.push(value.to_string());
                    }
                }
                "map_window_hide" if !value.is_empty() => {
                    settings.map_window_hidden.push(value.to_string())
                }
                "last_game" => {
                    settings.last_game = match value {
                        "ets2" => Some(save::Game::Ets2),
                        "ats" => Some(save::Game::Ats),
                        _ => None,
                    }
                }
                "wrapped_accent" => settings.wrapped_accent = value.to_string(),
                "wrapped_light" => settings.wrapped_light = value == "true",
                "wrapped_title" => settings.wrapped_title = value.to_string(),
                "wrapped_language" => settings.wrapped_language = value.to_string(),
                "wrapped_hide_bank" => settings.wrapped_hide_bank = value == "true",
                "wrapped_picture_dir" if !value.is_empty() => {
                    settings.wrapped_picture_dir = Some(PathBuf::from(value))
                }
                "wrapped_film_dir" if !value.is_empty() => {
                    settings.wrapped_film_dir = Some(PathBuf::from(value))
                }
                "backups_dir" if !value.is_empty() => {
                    settings.backups_dir = Some(PathBuf::from(value))
                }
                "text_copy_dir" if !value.is_empty() => {
                    settings.text_copy_dir = Some(PathBuf::from(value))
                }
                // One line for each slide left out.
                "wrapped_hide" if !value.is_empty() => {
                    settings.wrapped_hidden.push(value.to_string())
                }
                _ => {}
            }
        }
        for (id, name, colour) in own_colours {
            if let Some(theme) = settings.own_themes.iter_mut().find(|theme| theme.id == id) {
                theme.colours.insert(name, colour);
            }
        }
        for (id, name, part) in own_shapes {
            if let Some(theme) = settings.own_themes.iter_mut().find(|theme| theme.id == id) {
                theme.shape.read_part(&name, &part);
            }
        }
        settings.drop_missing_themes();
        settings
    }

    /// The theme `id` points to, when it's there.
    pub fn own_theme(&self, id: u32) -> Option<&OwnTheme> {
        self.own_themes.iter().find(|theme| theme.id == id)
    }

    /// Whether a theme is dark (`None`: it isn't there).
    pub fn is_dark(&self, theme: ThemeId) -> Option<bool> {
        match theme {
            ThemeId::BuiltIn(theme) => Some(theme.is_dark()),
            ThemeId::Own(id) => self.own_theme(id).map(|theme| theme.based_on.is_dark()),
        }
    }

    /// Points every choice of a theme that isn't there (deleted, or a file edited by hand), or
    /// of the wrong mode for its place, back to the app's own.
    pub fn drop_missing_themes(&mut self) {
        let first = Settings::default();
        if self.is_dark(self.theme).is_none() {
            self.theme = first.theme;
        }
        if self.is_dark(self.theme_for_light) != Some(false) {
            self.theme_for_light = first.theme_for_light;
        }
        if self.is_dark(self.theme_for_dark) != Some(true) {
            self.theme_for_dark = first.theme_for_dark;
        }
    }

    /// A game's folder, when the player picked it.
    pub fn game_dir(&self, game: save::Game) -> Option<&PathBuf> {
        match game {
            save::Game::Ets2 => self.ets2_game_dir.as_ref(),
            save::Game::Ats => self.ats_game_dir.as_ref(),
        }
    }

    /// Picks a game's folder, or forgets it (`None`: found through Steam again).
    pub fn set_game_dir(&mut self, game: save::Game, dir: Option<PathBuf>) {
        match game {
            save::Game::Ets2 => self.ets2_game_dir = dir,
            save::Game::Ats => self.ats_game_dir = dir,
        }
    }

    fn to_text(&self) -> String {
        let path = |dir: &Option<PathBuf>| {
            dir.as_ref()
                .map(|dir| dir.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let ets2_game_dir = path(&self.ets2_game_dir);
        let ats_game_dir = path(&self.ats_game_dir);
        let profile_dirs: String = self
            .profile_dirs
            .iter()
            .map(|dir| format!("profile_dir = {}\n", dir.to_string_lossy()))
            .collect();
        let live_hidden: String = self
            .live_hidden
            .iter()
            .map(|part| format!("live_hide = {part}\n"))
            .collect();
        let map_window_hidden: String = self
            .map_window_hidden
            .iter()
            .map(|part| format!("map_window_hide = {part}\n"))
            .collect();
        let own_themes: String = self
            .own_themes
            .iter()
            .map(|theme| {
                // One line: a name is one.
                let name = theme.name.replace(['\n', '\r'], " ");
                let mut lines = format!(
                    "own_theme = {} {} {name}\n",
                    theme.id,
                    theme.based_on.code()
                );
                for (part, value) in theme.shape.parts() {
                    lines.push_str(&format!("own_shape = {} {part} {value}\n", theme.id));
                }
                for (colour_name, colour) in &theme.colours {
                    lines.push_str(&format!(
                        "own_colour = {} {colour_name} {colour}\n",
                        theme.id
                    ));
                }
                lines
            })
            .collect();
        let theme = format!(
            "theme = {}\ntheme_for_light = {}\ntheme_for_dark = {}\n{own_themes}",
            self.theme.code(),
            self.theme_for_light.code(),
            self.theme_for_dark.code()
        );
        let wrapped_hidden: String = self
            .wrapped_hidden
            .iter()
            .map(|slide| format!("wrapped_hide = {slide}\n"))
            .collect();
        format!(
            "language = {}\nappearance = {}\n{theme}ets2_game_dir = {ets2_game_dir}\nats_game_dir = {ats_game_dir}\n{profile_dirs}check_for_updates = {}\nskipped_update = {}\nsaves_until_thanks = {}\nlive_log = {}\nmap_roads_as_dots = {}\nmap_hides_undrivable = {}\nlive_north_up = {}\nlive_hidden_chosen = true\n{live_hidden}map_window_north_up = {}\nmap_window_hidden_chosen = true\n{map_window_hidden}last_game = {}\nwrapped_accent = {}\nwrapped_light = {}\nwrapped_title = {}\nwrapped_language = {}\nwrapped_hide_bank = {}\nwrapped_picture_dir = {}\nwrapped_film_dir = {}\n{wrapped_hidden}text_copy_dir = {}\nbackups_dir = {}\n",
            self.language.code(),
            if self.follow_system {
                "system"
            } else {
                "theme"
            },
            self.check_for_updates,
            self.skipped_update,
            self.saves_until_thanks,
            self.writes_live_log,
            self.map_roads_as_dots,
            self.map_hides_undrivable,
            self.live_north_up,
            self.map_window_north_up,
            match self.last_game {
                Some(save::Game::Ets2) => "ets2",
                Some(save::Game::Ats) => "ats",
                None => "",
            },
            self.wrapped_accent,
            self.wrapped_light,
            // One line: a title is one.
            self.wrapped_title.replace(['\n', '\r'], " "),
            self.wrapped_language,
            self.wrapped_hide_bank,
            path(&self.wrapped_picture_dir),
            path(&self.wrapped_film_dir),
            path(&self.text_copy_dir),
            path(&self.backups_dir)
        )
    }
}

fn file() -> Option<PathBuf> {
    // Tests keep their settings in memory, never touching the developer's own.
    if cfg!(test) {
        return None;
    }
    Some(dirs::config_dir()?.join(APP_NAME).join("settings.txt"))
}

/// Loads the settings (defaults when there's no file yet).
pub fn init(cx: &mut App) {
    let settings = file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .map(|text| Settings::parse(&text))
        .unwrap_or_default();
    cx.set_global(settings);
}

pub fn get(cx: &App) -> Settings {
    cx.try_global::<Settings>().cloned().unwrap_or_default()
}

/// Puts every setting back as on the first start (language, appearance, the game's folder,
/// folders added on the start screen, the update check), and applies them. Saves and backups
/// aren't settings and stay as they are, and so does the backups folder: put back, the backups in
/// it would no longer show in Backups.
///
/// The player's own themes stay too, unless `with_themes`: they're things made, like a save, not
/// choices, so only Reset settings and themes deletes them.
pub fn reset(with_themes: bool, window: &mut gpui_kit::Window, cx: &mut App) {
    let own_themes = if with_themes {
        Vec::new()
    } else {
        get(cx).own_themes
    };
    let defaults = Settings {
        // Shown once is once.
        saves_until_thanks: get(cx).saves_until_thanks,
        own_themes,
        backups_dir: get(cx).backups_dir,
        ..Settings::default()
    };
    update(cx, |settings| *settings = defaults.clone());
    // Each applied as if chosen: the words, the numbers' style, the game's data (its folder and
    // language), the theme.
    crate::i18n::set_language(defaults.language, cx);
    crate::theme::show(Some(window), cx);
}

/// Changes the settings and writes them down. Not being able to write them isn't worth stopping
/// for: the change still holds until the app closes.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Settings)) {
    let mut settings = get(cx);
    change(&mut settings);
    if let Some(file) = file() {
        let written = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&file, settings.to_text()));
        if let Err(error) = written {
            eprintln!("Couldn't save the settings to {}: {error}", file.display());
        }
    }
    cx.set_global(settings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes_and_ignores_the_unknown() {
        let settings = Settings {
            language: Language::Swedish,
            follow_system: false,
            theme: ThemeId::Own(4),
            theme_for_light: ThemeId::BuiltIn(BuiltIn::RetroLight),
            theme_for_dark: ThemeId::Own(4),
            own_themes: vec![OwnTheme {
                id: 4,
                name: "Night shift, again".to_string(),
                based_on: BuiltIn::Retro,
                colours: [("sidebar.background", "#101820"), ("overlay", "#00000040")]
                    .into_iter()
                    .map(|(name, colour)| (name.to_string(), colour.to_string()))
                    .collect(),
                shape: crate::themes::Shape {
                    radius: Some(0),
                    has_shadows: Some(false),
                    size: Some(17),
                    ..Default::default()
                },
            }],
            ets2_game_dir: Some(PathBuf::from("/games/ets2")),
            ats_game_dir: Some(PathBuf::from("/games/ats")),
            profile_dirs: vec![
                PathBuf::from("D:/saves; and more/profiles"),
                PathBuf::from("/backup/profiles"),
            ],
            check_for_updates: false,
            skipped_update: "1.4.0".to_string(),
            saves_until_thanks: 0,
            writes_live_log: true,
            map_roads_as_dots: true,
            map_hides_undrivable: false,
            live_north_up: false,
            live_hidden: vec!["speed".to_string(), "trail".to_string()],
            map_window_north_up: false,
            map_window_hidden: vec!["names".to_string()],
            last_game: Some(save::Game::Ats),
            wrapped_accent: "mint".to_string(),
            wrapped_hidden: vec!["fines".to_string(), "business".to_string()],
            wrapped_light: true,
            wrapped_title: "Ten years on the road".to_string(),
            wrapped_language: "de".to_string(),
            wrapped_hide_bank: true,
            wrapped_picture_dir: Some(PathBuf::from("D:/pictures/wrapped")),
            wrapped_film_dir: Some(PathBuf::from("/home/someone/films")),
            text_copy_dir: Some(PathBuf::from("E:/sii")),
            backups_dir: Some(PathBuf::from("D:/Truck backups")),
        };
        assert_eq!(Settings::parse(&settings.to_text()), settings);
        let odd = Settings::parse("language = klingon\nwhatever\nappearance=light\n");
        assert_eq!(odd.language, Language::English);
        // `appearance = light`, as written before themes: the Light theme, always.
        assert!(!odd.follow_system);
        assert_eq!(odd.theme, ThemeId::BuiltIn(BuiltIn::Light));
        // A theme made from Acid (built in for a while) is made from Dark now, its colours kept.
        let from_acid = Settings::parse("own_theme = 2 acid Lime\nown_colour = 2 border #101010\n");
        assert_eq!(from_acid.own_themes.len(), 1);
        assert_eq!(from_acid.own_themes[0].based_on, BuiltIn::Dark);
        assert_eq!(from_acid.own_themes[0].colours.len(), 1);
        // A theme that isn't there, or of the wrong mode for its place, is the app's own.
        let missing = Settings::parse("theme = own-9\ntheme_for_dark = light\n");
        assert_eq!(missing.theme, ThemeId::BuiltIn(BuiltIn::Light));
        assert_eq!(missing.theme_for_dark, ThemeId::BuiltIn(BuiltIn::Dark));
        // Maps leave out the roads that can't be driven unless the file says otherwise.
        assert!(odd.map_hides_undrivable);
        // Checking for updates is on unless the file says otherwise.
        assert!(odd.check_for_updates);
        // Live's log is off unless the player turned it on.
        assert!(!odd.writes_live_log);
        // Live: north up unless the file says otherwise, and wear and the saved position hidden
        // until the player has chosen; an empty choice stays empty.
        assert!(odd.live_north_up);
        assert_eq!(odd.live_hidden, ["truck", "saved_truck"]);
        // The map window: north up, and only the map until the player has chosen.
        assert!(odd.map_window_north_up);
        assert_eq!(odd.map_window_hidden, MAP_WINDOW_HIDDEN_AT_FIRST);
        let nothing_hidden = Settings {
            live_hidden: Vec::new(),
            ..Settings::default()
        };
        assert!(
            Settings::parse(&nothing_hidden.to_text())
                .live_hidden
                .is_empty()
        );
        // ETS2's folder as written before ATS had one of its own.
        let before = Settings::parse("game_dir = /games/ets2\n");
        assert_eq!(
            before.game_dir(save::Game::Ets2),
            Some(&PathBuf::from("/games/ets2"))
        );
        assert_eq!(before.game_dir(save::Game::Ats), None);
    }
}
