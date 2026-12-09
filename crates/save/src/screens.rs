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
//! The online truck dealer works the same way (`truck.eshop`): the game opens it once the career
//! has bought five trucks (issue #11). Add a truck… and Fill with trucks… can give a career far
//! more trucks than it bought, and its online dealer stayed shut.
//!
//! So when a save is prepared for writing, the screens the career has earned by what it holds
//! (an own truck, five of them, an own trailer, a hired driver, an unlocked agency, experience or
//! a skill) come off the list, as the game would have taken them off: whatever the editor added,
//! and saves an earlier edit left that way.

use sii::{Document, Value};

/// Screens a truck of its own unlocks: Truck Manager, its upgrades and diagnostics, the freight
/// market (which needs a truck of one's own), and the online dealer's used trucks (shut in every
/// career found with no truck, open in every one with a truck).
const TRUCK_SCREENS: [&str; 5] = [
    "screen.truckman",
    "truck.upgrades",
    "truck.diag",
    "jobs.company",
    "truck.eshop.used_trucks",
];

/// The online truck dealer, and how many trucks open it: the game's five bought. Counted as owned
/// here, as that's what a save holds (one sold since doesn't shut it again in the game).
const ONLINE_DEALER_SCREENS: [&str; 1] = ["truck.eshop"];
const TRUCKS_FOR_ONLINE_DEALER: usize = 5;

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

/// Takes the screens the career has earned off the locked list (see the module's notes). Returns
/// how many came off.
pub fn unlock_earned_screens(document: &mut Document) -> usize {
    let Some(economy) = document.first_of_kind("economy") else {
        return 0;
    };
    let economy_id = economy.id.clone();
    let player = economy.single("player").and_then(|id| document.unit(id));
    let count = |list: &str| player.map_or(0, |player| player.items(list).len());
    let mut earned: Vec<&str> = Vec::new();
    if count("trucks") > 0 {
        earned.extend(TRUCK_SCREENS);
    }
    if count("trucks") >= TRUCKS_FOR_ONLINE_DEALER {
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
    let locked = economy.items("screen_access_list");
    let kept: Vec<String> = locked
        .iter()
        .filter(|name| !earned.contains(&sii::value::parse_string(name).as_ref()))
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
        assert_eq!(unlock_earned_screens(&mut document), 2);
        assert_eq!(
            locked_screens(&document),
            ["screen.bank", "screen.truckman", "jobs.company"]
        );
        // Nothing more to do the second time.
        assert_eq!(unlock_earned_screens(&mut document), 0);
    }

    /// A new career: no experience, no skills, both Skills screens shut.
    const NEW_CAREER: &str = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n screen_access_list: 3\r\n screen_access_list[0]: \"screen.skills\"\r\n screen_access_list[1]: \"screen.bus.skills\"\r\n screen_access_list[2]: \"screen.bank\"\r\n experience_points: 0\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n bus_experience_points: 0\r\n long_duty: 0\r\n tight_schedule: 0\r\n satisfaction_decrease: 0\r\n}\r\n\r\nplayer : p {\r\n}\r\n\r\n}\r\n";

    #[test]
    fn a_new_career_keeps_its_skills_screens_shut() {
        let mut document = sii::parse_text(NEW_CAREER).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document), 0);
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
            assert_eq!(unlock_earned_screens(&mut document), 1, "{field}");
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
            assert_eq!(unlock_earned_screens(&mut document), 1, "{field}");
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
        assert_eq!(unlock_earned_screens(&mut document), 1);
        assert_eq!(
            locked_screens(&document),
            ["screen.bus.skills", "screen.bank"]
        );
    }

    /// A career with `trucks` trucks of its own and both online dealer screens shut.
    fn with_trucks(trucks: usize) -> String {
        let list: String = (0..trucks)
            .map(|index| format!(" trucks[{index}]: truck.{index}\r\n"))
            .collect();
        format!(
            "SiiNunit\r\n{{\r\neconomy : e {{\r\n player: p\r\n screen_access_list: 3\r\n screen_access_list[0]: \"truck.eshop\"\r\n screen_access_list[1]: \"truck.eshop.used_trucks\"\r\n screen_access_list[2]: \"screen.bank\"\r\n}}\r\n\r\nplayer : p {{\r\n trucks: {trucks}\r\n{list}}}\r\n\r\n}}\r\n"
        )
    }

    #[test]
    fn five_trucks_open_the_online_dealer() {
        // None: both shut.
        let mut document = sii::parse_text(&with_trucks(0)).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document), 0);
        // One to four: used trucks open, the dealer itself still shut.
        for trucks in [1, 4] {
            let mut document = sii::parse_text(&with_trucks(trucks)).expect("parses");
            assert_eq!(unlock_earned_screens(&mut document), 1, "{trucks} trucks");
            assert_eq!(
                locked_screens(&document),
                ["truck.eshop", "screen.bank"],
                "{trucks} trucks"
            );
        }
        // Five or more: both open, nothing else.
        for trucks in [5, 40] {
            let mut document = sii::parse_text(&with_trucks(trucks)).expect("parses");
            assert_eq!(unlock_earned_screens(&mut document), 2, "{trucks} trucks");
            assert_eq!(
                locked_screens(&document),
                ["screen.bank"],
                "{trucks} trucks"
            );
        }
    }

    #[test]
    fn a_hired_driver_opens_driver_manager() {
        let text = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n screen_access_list: 2\r\n screen_access_list[0]: \"screen.driverman\"\r\n screen_access_list[1]: \"screen.bank\"\r\n}\r\n\r\nplayer : p {\r\n drivers: 1\r\n drivers[0]: me\r\n}\r\n\r\ndriver_player : me {\r\n}\r\n\r\ndriver_ai : driver.4 {\r\n}\r\n\r\n}\r\n";
        // The player alone isn't a hired driver.
        let mut document = sii::parse_text(text).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document), 0);
        let hired = text.replace(
            " drivers: 1\r\n drivers[0]: me\r\n",
            " drivers: 2\r\n drivers[0]: me\r\n drivers[1]: driver.4\r\n",
        );
        let mut document = sii::parse_text(&hired).expect("parses");
        assert_eq!(unlock_earned_screens(&mut document), 1);
        assert_eq!(locked_screens(&document), ["screen.bank"]);
    }
}
