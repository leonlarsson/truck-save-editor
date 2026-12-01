//! Adding drivers to the company: the drivers still for hire, and putting one in a garage.
//!
//! A save holds every driver the game will ever offer, as `driver_ai` units, from the day the
//! career starts (354 of them in the saves looked at, `driver.<n>`, where `<n>` also picks the
//! driver's face and name in the game). Each is in exactly one list: `economy.driver_pool` (not
//! offered yet), `economy.drivers_offer` (at the recruitment agencies now) or `player.drivers`
//! (hired, after the player's own `driver_player`). So a driver is never made: adding one moves
//! it from a for-hire list to the player's, and there are only so many to add.
//!
//! What differs between a driver for hire and a hired one, in every save looked at:
//!
//! - the list it's in, and an entry in each list that runs alongside `player.drivers`
//!   (`removals.rs` names them; a new entry is `0`, or `false` in `driver_quit_warned`);
//! - a garage slot: `garage.drivers[i]`, where the truck in `vehicles[i]` is the one it drives;
//! - `hometown` and `current_city`: empty for hire, the garage's city once hired;
//! - `training_policy`: `0` for hire, `1` hired;
//! - a hired driver with nothing to do (`state: 1`) has one event in the economy's queue
//!   (`param: 3`), which is what sends it looking for work. Drivers for hire have none.
//!
//! Its job (`driver_job`) and profit log are there already, empty. Nothing is paid: the game's
//! hiring fee isn't taken.
//!
//! A few drivers for hire have a hometown and a `state` with its top bit set: they look like
//! drivers the player hired once and dismissed. What that bit asks of the game isn't known, so
//! they're left for the game to offer.

use sii::{Document, Field, Unit, Value};

use crate::copies::{player, push_item};
use crate::drivers::{Driver, read_driver};
use crate::removals::{DRIVER_LISTS, parallel_lists};

/// The economy's lists of drivers for hire: at the agencies now, then not offered yet.
const FOR_HIRE_LISTS: [&str; 2] = ["drivers_offer", "driver_pool"];
/// A driver with nothing to do, hired or for hire.
const IDLE_STATE: &str = "1";
/// What every hired driver has (drivers for hire have `0`).
const HIRED_TRAINING_POLICY: &str = "1";
/// The event a hired driver with nothing to do waits for.
const LOOK_FOR_WORK_EVENT: &str = "3";

/// Why a driver can't be added to a garage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HireProblem {
    /// The save has no such driver for hire (hired already, or not one the editor adds).
    NotForHire,
    /// The garage isn't the company's (or the truck isn't in one of its garages).
    NotAGarage,
    /// Every driver slot of the garage is taken.
    GarageFull,
    /// The truck has a driver already.
    TruckHasDriver,
    /// The save's lists aren't in a shape the editor knows (a newer game version).
    UnknownShape,
}

/// Whether a unit is a driver the editor can add: one with nothing to do and no history.
fn is_plain(unit: &Unit) -> bool {
    unit.kind == "driver_ai" && unit.single("state") == Some(IDLE_STATE)
}

/// The drivers that can be added, best first: most skill levels and hazard classes, then most
/// experience. Their hometown is empty (they get the garage's city) and they have no truck.
pub fn drivers_for_hire(document: &Document) -> Vec<Driver> {
    let Some(economy) = document.first_of_kind("economy") else {
        return Vec::new();
    };
    let mut drivers: Vec<Driver> = FOR_HIRE_LISTS
        .iter()
        .flat_map(|list| economy.items(list))
        .filter_map(|id| document.unit(id))
        .filter(|unit| is_plain(unit))
        .map(|unit| read_driver(unit, None))
        .collect();
    // Best first; the save's order (the agencies' drivers before the pool's) breaks ties, since
    // the sort is stable.
    drivers.sort_by_key(|driver| std::cmp::Reverse((skill_total(driver), driver.experience)));
    drivers
}

/// A driver's skill levels and hazard classes, added up.
fn skill_total(driver: &Driver) -> u32 {
    let levels: u32 = driver
        .skills
        .levels()
        .iter()
        .map(|(_, level)| u32::from(*level))
        .sum();
    levels + driver.skills.adr.count_ones()
}

/// Whether a garage is the company's.
fn is_owned(garage: &Unit) -> bool {
    garage.kind == "garage" && garage.single("status").unwrap_or("0") != "0"
}

/// The slot a new driver takes in a garage: the first with a truck and no driver, else the first
/// with no driver.
fn free_driver_slot(garage: &Unit) -> Option<usize> {
    let vehicles = garage.items("vehicles");
    let drivers = garage.items("drivers");
    let is_free = |index: &usize| drivers[*index] == "null";
    let has_truck = |index: &usize| vehicles.get(*index).is_some_and(|truck| truck != "null");
    (0..drivers.len())
        .filter(is_free)
        .find(has_truck)
        .or_else(|| (0..drivers.len()).find(is_free))
}

/// The company's garages with a free driver slot, in the save's order.
pub fn hire_targets(document: &Document) -> Vec<String> {
    document
        .units_of_kind("garage")
        .filter(|garage| is_owned(garage) && free_driver_slot(garage).is_some())
        .map(|garage| garage.id.clone())
        .collect()
}

/// A driver for every free slot there's a driver for: (driver, garage) pairs to hand to
/// `hire_driver` in this order. Slots with a truck waiting for a driver come first and get the
/// best drivers; then the empty ones, garage by garage. With `only`, just those garages' slots
/// (one garage's panel, or the garages picked in the list).
pub fn fill_plan(document: &Document, only: Option<&[String]>) -> Vec<(String, String)> {
    let mut with_truck: Vec<String> = Vec::new();
    let mut without: Vec<String> = Vec::new();
    let is_wanted = |garage: &&Unit| only.is_none_or(|ids| ids.contains(&garage.id));
    for garage in document
        .units_of_kind("garage")
        .filter(|g| is_owned(g))
        .filter(is_wanted)
    {
        let vehicles = garage.items("vehicles");
        for (index, driver) in garage.items("drivers").iter().enumerate() {
            if driver != "null" {
                continue;
            }
            if vehicles.get(index).is_some_and(|truck| truck != "null") {
                with_truck.push(garage.id.clone());
            } else {
                without.push(garage.id.clone());
            }
        }
    }
    drivers_for_hire(document)
        .into_iter()
        .map(|driver| driver.id)
        .zip(with_truck.into_iter().chain(without))
        .collect()
}

/// Adds a driver for hire to one of the company's garages (see the module's notes for what
/// changes). The truck in the slot it takes, if any, is the one it drives.
pub fn hire_driver(document: &mut Document, driver: &str, garage: &str) -> Result<(), HireProblem> {
    let garage_unit = document
        .unit(garage)
        .filter(|unit| is_owned(unit))
        .ok_or(HireProblem::NotAGarage)?;
    let slot = free_driver_slot(garage_unit).ok_or(HireProblem::GarageFull)?;
    hire_into(document, driver, garage, slot)
}

/// Adds a driver for hire to drive one truck: into the driver slot beside it, in whichever of the
/// company's garages it's in now (Add a driver in a truck's panel).
pub fn hire_driver_for_truck(
    document: &mut Document,
    driver: &str,
    truck: &str,
) -> Result<(), HireProblem> {
    let (garage, slot) = slot_of(document, truck).ok_or(HireProblem::NotAGarage)?;
    let garage_unit = document
        .unit(&garage)
        .filter(|unit| is_owned(unit))
        .ok_or(HireProblem::NotAGarage)?;
    match garage_unit.items("drivers").get(slot) {
        Some(id) if id == "null" => hire_into(document, driver, &garage, slot),
        Some(_) => Err(HireProblem::TruckHasDriver),
        // The garage's two lists aren't the same length: not a shape the editor knows.
        None => Err(HireProblem::UnknownShape),
    }
}

/// The driver in a truck's garage slot (hired, or the player's own), if it has one.
pub fn truck_driver(document: &Document, truck: &str) -> Option<String> {
    let (garage, slot) = slot_of(document, truck)?;
    document
        .unit(&garage)?
        .items("drivers")
        .get(slot)
        .filter(|id| *id != "null")
        .cloned()
}

/// The garage and slot a truck is in.
fn slot_of(document: &Document, truck: &str) -> Option<(String, usize)> {
    document.units_of_kind("garage").find_map(|garage| {
        garage
            .items("vehicles")
            .iter()
            .position(|id| id == truck)
            .map(|index| (garage.id.clone(), index))
    })
}

/// Adds a driver for hire into one driver slot of an owned garage (`hire_driver` and
/// `hire_driver_for_truck` have picked it and checked it's free).
fn hire_into(
    document: &mut Document,
    driver: &str,
    garage: &str,
    slot: usize,
) -> Result<(), HireProblem> {
    let economy = document
        .first_of_kind("economy")
        .ok_or(HireProblem::UnknownShape)?;
    let economy_id = economy.id.clone();
    // The list it's for hire in.
    let source = FOR_HIRE_LISTS
        .iter()
        .find(|list| economy.items(list).iter().any(|id| id == driver))
        .ok_or(HireProblem::NotForHire)?;
    if !document.unit(driver).is_some_and(is_plain) {
        return Err(HireProblem::NotForHire);
    }
    let city = garage.strip_prefix("garage.").unwrap_or(garage).to_string();
    let player_id = player(document).ok_or(HireProblem::UnknownShape)?;
    let lists = parallel_lists(document, &player_id, &DRIVER_LISTS, "driver_", &[])
        .map_err(|_| HireProblem::UnknownShape)?;

    // Out of the for-hire list.
    let left: Vec<String> = economy
        .items(source)
        .iter()
        .filter(|id| *id != driver)
        .cloned()
        .collect();
    if let Some(mut economy) = document.unit_mut(&economy_id) {
        economy.set(source, Value::Array(left));
    }

    // Into the player's list, with an entry in each list alongside it.
    let player_unit = document
        .unit(&player_id)
        .cloned()
        .ok_or(HireProblem::UnknownShape)?;
    if let Some(mut player) = document.unit_mut(&player_id) {
        for list in &lists {
            let entry = match list.as_str() {
                "drivers" => driver,
                "driver_quit_warned" => "false",
                _ => "0",
            };
            player.set(list, push_item(&player_unit, list, entry));
        }
    }

    // Into the garage's slot.
    let mut slots = garage_unit_drivers(document, garage);
    if let Some(entry) = slots.get_mut(slot) {
        *entry = driver.to_string();
    }
    if let Some(mut unit) = document.unit_mut(garage) {
        unit.set("drivers", Value::Array(slots));
    }

    // The driver's own fields.
    if let Some(mut unit) = document.unit_mut(driver) {
        unit.set("hometown", Value::single(city.clone()));
        unit.set("current_city", Value::single(city));
        unit.set("training_policy", Value::single(HIRED_TRAINING_POLICY));
    }
    schedule_looking_for_work(document, &economy_id, driver);
    Ok(())
}

/// A garage's driver slots, as they are now.
fn garage_unit_drivers(document: &Document, garage: &str) -> Vec<String> {
    document
        .unit(garage)
        .map(|unit| unit.items("drivers").to_vec())
        .unwrap_or_default()
}

/// Puts the event a hired driver with nothing to do waits for into the economy's queue, due now
/// (the game's clock, `economy.game_time`), in the queue's order: by time. A save without a queue
/// or a clock gets none.
fn schedule_looking_for_work(document: &mut Document, economy_id: &str, driver: &str) {
    let Some(economy) = document.unit(economy_id) else {
        return;
    };
    let Some(now) = economy.single("game_time").and_then(sii::value::parse_i64) else {
        return;
    };
    let Some(queue_id) = economy.single("event_queue").map(str::to_string) else {
        return;
    };
    let Some(queue) = document.unit(&queue_id) else {
        return;
    };
    let mut events = queue.items("data").to_vec();
    // After every event due by now, before the later ones.
    let time_of = |event: &String| {
        document
            .unit(event)
            .and_then(|unit| unit.single("time"))
            .and_then(sii::value::parse_i64)
            .unwrap_or(i64::MIN)
    };
    let at = events.partition_point(|event| time_of(event) <= now);
    let Some(id) = document.unused_nameless_ids(1).pop() else {
        return;
    };
    let mut event = Unit::new("economy_event", id.clone());
    for (name, value) in [
        ("time", now.to_string()),
        ("unit_link", driver.to_string()),
        ("param", LOOK_FOR_WORK_EVENT.to_string()),
    ] {
        event.fields.push(Field {
            name: name.to_string(),
            value: Value::single(value),
        });
    }
    events.insert(at, id);
    document.push(event);
    if let Some(mut queue) = document.unit_mut(&queue_id) {
        queue.set("data", Value::Array(events));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A company with the player and one hired driver in a three-slot garage (one truck waiting
    /// for a driver), an unowned garage, and three drivers for hire: one at an agency, one in the
    /// pool with better skills, and one that was hired once before.
    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : e {\r\n player: p\r\n game_time: 500\r\n event_queue: q\r\n garages: 2\r\n garages[0]: garage.lyon\r\n garages[1]: garage.rome\r\n drivers_offer: 1\r\n drivers_offer[0]: driver.7\r\n driver_pool: 2\r\n driver_pool[0]: driver.8\r\n driver_pool[1]: driver.9\r\n}\r\n\r\nplayer : p {\r\n drivers: 2\r\n drivers[0]: me\r\n drivers[1]: driver.3\r\n driver_flags: 2\r\n driver_flags[0]: 0\r\n driver_flags[1]: 0\r\n driver_readiness_timer: 2\r\n driver_readiness_timer[0]: 0\r\n driver_readiness_timer[1]: 0\r\n driver_quit_warned: 0\r\n}\r\n\r\ndriver_player : me {\r\n profit_log: null\r\n}\r\n\r\ndriver_ai : driver.3 {\r\n adr: 1\r\n long_dist: 2\r\n hometown: lyon\r\n current_city: lyon\r\n state: 2\r\n experience_points: 900\r\n training_policy: 1\r\n}\r\n\r\ndriver_ai : driver.7 {\r\n adr: 0\r\n long_dist: 1\r\n hometown: \"\"\r\n current_city: \"\"\r\n state: 1\r\n experience_points: 40\r\n training_policy: 0\r\n}\r\n\r\ndriver_ai : driver.8 {\r\n adr: 3\r\n long_dist: 4\r\n hometown: \"\"\r\n current_city: \"\"\r\n state: 1\r\n experience_points: 300\r\n training_policy: 0\r\n}\r\n\r\ndriver_ai : driver.9 {\r\n adr: 63\r\n long_dist: 6\r\n hometown: rome\r\n current_city: rome\r\n state: 2147483649\r\n experience_points: 5000\r\n training_policy: 0\r\n}\r\n\r\neconomy_event_queue : q {\r\n data: 2\r\n data[0]: _nameless.1.10\r\n data[1]: _nameless.1.20\r\n}\r\n\r\neconomy_event : _nameless.1.10 {\r\n time: 480\r\n unit_link: driver.3\r\n param: 4\r\n}\r\n\r\neconomy_event : _nameless.1.20 {\r\n time: 900\r\n unit_link: driver.3\r\n param: 2\r\n}\r\n\r\ngarage : garage.lyon {\r\n vehicles: 3\r\n vehicles[0]: truck.a\r\n vehicles[1]: null\r\n vehicles[2]: truck.b\r\n drivers: 3\r\n drivers[0]: driver.3\r\n drivers[1]: null\r\n drivers[2]: null\r\n trailers: 0\r\n status: 2\r\n}\r\n\r\ngarage : garage.rome {\r\n vehicles: 0\r\n drivers: 0\r\n trailers: 0\r\n status: 0\r\n}\r\n\r\n}\r\n";

    fn document() -> Document {
        sii::parse_text(SAVE).expect("the sample parses")
    }

    #[test]
    fn lists_drivers_for_hire_best_first() {
        let drivers = drivers_for_hire(&document());
        // The one hired before (`driver.9`) isn't offered.
        let ids: Vec<&str> = drivers.iter().map(|driver| driver.id.as_str()).collect();
        assert_eq!(ids, ["driver.8", "driver.7"]);
        assert_eq!(drivers[0].skills.long_distance, 4);
        assert_eq!(drivers[0].truck, None);
    }

    #[test]
    fn offers_owned_garages_with_a_free_driver_slot() {
        assert_eq!(hire_targets(&document()), ["garage.lyon"]);
    }

    #[test]
    fn adds_a_driver_to_the_truck_waiting_for_one() {
        let mut document = document();
        hire_driver(&mut document, "driver.7", "garage.lyon").expect("hires");

        let economy = document.unit("e").expect("economy");
        assert!(economy.items("drivers_offer").is_empty());
        assert_eq!(economy.items("driver_pool"), ["driver.8", "driver.9"]);

        let player = document.unit("p").expect("player");
        assert_eq!(player.items("drivers"), ["me", "driver.3", "driver.7"]);
        assert_eq!(player.items("driver_flags"), ["0", "0", "0"]);
        assert_eq!(player.items("driver_readiness_timer"), ["0", "0", "0"]);
        // A list a newer save keeps empty stays empty.
        assert!(player.items("driver_quit_warned").is_empty());

        // The slot with a truck and no driver, not the first free one.
        let garage = document.unit("garage.lyon").expect("garage");
        assert_eq!(garage.items("drivers"), ["driver.3", "null", "driver.7"]);

        let driver = document.unit("driver.7").expect("driver");
        assert_eq!(driver.single("hometown"), Some("lyon"));
        assert_eq!(driver.single("current_city"), Some("lyon"));
        assert_eq!(driver.single("training_policy"), Some("1"));
        assert_eq!(driver.single("state"), Some("1"));

        // Its event, due now, between the earlier and the later one.
        let events = document.unit("q").expect("queue").items("data").to_vec();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0], "_nameless.1.10");
        assert_eq!(events[2], "_nameless.1.20");
        let event = document.unit(&events[1]).expect("event");
        assert_eq!(event.kind, "economy_event");
        assert_eq!(event.single("time"), Some("500"));
        assert_eq!(event.single("unit_link"), Some("driver.7"));
        assert_eq!(event.single("param"), Some("3"));

        // It reads as a hired driver, with the slot's truck, and nothing is left unreachable.
        let hired = crate::drivers(&document);
        let added = hired.iter().find(|d| d.id == "driver.7").expect("listed");
        assert_eq!(added.truck.as_deref(), Some("truck.b"));
        assert_eq!(crate::drop_unreachable(&mut document), 0);
    }

    #[test]
    fn a_clock_that_isnt_a_number_adds_no_event_and_keeps_the_others() {
        // `nil` in place of the clock, and an event using the whole unsigned 32-bit range: the
        // driver is still added, no event is guessed at, and the others are left as they are.
        let text = SAVE
            .replace(" game_time: 500\r\n", " game_time: nil\r\n")
            .replace(" param: 2\r\n", " param: 4294967295\r\n");
        let mut document = sii::parse_text(&text).expect("parses");
        hire_driver(&mut document, "driver.7", "garage.lyon").expect("hires");
        let events = document.unit("q").expect("queue").items("data").to_vec();
        assert_eq!(events, ["_nameless.1.10", "_nameless.1.20"]);
        let kept = document.unit("_nameless.1.20").expect("event");
        assert_eq!(kept.single("param"), Some("4294967295"));
        assert_eq!(
            document.unit("e").and_then(|e| e.single("game_time")),
            Some("nil")
        );
    }

    #[test]
    fn an_older_saves_quit_warnings_get_an_entry() {
        let text = SAVE.replace(
            " driver_quit_warned: 0\r\n",
            " driver_quit_warned: 2\r\n driver_quit_warned[0]: false\r\n driver_quit_warned[1]: false\r\n",
        );
        let mut document = sii::parse_text(&text).expect("parses");
        hire_driver(&mut document, "driver.8", "garage.lyon").expect("hires");
        let player = document.unit("p").expect("player");
        assert_eq!(
            player.items("driver_quit_warned"),
            ["false", "false", "false"]
        );
    }

    #[test]
    fn says_why_a_driver_cant_be_added() {
        let mut document = document();
        assert_eq!(
            hire_driver(&mut document, "driver.3", "garage.lyon"),
            Err(HireProblem::NotForHire)
        );
        assert_eq!(
            hire_driver(&mut document, "driver.9", "garage.lyon"),
            Err(HireProblem::NotForHire)
        );
        assert_eq!(
            hire_driver(&mut document, "driver.7", "garage.rome"),
            Err(HireProblem::NotAGarage)
        );
        hire_driver(&mut document, "driver.7", "garage.lyon").expect("first");
        hire_driver(&mut document, "driver.8", "garage.lyon").expect("second");
        assert!(hire_targets(&document).is_empty());
        // Nothing changed by the refusals.
        assert_eq!(
            document
                .unit("garage.lyon")
                .expect("garage")
                .items("drivers"),
            ["driver.3", "driver.8", "driver.7"]
        );
    }

    #[test]
    fn adds_a_driver_beside_the_truck_asked_for() {
        let mut document = document();
        // A truck with a driver, and one that isn't in a garage: refused.
        assert_eq!(
            hire_driver_for_truck(&mut document, "driver.7", "truck.a"),
            Err(HireProblem::TruckHasDriver)
        );
        assert_eq!(
            hire_driver_for_truck(&mut document, "driver.7", "truck.none"),
            Err(HireProblem::NotAGarage)
        );
        assert_eq!(
            truck_driver(&document, "truck.a").as_deref(),
            Some("driver.3")
        );
        assert_eq!(truck_driver(&document, "truck.b"), None);

        hire_driver_for_truck(&mut document, "driver.7", "truck.b").expect("hires");
        assert_eq!(
            truck_driver(&document, "truck.b").as_deref(),
            Some("driver.7")
        );
        assert_eq!(
            document.unit("p").expect("player").items("drivers"),
            ["me", "driver.3", "driver.7"]
        );
        assert_eq!(crate::drop_unreachable(&mut document), 0);
    }

    #[test]
    fn adds_a_driver_beside_a_truck_that_isnt_first_in_line() {
        // Two trucks waiting for a driver: the second one asked for gets it, not the first.
        let text = SAVE.replace(" vehicles[1]: null\r\n", " vehicles[1]: truck.c\r\n");
        let mut document = sii::parse_text(&text).expect("parses");
        hire_driver_for_truck(&mut document, "driver.7", "truck.b").expect("hires");
        assert_eq!(
            document
                .unit("garage.lyon")
                .expect("garage")
                .items("drivers"),
            ["driver.3", "null", "driver.7"]
        );
    }

    #[test]
    fn a_list_alongside_that_isnt_known_stops_it() {
        let text = SAVE.replace(
            " driver_quit_warned: 0\r\n",
            " driver_new_thing: 2\r\n driver_new_thing[0]: 0\r\n driver_new_thing[1]: 0\r\n",
        );
        let mut document = sii::parse_text(&text).expect("parses");
        assert_eq!(
            hire_driver(&mut document, "driver.7", "garage.lyon"),
            Err(HireProblem::UnknownShape)
        );
        assert_eq!(
            document.unit("e").expect("economy").items("drivers_offer"),
            ["driver.7"]
        );
    }

    #[test]
    fn fills_the_garages_trucks_first_with_the_best() {
        let mut document = document();
        let plan = fill_plan(&document, None);
        assert_eq!(
            plan,
            [
                ("driver.8".to_string(), "garage.lyon".to_string()),
                ("driver.7".to_string(), "garage.lyon".to_string()),
            ]
        );
        for (driver, garage) in &plan {
            hire_driver(&mut document, driver, garage).expect("hires");
        }
        // The best driver got the truck.
        assert_eq!(
            document
                .unit("garage.lyon")
                .expect("garage")
                .items("drivers"),
            ["driver.3", "driver.7", "driver.8"]
        );
        assert!(fill_plan(&document, None).is_empty());
    }

    #[test]
    fn fills_only_the_garages_asked_for() {
        let document = document();
        let lyon = ["garage.lyon".to_string()];
        assert_eq!(fill_plan(&document, Some(&lyon)).len(), 2);
        // Not the company's, and one that isn't there: nothing to fill.
        let others = ["garage.rome".to_string(), "garage.oslo".to_string()];
        assert!(fill_plan(&document, Some(&others)).is_empty());
    }
}
