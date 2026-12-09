//! The game's screens a career hasn't unlocked yet: `economy.screen_access_list`, the screens'
//! names (`"screen.trailerman"`). The game takes a screen off the list when the career first earns
//! it: Truck Manager when the first truck is bought, the agency screen when the first recruitment
//! agency is discovered. A screen left on the list stays shut, whatever the save holds otherwise
//! ("To access the Trailer Manager you need to buy your first trailer", with a trailer in the
//! garage; an unlocked agency's screen black, and hiring online refused). Found in ATS,
//! 2026-11-25, by comparing saves before and after the game sold a truck and a trailer and
//! discovered an agency.
//!
//! The Skills screen works the same way (`screen.skills`, and `screen.bus.skills` for the coach
//! career): the game opens it when the career first levels up while driving. A new career given
//! experience or skills in the editor never levels up in the game, so its Skills screen stayed
//! shut (issue #3).
//!
//! Buying trucks online works the same way (`truck.eshop`): the game opens it once the career
//! owns enough trucks ("You need to own at least 5 trucks before you can buy online"; the number
//! is the game's `truck_count_for_online`, 5 in ETS2 and 3 in ATS). Add a truck… and Fill with
//! trucks… can give a career far more than that, and it stayed shut (issue #11). The map of truck
//! dealers and the used trucks (`truck.dealer_map`, `truck.eshop.used_trucks`) open with the first
//! truck dealer discovered ("You have yet to discover any truck dealers"): Unlock every dealer
//! left them shut.
//!
//! So when a save is prepared for writing, the screens the career has earned by what it holds
//! (an own truck, enough to buy online, an own trailer, a hired driver, a discovered dealer or
//! agency, experience or a skill) come off the list, as the game would have taken them off:
//! whatever the editor added, and saves an earlier edit left that way.
//!
//! Quick start can also open buying trucks online for any career, as issue #11 asked
//! (`open_online_dealer`): the one screen the editor opens that the career hasn't earned.

use sii::{Document, Value};

/// Screens a truck of its own unlocks: Truck Manager, its upgrades and diagnostics, and the
/// freight market (which needs a truck of one's own).
const TRUCK_SCREENS: [&str; 4] = [
    "screen.truckman",
    "truck.upgrades",
    "truck.diag",
    "jobs.company",
];

/// Buying trucks online, which enough trucks of its own unlock (`Game::trucks_for_online_dealer`).
const ONLINE_DEALER_SCREENS: [&str; 1] = ["truck.eshop"];

/// Screens a discovered truck dealer unlocks: the map of truck dealers (where Buy online is) and
/// the used trucks.
const DEALER_SCREENS: [&str; 2] = ["truck.dealer_map", "truck.eshop.used_trucks"];

/// What Quick start's Unlock buying trucks online opens: buying online and the used trucks, the
/// two entries issue #11 takes off.
pub const BUY_ONLINE_SCREENS: [&str; 2] = ["truck.eshop", "truck.eshop.used_trucks"];

/// Screens a trailer of its own unlocks: Trailer Manager and its upgrades.
const TRAILER_SCREENS: [&str; 2] = ["screen.trailerman", "trailer.upgrades"];

/// The screen a discovered recruitment agency unlocks.
const AGENCY_SCREENS: [&str; 1] = ["screen.recruit"];

/// The screen a first hired driver unlocks: Driver Manager.
const DRIVER_SCREENS: [&str; 1] = ["screen.driverman"];

/// The truck career's Skills screen, and the fields that show the career has earned it: any
/// experience, or any skill (ADR is a set of classes, the others levels).
const TRUCK_SKILL_SCREENS: [&str; 1] = ["screen.skills"];
const TRUCK_CAREER_FIELDS: [&str; 7] = [
    "experience_points",
    "adr",
    "long_dist",
    "heavy",
    "fragile",
    "urgent",
    "mechanical",
];

/// The coach career's Skills screen (Coaches DLC), and its experience and skills.
const COACH_SKILL_SCREENS: [&str; 1] = ["screen.bus.skills"];
const COACH_CAREER_FIELDS: [&str; 4] = [
    "bus_experience_points",
    "long_duty",
    "tight_schedule",
    "satisfaction_decrease",
];

/// The screens still locked (`screen.bank` …), unquoted.
pub fn locked_screens(document: &Document) -> Vec<String> {
    document
        .first_of_kind("economy")
        .map(|economy| {
            economy
                .items("screen_access_list")
                .iter()
                .map(|name| sii::value::parse_string(name).to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Takes the screens the career has earned off the locked list (see the module's notes).
/// `trucks_for_online` is how many trucks of its own open buying online (the installed game's
/// number, or `Game::trucks_for_online_dealer`). Returns how many came off.
pub fn unlock_earned_screens(document: &mut Document, trucks_for_online: usize) -> usize {
    let Some(economy) = document.first_of_kind("economy") else {
        return 0;
    };
    let player = economy.single("player").and_then(|id| document.unit(id));
    let count = |list: &str| player.map_or(0, |player| player.items(list).len());
    let mut earned: Vec<&str> = Vec::new();
    if count("trucks") > 0 {
        earned.extend(TRUCK_SCREENS);
    }
    if count("trucks") >= trucks_for_online {
        earned.extend(ONLINE_DEALER_SCREENS);
    }
    if count("trailers") > 0 {
        earned.extend(TRAILER_SCREENS);
    }
    // The player's own unit is the list's first entry: a hired driver is any after it.
    let has_hired = player.is_some_and(|player| {
        player
            .items("drivers")
            .iter()
            .filter_map(|id| document.unit(id))
            .any(|unit| unit.kind == "driver_ai")
    });
    if has_hired {
        earned.extend(DRIVER_SCREENS);
    }
    if !economy.items("unlocked_dealers").is_empty() {
        earned.extend(DEALER_SCREENS);
    }
    if !economy.items("unlocked_recruitments").is_empty() {
        earned.extend(AGENCY_SCREENS);
    }
    // A field missing (a save from before coaches) or not a number counts as nothing earned.
    let has_any = |fields: &[&str]| {
        fields.iter().any(|field| {
            economy
                .single(field)
                .and_then(sii::value::parse_i64)
                .is_some_and(|amount| amount > 0)
        })
    };
    if has_any(&TRUCK_CAREER_FIELDS) {
        earned.extend(TRUCK_SKILL_SCREENS);
    }
    if has_any(&COACH_CAREER_FIELDS) {
        earned.extend(COACH_SKILL_SCREENS);
    }
    unlock_screens(document, &earned)
}

/// Opens buying trucks online and the used trucks, whatever the career holds (Quick start's
/// Unlock buying trucks online, issue #11). Returns how many came off the locked list.
pub fn open_online_dealer(document: &mut Document) -> usize {
    unlock_screens(document, &BUY_ONLINE_SCREENS)
}

/// Takes `screens` off the locked list, keeping the rest in their order. Returns how many came
/// off.
fn unlock_screens(document: &mut Document, screens: &[&str]) -> usize {
    let Some(economy) = document.first_of_kind("economy") else {
        return 0;
    };
    let economy_id = economy.id.clone();
    let locked = economy.items("screen_access_list");
    let kept: Vec<String> = locked
        .iter()
        .filter(|name| !screens.contains(&sii::value::parse_string(name).as_ref()))
        .cloned()
        .collect();
    let unlocked = locked.len() - kept.len();
    if unlocked > 0
        && let Some(mut economy) = document.unit_mut(&economy_id)
    {
        economy.set("screen_access_list", Value::Array(kept));
    }
    unlocked
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n unlocked_recruitments: 1\r\n unlocked_recruitments[0]: lyon\r\n screen_access_list: 5\r\n screen_access_list[0]: \"screen.bank\"\r\n screen_access_list[1]: \"screen.truckman\"\r\n screen_access_list[2]: \"screen.trailerman\"\r\n screen_access_list[3]: \"screen.recruit\"\r\n screen_access_list[4]: \"jobs.company\"\r\n}\r\n\r\nplayer : p {\r\n trucks: 0\r\n trailers: 1\r\n trailers[0]: t\r\n}\r\n\r\n}\r\n";

    #[test]
    fn unlocks_what_the_career_has_earned_and_nothing_else() {
        let mut document = sii::parse_text(SAVE).expect("parses");
        // A trailer and an agency, no truck: Trailer Manager and the agency screen open; Truck
        // Manager and the freight market stay shut, the bank too.
        assert_eq!(unlock_earned_screens(&mut document, 5), 2);
        assert_eq!(
            locked_screens(&document),
            ["screen.bank", "screen.truckman", "jobs.company"]
        );
        // Nothing more to do the second time.
        assert_eq!(unlock_earned_screens(&mut document, 5), 0);
    }

    /// A new career: no experience, no skills, both Skills screens shut.
    const NEW_CAREER: &str = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n screen_access_list: 3\r\n screen_access_list[0]: \"screen.skills\"\r\n screen_access_list[1]: \"screen.bus.skills\"\r\n screen_access_list[2]: \"screen.bank\"\r\n experience_points: 0\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n bus_experience_points: 0\r\n long_duty: 0\r\n tight_schedule: 0\r\n satisfaction_decrease: 0\r\n}\r\n\r\nplayer : p {\r\n}\r\n\r\n}\r\n";

    #[test]
    fn a_new_career_keeps_its_skills_screens_shut() {
        let mut document = sii::parse_text(NEW_CAREER).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 5), 0);
    }

    #[test]
    fn experience_or_a_skill_opens_the_skills_screen() {
        for earned in [
            " experience_points: 1200\r\n",
            " adr: 2\r\n",
            " mechanical: 1\r\n",
        ] {
            let field = earned.split(':').next().expect("has a name");
            let text = NEW_CAREER.replace(&format!("{field}: 0\r\n"), earned);
            let mut document = sii::parse_text(&text).expect("parses");
            assert_eq!(unlock_earned_screens(&mut document, 5), 1, "{field}");
            assert_eq!(
                locked_screens(&document),
                ["screen.bus.skills", "screen.bank"],
                "{field}"
            );
        }
    }

    #[test]
    fn coach_experience_or_a_coach_skill_opens_the_coach_skills_screen() {
        for earned in [" bus_experience_points: 800\r\n", " long_duty: 1\r\n"] {
            let field = earned.split(':').next().expect("has a name");
            let text = NEW_CAREER.replace(&format!("{field}: 0\r\n"), earned);
            let mut document = sii::parse_text(&text).expect("parses");
            assert_eq!(unlock_earned_screens(&mut document, 5), 1, "{field}");
            assert_eq!(
                locked_screens(&document),
                ["screen.skills", "screen.bank"],
                "{field}"
            );
        }
    }

    #[test]
    fn a_save_from_before_coaches_still_opens_the_truck_skills_screen() {
        let text = NEW_CAREER
            .replace(" bus_experience_points: 0\r\n long_duty: 0\r\n tight_schedule: 0\r\n satisfaction_decrease: 0\r\n", "")
            .replace(" experience_points: 0\r\n", " experience_points: 300\r\n");
        let mut document = sii::parse_text(&text).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 5), 1);
        assert_eq!(
            locked_screens(&document),
            ["screen.bus.skills", "screen.bank"]
        );
    }

    /// A career with `trucks` trucks of its own and `dealers` truck dealers discovered, the
    /// dealer screens all shut.
    fn career(trucks: usize, dealers: usize) -> String {
        let truck_list: String = (0..trucks)
            .map(|index| format!(" trucks[{index}]: truck.{index}\r\n"))
            .collect();
        let dealer_list: String = (0..dealers)
            .map(|index| format!(" unlocked_dealers[{index}]: city{index}\r\n"))
            .collect();
        format!(
            "SiiNunit\r\n{{\r\neconomy : e {{\r\n player: p\r\n unlocked_dealers: {dealers}\r\n{dealer_list} screen_access_list: 4\r\n screen_access_list[0]: \"truck.dealer_map\"\r\n screen_access_list[1]: \"truck.eshop\"\r\n screen_access_list[2]: \"truck.eshop.used_trucks\"\r\n screen_access_list[3]: \"screen.bank\"\r\n}}\r\n\r\nplayer : p {{\r\n trucks: {trucks}\r\n{truck_list}}}\r\n\r\n}}\r\n"
        )
    }

    #[test]
    fn enough_trucks_open_buying_online() {
        // ETS2's five: four keep it shut, five or more open it, and nothing else.
        for trucks in [0, 4] {
            let mut document = sii::parse_text(&career(trucks, 0)).expect("parses");
            assert_eq!(
                unlock_earned_screens(&mut document, 5),
                0,
                "{trucks} trucks"
            );
        }
        for trucks in [5, 40] {
            let mut document = sii::parse_text(&career(trucks, 0)).expect("parses");
            assert_eq!(
                unlock_earned_screens(&mut document, 5),
                1,
                "{trucks} trucks"
            );
            assert_eq!(
                locked_screens(&document),
                ["truck.dealer_map", "truck.eshop.used_trucks", "screen.bank"],
                "{trucks} trucks"
            );
        }
        // ATS's three.
        let mut document = sii::parse_text(&career(3, 0)).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 3), 1);
    }

    #[test]
    fn a_discovered_dealer_opens_the_dealer_map_and_used_trucks() {
        let mut document = sii::parse_text(&career(1, 1)).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 5), 2);
        assert_eq!(locked_screens(&document), ["truck.eshop", "screen.bank"]);
    }

    #[test]
    fn quick_start_opens_buying_online_for_any_career() {
        // No truck and no dealer: buying online and the used trucks open, the rest stays.
        let mut document = sii::parse_text(&career(0, 0)).expect("parses");
        assert_eq!(open_online_dealer(&mut document), 2);
        assert_eq!(
            locked_screens(&document),
            ["truck.dealer_map", "screen.bank"]
        );
        // Already open: nothing to do.
        assert_eq!(open_online_dealer(&mut document), 0);
    }

    #[test]
    fn a_hired_driver_opens_driver_manager() {
        let text = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n screen_access_list: 2\r\n screen_access_list[0]: \"screen.driverman\"\r\n screen_access_list[1]: \"screen.bank\"\r\n}\r\n\r\nplayer : p {\r\n drivers: 1\r\n drivers[0]: me\r\n}\r\n\r\ndriver_player : me {\r\n}\r\n\r\ndriver_ai : driver.4 {\r\n}\r\n\r\n}\r\n";
        // The player alone isn't a hired driver.
        let mut document = sii::parse_text(text).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 5), 0);
        let hired = text.replace(
            " drivers: 1\r\n drivers[0]: me\r\n",
            " drivers: 2\r\n drivers[0]: me\r\n drivers[1]: driver.4\r\n",
        );
        let mut document = sii::parse_text(&hired).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document, 5), 1);
        assert_eq!(locked_screens(&document), ["screen.bank"]);
    }
}
