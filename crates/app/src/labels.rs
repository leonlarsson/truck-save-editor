//! What the game calls things, in the current language. One place, so every screen uses the same
//! words. (Each key is written out literally, so the i18n test can check it has text.)

use std::time::SystemTime;

use gpui_kit::{App, SharedString};
use save::{Location, Slot, SlotKind};

use crate::i18n::t;

/// How many ADR classes there are (one bit each).
pub const ADR_CLASS_COUNT: usize = 6;

/// Names in a list, as the language writes one: `Denmark, Finland` or `丹麦、芬兰`.
pub fn list<T: AsRef<str>>(cx: &App, items: impl IntoIterator<Item = T>) -> SharedString {
    let separator = t!(cx, "list-separator");
    items
        .into_iter()
        .map(|item| item.as_ref().to_string())
        .collect::<Vec<_>>()
        .join(separator.as_ref())
        .into()
}

/// A leveled skill's name, in the order the game lists them (matching `save::Skills::levels`).
pub fn skill_name(cx: &App, index: usize) -> SharedString {
    match index {
        0 => t!(cx, "skill-long-distance"),
        1 => t!(cx, "skill-high-value-cargo"),
        2 => t!(cx, "skill-fragile-cargo"),
        3 => t!(cx, "skill-just-in-time"),
        _ => t!(cx, "skill-ecodriving"),
    }
}

pub fn skill_description(cx: &App, index: usize) -> SharedString {
    match index {
        0 => t!(cx, "skill-long-distance-description"),
        1 => t!(cx, "skill-high-value-cargo-description"),
        2 => t!(cx, "skill-fragile-cargo-description"),
        3 => t!(cx, "skill-just-in-time-description"),
        _ => t!(cx, "skill-ecodriving-description"),
    }
}

/// A coach skill's name (Coaches DLC), in the order of `save::CoachSkills::levels`.
pub fn coach_skill_name(cx: &App, index: usize) -> SharedString {
    match index {
        0 => t!(cx, "coach-skill-longer-duties"),
        1 => t!(cx, "coach-skill-demanding-timetables"),
        2 => t!(cx, "coach-skill-premium-service"),
        3 => t!(cx, "coach-skill-cushioned-journey"),
        4 => t!(cx, "coach-skill-passenger-favourite"),
        _ => t!(cx, "coach-skill-ecodriving"),
    }
}

pub fn coach_skill_description(cx: &App, index: usize) -> SharedString {
    match index {
        0 => t!(cx, "coach-skill-longer-duties-description"),
        1 => t!(cx, "coach-skill-demanding-timetables-description"),
        2 => t!(cx, "coach-skill-premium-service-description"),
        3 => t!(cx, "coach-skill-cushioned-journey-description"),
        4 => t!(cx, "coach-skill-passenger-favourite-description"),
        _ => t!(cx, "coach-skill-ecodriving-description"),
    }
}

/// An ADR class, by bit (bit 0 first): classes 1, 2, 3, 4, 6 and 8, as the game's `adr_info_icon[]`
/// in `def/economy_data.sii` orders them.
pub fn adr_class(cx: &App, bit: usize) -> SharedString {
    // The game's own name when it's there (`skill_adr_classt<class number>`).
    const CLASS_NUMBERS: [u8; 6] = [1, 2, 3, 4, 6, 8];
    if let Some(name) = CLASS_NUMBERS
        .get(bit)
        .and_then(|class| crate::game_data::text(cx, &format!("skill_adr_classt{class}")))
    {
        return name.into();
    }
    match bit {
        0 => t!(cx, "adr-explosives"),
        1 => t!(cx, "adr-gases"),
        2 => t!(cx, "adr-flammable-liquids"),
        3 => t!(cx, "adr-flammable-solids"),
        4 => t!(cx, "adr-toxic"),
        _ => t!(cx, "adr-corrosive"),
    }
}

/// `3 of 6 classes`, `All classes`, `None`.
pub fn adr_summary(cx: &App, bits: u8) -> SharedString {
    let count = (0..ADR_CLASS_COUNT)
        .filter(|bit| bits & (1 << bit) != 0)
        .count();
    match count {
        0 => t!(cx, "adr-none"),
        n if n == ADR_CLASS_COUNT => t!(cx, "adr-all"),
        n => t!(cx, "adr-some", count = n, total = ADR_CLASS_COUNT),
    }
}

/// The name to show for a slot: the player's own, or what kind of save it is.
pub fn slot_name(cx: &App, slot: &Slot) -> SharedString {
    if let Some(name) = &slot.info.name {
        return name.clone().into();
    }
    match slot.kind {
        SlotKind::Manual(_) => t!(cx, "slot-unnamed"),
        SlotKind::Autosave => t!(cx, "slot-autosave"),
        SlotKind::AutosaveDrive => t!(cx, "slot-autosave-drive"),
        SlotKind::AutosaveJob => t!(cx, "slot-autosave-job"),
        SlotKind::Quicksave => t!(cx, "slot-quicksave"),
        SlotKind::MultiplayerBackup => t!(cx, "slot-multiplayer-backup"),
        SlotKind::Other => slot.folder.clone().into(),
    }
}

/// The current game, as the texts that differ between the games choose by it (`game = …`: `ats`
/// or `ets2`). While a save is open, the current game is the save's.
pub fn current_game_key(cx: &App) -> &'static str {
    match crate::game_data::current_game(cx) {
        save::Game::Ets2 => "ets2",
        save::Game::Ats => "ats",
    }
}

pub fn location(cx: &App, location: Location) -> SharedString {
    match location {
        Location::SteamCloud => t!(cx, "location-steam-cloud"),
        Location::Local => t!(cx, "location-this-pc"),
        Location::Loose => t!(cx, "location-loose"),
    }
}

/// A profile as lists show it: its name and where it's kept (`Anna · Steam Cloud`), with the game
/// when it isn't ETS2.
pub fn profile_place(cx: &App, profile: &save::Profile) -> SharedString {
    let place = location(cx, profile.location);
    match profile.game {
        save::Game::Ets2 => t!(cx, "profile-place", name = &profile.name, place = place),
        save::Game::Ats => t!(
            cx,
            "profile-game-place",
            name = &profile.name,
            game = "ATS",
            place = place
        ),
    }
}

/// A length of time in game minutes: `8 h 05 min`, or `45 min`.
pub fn duration(cx: &App, minutes: i64) -> SharedString {
    let minutes = minutes.max(0);
    if minutes < 60 {
        t!(cx, "duration-minutes", minutes = minutes)
    } else {
        t!(
            cx,
            "duration-hours",
            hours = minutes / 60,
            minutes = format!("{:02}", minutes % 60)
        )
    }
}

/// A day of the week and a time (`Thursday 07:26`), as the game's clock shows them.
pub fn day_time(cx: &App, day: i64, minutes: i64) -> SharedString {
    let name = match day.rem_euclid(7) {
        0 => t!(cx, "day-monday"),
        1 => t!(cx, "day-tuesday"),
        2 => t!(cx, "day-wednesday"),
        3 => t!(cx, "day-thursday"),
        4 => t!(cx, "day-friday"),
        5 => t!(cx, "day-saturday"),
        _ => t!(cx, "day-sunday"),
    };
    t!(
        cx,
        "day-and-time",
        day = name,
        time = format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
    )
}

/// What was done to picked rows, for saying how it went.
#[derive(Clone, Copy)]
pub enum PickAction {
    Move,
    Remove,
}

/// How an action on picked rows went: all of them, or how many and why not the rest.
pub fn picks_outcome(cx: &App, action: PickAction, done: usize, count: usize) -> SharedString {
    match (action, done == count) {
        (PickAction::Move, true) => t!(cx, "picks-moved-all", count = count),
        (PickAction::Move, false) => t!(cx, "picks-moved", moved = done, count = count),
        (PickAction::Remove, true) => t!(cx, "picks-removed-all", count = count),
        (PickAction::Remove, false) => t!(cx, "picks-removed", removed = done, count = count),
    }
}

/// When something happened, exactly, in this PC's time: `2026-11-25 13:25`, as the game's load
/// menu writes dates (numbers only, so it reads the same in every language). Shown on hover over
/// `ago`'s rough time.
pub fn exact_time(when: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(when)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

/// How long ago something happened, roughly: `just now`, `5 minutes ago`, `3 years ago`.
/// (Relative times need no time zone, and read better than dates in lists.)
pub fn ago(cx: &App, when: SystemTime) -> SharedString {
    let seconds = SystemTime::now()
        .duration_since(when)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let count = |size: u64| (seconds / size) as i64;
    if seconds >= 365 * 86_400 {
        t!(cx, "time-years-ago", count = count(365 * 86_400))
    } else if seconds >= 30 * 86_400 {
        t!(cx, "time-months-ago", count = count(30 * 86_400))
    } else if seconds >= 7 * 86_400 {
        t!(cx, "time-weeks-ago", count = count(7 * 86_400))
    } else if seconds >= 86_400 {
        t!(cx, "time-days-ago", count = count(86_400))
    } else if seconds >= 3_600 {
        t!(cx, "time-hours-ago", count = count(3_600))
    } else if seconds >= 60 {
        t!(cx, "time-minutes-ago", count = count(60))
    } else {
        t!(cx, "time-just-now")
    }
}

/// The plate colour schemes the editor offers, by key, the game's own plate first.
pub const PLATE_SCHEMES: [&str; 8] = [
    "plain", "yellow", "white", "black", "blue", "red", "green", "gold",
];

/// A plate colour scheme's colours: (background, letters) as red, green, blue; `None` for the
/// game's own plate.
pub fn plate_scheme_colours(key: &str) -> Option<([u8; 3], [u8; 3])> {
    const BLACK: [u8; 3] = [0, 0, 0];
    const WHITE: [u8; 3] = [255, 255, 255];
    match key {
        "yellow" => Some(([255, 204, 0], BLACK)),
        "white" => Some((WHITE, BLACK)),
        "black" => Some((BLACK, WHITE)),
        "blue" => Some(([0, 51, 153], WHITE)),
        "red" => Some(([190, 20, 30], WHITE)),
        "green" => Some(([0, 110, 60], WHITE)),
        "gold" => Some((BLACK, [212, 175, 55])),
        _ => None,
    }
}

/// A scheme's name by its key (`None`: colours none of the schemes has).
pub fn plate_scheme_name(cx: &App, key: Option<&str>) -> SharedString {
    match key {
        Some("plain") => t!(cx, "plate-plain"),
        Some("yellow") => t!(cx, "plate-black-on-yellow"),
        Some("white") => t!(cx, "plate-black-on-white"),
        Some("black") => t!(cx, "plate-white-on-black"),
        Some("blue") => t!(cx, "plate-white-on-blue"),
        Some("red") => t!(cx, "plate-white-on-red"),
        Some("green") => t!(cx, "plate-white-on-green"),
        Some("gold") => t!(cx, "plate-gold-on-black"),
        _ => t!(cx, "plate-custom"),
    }
}

/// The scheme of a plate as the save holds it (`license_plate`'s value): the game's own, one of
/// the editor's, or `None` for colours none of them has.
pub fn plate_scheme_of(plate: &str) -> Option<&'static str> {
    match save::plate_colours(plate) {
        None => Some("plain"),
        Some(colours) => PLATE_SCHEMES
            .iter()
            .copied()
            .find(|key| plate_scheme_colours(key) == Some(colours)),
    }
}

/// The parts of a truck its slots are grouped by, in the order they're listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PartArea {
    Bumpers,
    Front,
    Lights,
    Roof,
    Mirrors,
    CabSides,
    Fenders,
    Sides,
    Exhausts,
    Rear,
    FrontWheels,
    RearWheels,
    Interior,
    Decorations,
    Other,
}

/// The area a slot is in (`f_bumper` → bumpers), by the game's names for its slots. One this
/// doesn't know (a mod's) is in Other.
pub fn part_area(slot: &str) -> PartArea {
    match slot {
        "f_bumper" | "bumper" | "bullbar" | "b_grill" | "f_grill" | "airdam" | "hl_guard"
        | "r_bumper" => PartArea::Bumpers,
        "grill" | "c_grill" | "f_intake" | "f_intake_bar" | "f_intake_cab" | "f_intake_chs"
        | "f_intk_b_cab" | "f_intk_b_chs" | "f_inlay_cab" | "f_inlay_chs" | "f_wnd_frame"
        | "f_logo" | "f_chs_logo" | "f_badge" | "f_equip" | "f_banner" | "f_cab_trim" | "hood"
        | "ornament" | "radiator" | "lghfender" | "deflector" | "s_guard" => PartArea::Front,
        "f_light" | "f_light_bmp" | "f_light_chs" | "f_light_mid" | "f_light_top"
        | "f_turn_light" | "r_light" | "beacon" | "chs_beacon" | "cabflares" | "sideflares"
        | "topflares" | "s_reflector" => PartArea::Lights,
        "sunshld" | "sunshield" | "r_grill" | "lampbar" | "cabdefl" | "r_deflector"
        | "roof_window" | "l_horn" | "r_horn" | "horns" | "wing" => PartArea::Roof,
        "mirror" | "f_mirror" | "s_mirror" | "fl_mirror" | "fr_mirror" | "mir_guard"
        | "rv_mirror" => PartArea::Mirrors,
        "doorhndl" | "doorstep" | "cab_doorstep" | "cab_door" | "s_panel" | "s_badge" | "badge"
        | "s_logo" | "s_deflector" | "s_equip" | "cor_def" | "s_strip" | "c_badge" | "decals"
        | "p_decal" | "warnsticker" | "hndrail" | "slp_hndl" | "slp_vent" | "f_window"
        | "filter" | "filters" | "filter_cover" => PartArea::CabSides,
        "f_fender" | "f_fender_cab" | "f_fender_chs" | "f_fendr_chs" | "r_fender"
        | "r_fendr_top" | "f_mudflap" | "r_mudflap" | "b_mudflap" | "mudflaps" | "mudguard" => {
            PartArea::Fenders
        }
        "sideskirt" | "sideskrt_bar" | "sideskrt_hld" | "b_detector" | "tank" | "air_tank" => {
            PartArea::Sides
        }
        "exhaust" | "exhaust_l" | "exhaust_m" | "exhaust_r" | "cab_exhaust" => PartArea::Exhausts,
        "r_chs_cover" | "trlr_cables" | "headache_r" | "rear_cab" | "rear2_cab" | "rear_window"
        | "bckpanel" | "r_panel" | "r_badge" | "r_logo" | "bus_panel" => PartArea::Rear,
        "steering_w" | "drv_seat" | "codrv_seat" | "p_seats" | "carpet" | "curtains"
        | "curtain_f" | "doortrim" | "windowtrim" | "int_trim" | "int_display" | "intlight_bck"
        | "intlight_bgr" | "tpanel" | "set_cabinet" | "set_cuphold" | "set_dashbrd"
        | "set_glass" | "set_lglass" | "cup_holder" => PartArea::Interior,
        "l_pillow" | "frntglss_mid" => PartArea::Decorations,
        _ if slot.starts_with("toy") || slot.starts_with("flag_") => PartArea::Decorations,
        _ if wheel_piece(slot).is_some() => {
            // A coach's first axle is `a`.
            match slot.as_bytes().first() {
                Some(b'f' | b'a') => PartArea::FrontWheels,
                _ => PartArea::RearWheels,
            }
        }
        _ => PartArea::Other,
    }
}

/// Which piece of a wheel a slot is for, with its axle's letter before it: `f_tire`, `r_disc`, a
/// coach's `a_hub`.
fn wheel_piece(slot: &str) -> Option<&str> {
    let (axle, piece) = slot.split_once('_')?;
    let pieces = ["tire", "disc", "rim", "hub", "nuts", "cover", "wheel"];
    (axle.len() == 1 && pieces.contains(&piece)).then_some(piece)
}

pub fn part_area_name(cx: &App, area: PartArea) -> SharedString {
    match area {
        PartArea::Bumpers => t!(cx, "parts-area-bumpers"),
        PartArea::Front => t!(cx, "parts-area-front"),
        PartArea::Lights => t!(cx, "parts-area-lights"),
        PartArea::Roof => t!(cx, "parts-area-roof"),
        PartArea::Mirrors => t!(cx, "parts-area-mirrors"),
        PartArea::CabSides => t!(cx, "parts-area-cab"),
        PartArea::Fenders => t!(cx, "parts-area-fenders"),
        PartArea::Sides => t!(cx, "parts-area-sides"),
        PartArea::Exhausts => t!(cx, "parts-area-exhausts"),
        PartArea::Rear => t!(cx, "parts-area-rear"),
        PartArea::FrontWheels => t!(cx, "parts-area-front-wheels"),
        PartArea::RearWheels => t!(cx, "parts-area-rear-wheels"),
        PartArea::Interior => t!(cx, "parts-area-interior"),
        PartArea::Decorations => t!(cx, "parts-area-decorations"),
        PartArea::Other => t!(cx, "parts-area-other"),
    }
}

/// What a slot is called, for its row in the Parts window. The game names its parts but not its
/// slots, so these are the editor's own words, each checked against the game's picture of a part
/// that goes there.
pub fn part_slot_name(cx: &App, slot: &str) -> SharedString {
    if let Some(piece) = wheel_piece(slot) {
        return match piece {
            "tire" => t!(cx, "parts-slot-tyres"),
            "disc" | "rim" | "wheel" => t!(cx, "parts-slot-rims"),
            "hub" => t!(cx, "parts-slot-hubs"),
            "nuts" => t!(cx, "parts-slot-wheel-nuts"),
            "cover" => t!(cx, "parts-slot-wheel-covers"),
            _ => t!(cx, "parts-slot-other"),
        };
    }
    match slot {
        "f_bumper" | "bumper" => t!(cx, "parts-slot-front-bumper"),
        "r_bumper" => t!(cx, "parts-slot-rear-bumper"),
        "b_grill" => t!(cx, "parts-slot-bumper-bar"),
        "f_grill" => t!(cx, "parts-slot-front-bar"),
        "bullbar" => t!(cx, "parts-slot-bull-bar"),
        "airdam" => t!(cx, "parts-slot-air-dam"),
        "hl_guard" => t!(cx, "parts-slot-headlight-guards"),
        "b_detector" => t!(cx, "parts-slot-side-sensor"),
        "grill" | "f_intake" | "f_intake_cab" => t!(cx, "parts-slot-grille"),
        "f_intake_chs" => t!(cx, "parts-slot-lower-grille"),
        "f_inlay_cab" => t!(cx, "parts-slot-grille-insert"),
        "f_inlay_chs" => t!(cx, "parts-slot-lower-grille-insert"),
        "f_intake_bar" | "f_intk_b_cab" => t!(cx, "parts-slot-grille-trim"),
        "f_intk_b_chs" => t!(cx, "parts-slot-lower-grille-trim"),
        "c_grill" => t!(cx, "parts-slot-windscreen-bar"),
        "f_wnd_frame" => t!(cx, "parts-slot-windscreen-trim"),
        "f_logo" => t!(cx, "parts-slot-front-logo"),
        "f_chs_logo" => t!(cx, "parts-slot-lower-front-logo"),
        "f_badge" => t!(cx, "parts-slot-front-badge"),
        "f_banner" => t!(cx, "parts-slot-front-banner"),
        "f_cab_trim" => t!(cx, "parts-slot-front-trim"),
        "f_equip" => t!(cx, "parts-slot-front-equipment"),
        "hood" => t!(cx, "parts-slot-hood"),
        "ornament" => t!(cx, "parts-slot-hood-ornament"),
        "s_guard" => t!(cx, "parts-slot-stone-guard"),
        "deflector" => t!(cx, "parts-slot-bug-deflector"),
        "lghfender" => t!(cx, "parts-slot-fender-guards"),
        "f_light" | "f_light_chs" => t!(cx, "parts-slot-headlights"),
        "f_light_bmp" => t!(cx, "parts-slot-bumper-lights"),
        "f_light_mid" => t!(cx, "parts-slot-grille-lights"),
        "f_light_top" => t!(cx, "parts-slot-upper-lights"),
        "f_turn_light" => t!(cx, "parts-slot-turn-signals"),
        "r_light" => t!(cx, "parts-slot-rear-lights"),
        "beacon" => t!(cx, "parts-slot-beacon"),
        "chs_beacon" => t!(cx, "parts-slot-chassis-beacon"),
        "cabflares" | "topflares" => t!(cx, "parts-slot-roof-marker-lights"),
        "sideflares" => t!(cx, "parts-slot-side-marker-lights"),
        "s_reflector" => t!(cx, "parts-slot-side-reflectors"),
        "sunshld" | "sunshield" => t!(cx, "parts-slot-sun-visor"),
        "r_grill" | "lampbar" => t!(cx, "parts-slot-roof-bar"),
        "cabdefl" => t!(cx, "parts-slot-roof-fairing"),
        "r_deflector" => t!(cx, "parts-slot-roof-deflector"),
        "roof_window" => t!(cx, "parts-slot-roof-window"),
        "l_horn" => t!(cx, "parts-slot-left-horn"),
        "r_horn" => t!(cx, "parts-slot-right-horn"),
        "horns" => t!(cx, "parts-slot-horns"),
        "mirror" => t!(cx, "parts-slot-side-mirrors"),
        "f_mirror" => t!(cx, "parts-slot-front-mirror"),
        "s_mirror" => t!(cx, "parts-slot-kerb-mirror"),
        "fl_mirror" => t!(cx, "parts-slot-left-front-mirror"),
        "fr_mirror" => t!(cx, "parts-slot-right-front-mirror"),
        "mir_guard" => t!(cx, "parts-slot-mirror-guards"),
        "rv_mirror" => t!(cx, "parts-slot-inside-mirror"),
        "doorhndl" => t!(cx, "parts-slot-door-handles"),
        "doorstep" => t!(cx, "parts-slot-steps"),
        "cab_doorstep" => t!(cx, "parts-slot-cab-steps"),
        "cab_door" => t!(cx, "parts-slot-doors"),
        "s_panel" => t!(cx, "parts-slot-side-panels"),
        "s_badge" => t!(cx, "parts-slot-side-badge"),
        "s_logo" => t!(cx, "parts-slot-side-logo"),
        "badge" => t!(cx, "parts-slot-power-badge"),
        "s_deflector" => t!(cx, "parts-slot-side-deflectors"),
        "cor_def" => t!(cx, "parts-slot-corner-deflectors"),
        "s_strip" => t!(cx, "parts-slot-side-trim"),
        "decals" | "p_decal" => t!(cx, "parts-slot-decals"),
        "warnsticker" => t!(cx, "parts-slot-warning-sticker"),
        "hndrail" => t!(cx, "parts-slot-handrails"),
        "f_window" => t!(cx, "parts-slot-windscreen"),
        "filters" => t!(cx, "parts-slot-air-filters"),
        "filter" => t!(cx, "parts-slot-air-intake"),
        "filter_cover" => t!(cx, "parts-slot-air-filter-cover"),
        "f_fender" | "f_fender_cab" => t!(cx, "parts-slot-front-fenders-cab"),
        "f_fender_chs" | "f_fendr_chs" => t!(cx, "parts-slot-front-fenders-chassis"),
        "r_fender" => t!(cx, "parts-slot-rear-fenders"),
        "r_fendr_top" => t!(cx, "parts-slot-rear-fender-tops"),
        "f_mudflap" => t!(cx, "parts-slot-front-mudflaps"),
        "r_mudflap" | "b_mudflap" => t!(cx, "parts-slot-rear-mudflaps"),
        "mudflaps" => t!(cx, "parts-slot-mudflaps"),
        "mudguard" => t!(cx, "parts-slot-mudguards"),
        "sideskirt" => t!(cx, "parts-slot-side-skirts"),
        "sideskrt_bar" => t!(cx, "parts-slot-side-skirt-bars"),
        "sideskrt_hld" => t!(cx, "parts-slot-side-skirt-holders"),
        "tank" => t!(cx, "parts-slot-fuel-tank"),
        "air_tank" => t!(cx, "parts-slot-air-tank"),
        "exhaust" | "cab_exhaust" => t!(cx, "parts-slot-exhaust"),
        "exhaust_l" => t!(cx, "parts-slot-left-exhaust"),
        "exhaust_m" => t!(cx, "parts-slot-middle-exhaust"),
        "exhaust_r" => t!(cx, "parts-slot-right-exhaust"),
        "r_chs_cover" => t!(cx, "parts-slot-chassis-cover"),
        "trlr_cables" => t!(cx, "parts-slot-trailer-cables"),
        "headache_r" => t!(cx, "parts-slot-headache-rack"),
        "rear_cab" | "rear2_cab" => t!(cx, "parts-slot-back-of-cab"),
        "rear_window" => t!(cx, "parts-slot-rear-window"),
        "r_panel" | "bckpanel" => t!(cx, "parts-slot-rear-panel"),
        "r_badge" => t!(cx, "parts-slot-rear-badge"),
        "r_logo" => t!(cx, "parts-slot-rear-logo"),
        "bus_panel" => t!(cx, "parts-slot-destination-sign"),
        "steering_w" => t!(cx, "parts-slot-steering-wheel"),
        "drv_seat" => t!(cx, "parts-slot-driver-seat"),
        "codrv_seat" => t!(cx, "parts-slot-passenger-seat"),
        "p_seats" => t!(cx, "parts-slot-passenger-seats"),
        "carpet" => t!(cx, "parts-slot-carpet"),
        "curtains" => t!(cx, "parts-slot-curtains"),
        "curtain_f" => t!(cx, "parts-slot-windscreen-curtain"),
        "doortrim" => t!(cx, "parts-slot-door-trim"),
        "windowtrim" => t!(cx, "parts-slot-window-trim"),
        "int_trim" => t!(cx, "parts-slot-interior-trim"),
        "int_display" => t!(cx, "parts-slot-display"),
        "intlight_bck" => t!(cx, "parts-slot-lit-sign"),
        "intlight_bgr" => t!(cx, "parts-slot-interior-lights"),
        "set_dashbrd" => t!(cx, "parts-slot-dashboard-space"),
        "set_cuphold" => t!(cx, "parts-slot-cup-holders"),
        "set_glass" => t!(cx, "parts-slot-windscreen-space"),
        "set_lglass" => t!(cx, "parts-slot-phone"),
        "set_cabinet" => t!(cx, "parts-slot-cabinet"),
        "cup_holder" => t!(cx, "parts-slot-in-cup-holder"),
        "l_pillow" => t!(cx, "parts-slot-pillow"),
        "frntglss_mid" => t!(cx, "parts-slot-windscreen-sign"),
        "toyac" => t!(cx, "parts-slot-on-air-vent"),
        "toybed" => t!(cx, "parts-slot-on-bed"),
        "toybig" => t!(cx, "parts-slot-large-item"),
        "toydash" => t!(cx, "parts-slot-small-item"),
        "toyseat" => t!(cx, "parts-slot-on-seat"),
        "toystand" => t!(cx, "parts-slot-on-dashboard"),
        "toyhang" => t!(cx, "parts-slot-hanging"),
        "flag_l" => t!(cx, "parts-slot-left-flag"),
        "flag_r" => t!(cx, "parts-slot-right-flag"),
        "flag_f_l" => t!(cx, "parts-slot-front-left-flag"),
        "flag_f_r" => t!(cx, "parts-slot-front-right-flag"),
        _ => t!(cx, "parts-slot-other"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_in_their_areas() {
        assert_eq!(part_area("f_bumper"), PartArea::Bumpers);
        assert_eq!(part_area("f_disc"), PartArea::FrontWheels);
        assert_eq!(part_area("a_cover"), PartArea::FrontWheels);
        assert_eq!(part_area("r_tire"), PartArea::RearWheels);
        assert_eq!(part_area("toyhang"), PartArea::Decorations);
        assert_eq!(part_area("a_mods_own"), PartArea::Other);
    }
}
