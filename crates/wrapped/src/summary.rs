//! A career's numbers, read from a save: how far, how long, what was hauled and where, what it
//! cost in fines, and what it earned. Numbers only: no wording, no formatting.
//!
//! Most of it comes from `save`'s typed readers. What they don't cover yet is read here from the
//! economy unit, by field name:
//!
//! - `total_distances_by_mode[]` and `total_real_times_by_mode[]`: one entry per way of playing,
//!   trucks first and coaches second (on the save this was worked out on, the second matched its
//!   coach career). Distances are kilometres, times are minutes.
//! - `police_offence_log`: `offence_total_counts[]` and `offence_total_fines[]`, one entry per
//!   kind of offence, in the order the game's telemetry SDK lists them (see [`OffenceKind`]).
//! - `ferry_log`: one `ferry_log_entry` per connection used, with its `use_count`.
//! - `bus_job_log`: one `bus_job_log_entry` per coach service driven, with `total_passengers`.
//! - the counters `service_visit_count`, `gas_station_visit_count`, `ai_crash_count` and
//!   `total_fuel_litres`, and `visited_cities[]`.

use std::collections::HashMap;

use save::Delivery;
use sii::{Document, Unit, value};

/// A kind of offence, in the order the game's telemetry SDK lists them (which is the order of
/// the save's totals). Not confirmed in the game; on one real save the average fine per kind
/// matched what each costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OffenceKind {
    Collision,
    NoSleep,
    WrongWay,
    SpeedCamera,
    NoLights,
    RedLight,
    Speeding,
    AvoidedWeighing,
    IllegalTrailer,
    AvoidedInspection,
    IllegalBorderCrossing,
    HardShoulder,
    DamagedVehicle,
    Other,
}

impl OffenceKind {
    const IN_SAVE_ORDER: [OffenceKind; 14] = [
        OffenceKind::Collision,
        OffenceKind::NoSleep,
        OffenceKind::WrongWay,
        OffenceKind::SpeedCamera,
        OffenceKind::NoLights,
        OffenceKind::RedLight,
        OffenceKind::Speeding,
        OffenceKind::AvoidedWeighing,
        OffenceKind::IllegalTrailer,
        OffenceKind::AvoidedInspection,
        OffenceKind::IllegalBorderCrossing,
        OffenceKind::HardShoulder,
        OffenceKind::DamagedVehicle,
        OffenceKind::Other,
    ];
}

/// How often one kind of offence was fined, and what it cost in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offences {
    pub kind: OffenceKind,
    pub count: i64,
    pub fines: i64,
}

/// A name (a truck model, a cargo, a city: as the save names it) with how often it came up and
/// over how many kilometres.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tally {
    pub token: String,
    pub count: i64,
    pub km: i64,
}

/// A career's numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub truck_km: i64,
    pub coach_km: i64,
    pub coach_passengers: i64,
    /// Real minutes spent driving trucks.
    pub truck_minutes: i64,
    pub game_days: i64,
    /// Every delivery with cargo, oldest first.
    pub deliveries: Vec<Delivery>,
    /// Trucks by the kilometres delivered in them, most first.
    pub trucks: Vec<Tally>,
    /// Cargoes by how often they were delivered, most first.
    pub cargoes: Vec<Tally>,
    /// The cities deliveries ended in, most deliveries first.
    pub destinations: Vec<Tally>,
    pub visited_cities: Vec<String>,
    /// Only the kinds that were fined, costliest first.
    pub offences: Vec<Offences>,
    pub fuel_litres: i64,
    pub fuel_stops: i64,
    pub workshop_visits: i64,
    pub traffic_collisions: i64,
    pub ferry_crossings: i64,
    pub ferry_routes: i64,
    /// What the player's own deliveries paid.
    pub delivery_income: i64,
    pub hired_drivers: i64,
    pub hired_drivers_revenue: i64,
    pub money: i64,
    pub home_city: String,
    pub owned_trucks: i64,
}

impl Summary {
    pub fn fines(&self) -> i64 {
        self.offences.iter().map(|offence| offence.fines).sum()
    }

    pub fn offence_count(&self) -> i64 {
        self.offences.iter().map(|offence| offence.count).sum()
    }

    pub fn offences_of(&self, kind: OffenceKind) -> i64 {
        self.offences
            .iter()
            .filter(|offence| offence.kind == kind)
            .map(|offence| offence.count)
            .sum()
    }

    /// The delivery that went furthest.
    pub fn longest_delivery(&self) -> Option<&Delivery> {
        self.deliveries
            .iter()
            .max_by_key(|delivery| delivery.distance_km)
    }

    /// The delivery that paid most.
    pub fn best_paid_delivery(&self) -> Option<&Delivery> {
        self.deliveries
            .iter()
            .max_by_key(|delivery| delivery.income)
    }
}

fn number(unit: &Unit, field: &str) -> i64 {
    unit.single(field).and_then(value::parse_i64).unwrap_or(0)
}

fn number_at(unit: &Unit, field: &str, index: usize) -> i64 {
    unit.items(field)
        .get(index)
        .and_then(|text| value::parse_i64(text))
        .unwrap_or(0)
}

/// Counts deliveries by a name of theirs, most first (by `order`, then by name so the result is
/// the same every time).
fn tally(
    deliveries: &[Delivery],
    name: impl Fn(&Delivery) -> &str,
    order: impl Fn(&Tally) -> i64,
) -> Vec<Tally> {
    let mut by_name: HashMap<&str, Tally> = HashMap::new();
    for delivery in deliveries {
        let token = name(delivery);
        if token.is_empty() {
            continue;
        }
        let entry = by_name.entry(token).or_insert_with(|| Tally {
            token: token.to_string(),
            count: 0,
            km: 0,
        });
        entry.count += 1;
        entry.km += delivery.distance_km;
    }
    let mut tallies: Vec<Tally> = by_name.into_values().collect();
    tallies.sort_by(|a, b| order(b).cmp(&order(a)).then_with(|| a.token.cmp(&b.token)));
    tallies
}

/// Reads a career's numbers from a save.
pub fn summary(document: &Document) -> Summary {
    let Some(economy) = document.first_of_kind("economy") else {
        return Summary::default();
    };
    let linked = |field: &str| economy.single(field).and_then(|id| document.unit(id));

    let deliveries = save::deliveries(document);
    let offences = linked("police_offence_log").map_or_else(Vec::new, |log| {
        let mut offences: Vec<Offences> = OffenceKind::IN_SAVE_ORDER
            .iter()
            .enumerate()
            .map(|(index, kind)| Offences {
                kind: *kind,
                count: number_at(log, "offence_total_counts", index),
                fines: number_at(log, "offence_total_fines", index),
            })
            .filter(|offence| offence.count > 0)
            .collect();
        offences.sort_by_key(|offence| std::cmp::Reverse(offence.fines));
        offences
    });
    let ferries: Vec<i64> = linked("ferry_log").map_or_else(Vec::new, |log| {
        log.items("entries")
            .iter()
            .filter_map(|id| document.unit(id))
            .map(|entry| number(entry, "use_count"))
            .collect()
    });
    let coach_passengers = linked("bus_job_log").map_or(0, |log| {
        log.items("entries")
            .iter()
            .filter_map(|id| document.unit(id))
            .map(|entry| number(entry, "total_passengers"))
            .sum()
    });
    let driver_earnings = save::driver_earnings(document);
    let player = linked("player");

    Summary {
        truck_km: number_at(economy, "total_distances_by_mode", 0)
            .max(number(economy, "total_distance")),
        coach_km: number_at(economy, "total_distances_by_mode", 1),
        coach_passengers,
        truck_minutes: number_at(economy, "total_real_times_by_mode", 0),
        game_days: number(economy, "game_time") / save::DAY_MINUTES,
        trucks: tally(&deliveries, |delivery| &delivery.truck, |tally| tally.km),
        cargoes: tally(&deliveries, |delivery| &delivery.cargo, |tally| tally.count),
        destinations: tally(
            &deliveries,
            |delivery| &delivery.to_city,
            |tally| tally.count,
        ),
        visited_cities: economy.items("visited_cities").to_vec(),
        offences,
        fuel_litres: number(economy, "total_fuel_litres"),
        fuel_stops: number(economy, "gas_station_visit_count"),
        workshop_visits: number(economy, "service_visit_count"),
        traffic_collisions: number(economy, "ai_crash_count"),
        ferry_crossings: ferries.iter().sum(),
        ferry_routes: i64::try_from(ferries.len()).unwrap_or(0),
        delivery_income: deliveries.iter().map(|delivery| delivery.income).sum(),
        hired_drivers: i64::try_from(driver_earnings.len()).unwrap_or(0),
        hired_drivers_revenue: driver_earnings
            .iter()
            .map(|(_, earnings)| earnings.revenue)
            .sum(),
        money: linked("bank").map_or(0, |bank| number(bank, "money_account")),
        home_city: player
            .and_then(|player| player.single("hq_city"))
            .unwrap_or("")
            .to_string(),
        owned_trucks: player.map_or(0, |player| {
            i64::try_from(player.items("trucks").len()).unwrap_or(0)
        }),
        deliveries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // An invented career: two deliveries, one free drive, three kinds of offence.
    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : e {\r\n bank: b\r\n player: p\r\n delivery_log: log\r\n police_offence_log: pol\r\n ferry_log: fl\r\n bus_job_log: bl\r\n game_time: 4320\r\n total_distance: 0\r\n total_distances_by_mode: 3\r\n total_distances_by_mode[0]: 5000\r\n total_distances_by_mode[1]: 300\r\n total_distances_by_mode[2]: 0\r\n total_real_times_by_mode: 3\r\n total_real_times_by_mode[0]: 600\r\n total_real_times_by_mode[1]: 20\r\n total_real_times_by_mode[2]: 0\r\n total_fuel_litres: 1500\r\n gas_station_visit_count: 4\r\n service_visit_count: 2\r\n ai_crash_count: 7\r\n visited_cities: 2\r\n visited_cities[0]: lyon\r\n visited_cities[1]: rome\r\n}\r\n\r\nbank : b {\r\n money_account: 123456\r\n}\r\n\r\nplayer : p {\r\n hq_city: lyon\r\n trucks: 2\r\n trucks[0]: t.1\r\n trucks[1]: t.2\r\n truck_profit_logs: 0\r\n drivers: 0\r\n}\r\n\r\ndelivery_log : log {\r\n entries: 3\r\n entries[0]: d.1\r\n entries[1]: d.2\r\n entries[2]: d.3\r\n}\r\n\r\ndelivery_log_entry : d.1 {\r\n params: 19\r\n params[0]: \"2000\"\r\n params[1]: \"company.volatile.acme.lyon\"\r\n params[2]: \"company.volatile.bolt.rome\"\r\n params[3]: \"cargo.apples\"\r\n params[4]: \"500\"\r\n params[5]: \"9000\"\r\n params[6]: \"800\"\r\n params[7]: \"0.050\"\r\n params[8]: \"1\"\r\n params[9]: \"0\"\r\n params[10]: \"0\"\r\n params[11]: \"1\"\r\n params[12]: \"0\"\r\n params[13]: \"9000\"\r\n params[14]: \"0\"\r\n params[15]: \"1500\"\r\n params[16]: \"vehicle.volvo.fh16\"\r\n params[17]: \"790\"\r\n params[18]: \"compn\"\r\n}\r\n\r\ndelivery_log_entry : d.2 {\r\n params: 19\r\n params[0]: \"2500\"\r\n params[1]: \"\"\r\n params[2]: \"\"\r\n params[3]: \"\"\r\n params[4]: \"50\"\r\n params[5]: \"0\"\r\n params[6]: \"100\"\r\n params[7]: \"0.100\"\r\n params[8]: \"0\"\r\n params[9]: \"0\"\r\n params[10]: \"0\"\r\n params[11]: \"1\"\r\n params[12]: \"0\"\r\n params[13]: \"0\"\r\n params[14]: \"0\"\r\n params[15]: \"0\"\r\n params[16]: \"\"\r\n params[17]: \"0\"\r\n params[18]: \"freerm\"\r\n}\r\n\r\ndelivery_log_entry : d.3 {\r\n params: 19\r\n params[0]: \"3900\"\r\n params[1]: \"company.volatile.bolt.rome\"\r\n params[2]: \"company.volatile.acme.lyon\"\r\n params[3]: \"cargo.apples\"\r\n params[4]: \"300\"\r\n params[5]: \"4000\"\r\n params[6]: \"200\"\r\n params[7]: \"0.000\"\r\n params[8]: \"1\"\r\n params[9]: \"0\"\r\n params[10]: \"0\"\r\n params[11]: \"1\"\r\n params[12]: \"0\"\r\n params[13]: \"4000\"\r\n params[14]: \"0\"\r\n params[15]: \"3500\"\r\n params[16]: \"vehicle.daf.xf\"\r\n params[17]: \"790\"\r\n params[18]: \"quick\"\r\n}\r\n\r\npolice_offence_log : pol {\r\n offence_total_counts: 14\r\n offence_total_counts[0]: 3\r\n offence_total_counts[1]: 0\r\n offence_total_counts[2]: 0\r\n offence_total_counts[3]: 2\r\n offence_total_counts[4]: 0\r\n offence_total_counts[5]: 9\r\n offence_total_counts[6]: 0\r\n offence_total_counts[7]: 0\r\n offence_total_counts[8]: 0\r\n offence_total_counts[9]: 0\r\n offence_total_counts[10]: 0\r\n offence_total_counts[11]: 0\r\n offence_total_counts[12]: 0\r\n offence_total_counts[13]: 0\r\n offence_total_fines: 14\r\n offence_total_fines[0]: 900\r\n offence_total_fines[1]: 0\r\n offence_total_fines[2]: 0\r\n offence_total_fines[3]: 2400\r\n offence_total_fines[4]: 0\r\n offence_total_fines[5]: 1800\r\n offence_total_fines[6]: 0\r\n offence_total_fines[7]: 0\r\n offence_total_fines[8]: 0\r\n offence_total_fines[9]: 0\r\n offence_total_fines[10]: 0\r\n offence_total_fines[11]: 0\r\n offence_total_fines[12]: 0\r\n offence_total_fines[13]: 0\r\n}\r\n\r\nferry_log : fl {\r\n entries: 2\r\n entries[0]: f.1\r\n entries[1]: f.2\r\n}\r\n\r\nferry_log_entry : f.1 {\r\n ferry: dover\r\n connection: calais\r\n use_count: 3\r\n}\r\n\r\nferry_log_entry : f.2 {\r\n ferry: calais\r\n connection: dover\r\n use_count: 2\r\n}\r\n\r\nbus_job_log : bl {\r\n entries: 1\r\n entries[0]: bj.1\r\n}\r\n\r\nbus_job_log_entry : bj.1 {\r\n total_passengers: 41\r\n}\r\n\r\n}\r\n";

    #[test]
    fn reads_a_career() {
        let document = sii::parse_text(SAVE).expect("parses");
        let summary = summary(&document);
        assert_eq!((summary.truck_km, summary.coach_km), (5000, 300));
        assert_eq!(summary.coach_passengers, 41);
        assert_eq!((summary.truck_minutes, summary.game_days), (600, 3));
        assert_eq!(summary.deliveries.len(), 2);
        assert_eq!(summary.delivery_income, 13000);
        assert_eq!((summary.ferry_crossings, summary.ferry_routes), (5, 2));
        assert_eq!((summary.money, summary.owned_trucks), (123456, 2));
        assert_eq!(summary.home_city, "lyon");
        assert_eq!(summary.visited_cities, ["lyon", "rome"]);
    }

    #[test]
    fn orders_what_it_counts() {
        let document = sii::parse_text(SAVE).expect("parses");
        let summary = summary(&document);
        // Trucks by kilometres, cargo by count.
        assert_eq!(summary.trucks[0].token, "volvo.fh16");
        assert_eq!(
            (summary.cargoes[0].token.as_str(), summary.cargoes[0].count),
            ("apples", 2)
        );
        // Offences: only the fined kinds, costliest first.
        let kinds: Vec<OffenceKind> = summary.offences.iter().map(|o| o.kind).collect();
        assert_eq!(
            kinds,
            [
                OffenceKind::SpeedCamera,
                OffenceKind::RedLight,
                OffenceKind::Collision
            ]
        );
        assert_eq!((summary.fines(), summary.offence_count()), (5100, 14));
        assert_eq!(summary.offences_of(OffenceKind::RedLight), 9);
        let longest = summary.longest_delivery().expect("has deliveries");
        assert_eq!(
            (longest.from_city.as_str(), longest.distance_km),
            ("lyon", 800)
        );
    }

    #[test]
    fn an_empty_save_is_all_zeroes() {
        let document = sii::parse_text("SiiNunit\r\n{\r\n}\r\n").expect("parses");
        assert_eq!(summary(&document), Summary::default());
    }
}
