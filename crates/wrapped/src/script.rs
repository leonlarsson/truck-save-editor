//! The story's script: which slides a career gets, in what order, and what goes on each.
//!
//! The script decides structure only. Every name comes from a [`Names`] (the game's own, for
//! what the save names by token) and every sentence and formatted number from a [`Words`] (the
//! app's text in the player's language; an example's plain English). A slide is left out when
//! the save has nothing to say on it, so a career of one delivery still gets a story.

use std::collections::{HashMap, HashSet};

use crate::roads::Roads;
use crate::story::{
    Block, MapView, Slide, SlideKind, StackRow, Theme, Tile, fitting_size, fitting_title_size,
};
use crate::summary::{OffenceKind, Summary};

const EARTH_KM: f64 = 40_075.0;
/// How long a slide stays up, and the cover (long enough for its replay to finish and be
/// looked at).
const SLIDE_SECONDS: f32 = 7.0;
const COVER_SECONDS: f32 = 18.5;

/// The game's names for what a save names by token, and where its cities are.
pub trait Names {
    /// A city's name. `None` for a city the game doesn't know (a mod's, another map's).
    fn city(&self, token: &str) -> Option<String>;
    /// The name of the country (or state) a city is in.
    fn region(&self, city: &str) -> Option<String>;
    fn cargo(&self, token: &str) -> Option<String>;
    /// A truck model's name, or its token when the game has none.
    fn truck(&self, token: &str) -> String;
    /// A city's middle on the map, in the game's metres (east, south).
    fn place(&self, city: &str) -> Option<[f32; 2]>;
}

/// The small line at the top of a slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Distance,
    Trucks,
    Time,
    Cargo,
    Borders,
    LongestHaul,
    Fines,
    OnTheWay,
    Business,
    DriverClass,
}

/// What the numbers say about how someone drives. A first draft: see [`driver_class`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverClass {
    /// Too few deliveries to say anything about how they drive.
    FreshStart,
    /// Runs red lights.
    AmberGambler,
    /// Speeds.
    LeadFoot,
    /// Never fined.
    ModelCitizen,
    /// Takes the jobs that cross the map.
    LongHauler,
    RoadRegular,
}

/// The numbers a driver class is explained with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassFacts {
    pub deliveries: i64,
    pub offences: i64,
    pub red_lights: i64,
    /// Speed cameras and being stopped for speeding, together.
    pub speeding: i64,
    pub wrong_way: i64,
}

/// What a tile of the closing card counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caption {
    Distance,
    Deliveries,
    Cities,
    Regions,
    Fines,
    DriverClass,
}

/// Every sentence of the story, and numbers the way the player reads them. One method per
/// sentence, so each language orders its words (and picks its plurals) as it needs to.
pub trait Words {
    /// A whole number with its thousands apart.
    fn number(&self, value: i64) -> String;
    /// What goes between a figure's thousands as it counts up.
    fn thousands(&self) -> String;
    /// A distance in the game's unit, with the unit: "3 512 km".
    fn distance(&self, km: i64) -> String;
    /// A distance's number alone, in the game's unit.
    fn distance_amount(&self, km: i64) -> i64;
    /// The game's unit for distances, short: "km".
    fn distance_unit(&self) -> String;
    /// An amount of money with the game's currency: "€120 313".
    fn money(&self, amount: i64) -> String;
    /// The currency's sign, set before a figure.
    fn currency(&self) -> String;
    /// How many times, short: "9×".
    fn times(&self, count: i64) -> String;

    fn label(&self, label: Label) -> String;
    fn cover_lead(&self) -> String;
    fn cover_home(&self, city: &str) -> String;

    /// The line above the distance ("You drove") and the one below it ("kilometres by truck.").
    fn distance_before(&self) -> String;
    fn distance_after(&self) -> String;
    fn laps(&self, laps: f32) -> String;
    fn coach(&self, km: i64, passengers: i64) -> String;

    fn trucks_headline(&self, in_brand: i64, deliveries: i64, brand: &str) -> String;
    fn trucks_owned(&self, owned: i64, used: i64) -> String;

    fn hours_lead(&self) -> String;
    fn game_days_caption(&self, years: i64) -> String;
    fn workshop_caption(&self) -> String;
    fn fuel_stops_caption(&self) -> String;

    fn cargo_headline(&self, cargo: &str, count: i64) -> String;
    /// The headline when no cargo was hauled twice.
    fn cargo_never_twice(&self) -> String;
    fn cargo_kinds(&self, kinds: i64) -> String;

    fn borders_headline(&self, cities: i64, regions: i64) -> String;
    fn borders_lead(&self) -> String;

    fn haul_headline(&self, from: &str, to: &str) -> String;
    /// About the longest delivery: how far, with what, and (when they're worth saying) how
    /// damaged it arrived, in percent, and that it paid nothing.
    fn haul_about(&self, km: i64, cargo: &str, damage: Option<i64>, is_unpaid: bool) -> String;

    fn fines_lead(&self, offences: i64, km_between: i64) -> String;
    fn offence(&self, kind: OffenceKind) -> String;

    /// The headline over what the driving took: fuel and crashes, and ferries when there were
    /// any.
    fn road_headline(&self, has_ferries: bool) -> String;
    /// The fuel burned, as a figure with its unit ("35 656 L").
    fn fuel_figure(&self, litres: i64) -> String;
    /// What the fuel is and how thirsty the driving was.
    fn fuel_caption(&self, litres: i64, km: i64) -> String;
    fn collisions_caption(&self) -> String;
    fn ferries_caption(&self, routes: i64) -> String;

    /// The line under the player's own income, with the hired drivers' if there are any.
    fn earned(&self, drivers: i64, drivers_revenue: i64) -> String;
    fn best_job_heading(&self) -> String;
    fn best_job_line(&self, cargo: &str, km: i64, income: i64) -> String;
    fn bank_heading(&self) -> String;
    /// A word on the bank balance: one for a balance the career could have earned, another for
    /// one it couldn't have.
    fn bank_aside(&self, is_beyond_earnings: bool) -> String;

    /// The line above the class's name ("The numbers say you are an").
    fn class_lead(&self, class: DriverClass) -> String;
    fn class_name(&self, class: DriverClass) -> String;
    fn class_why(&self, class: DriverClass, facts: ClassFacts) -> String;

    /// What a tile counts, worded for its count ("1 delivery", "217 deliveries").
    fn caption(&self, caption: Caption, count: i64) -> String;
    /// Fines in thousands, for the card: "€453k".
    fn fines_in_thousands(&self, thousands: i64) -> String;
}

/// Fewer deliveries than this say nothing yet about how someone drives: a career of one
/// delivery has no habits.
const DELIVERIES_FOR_A_CLASS: i64 = 5;

/// What kind of driver the numbers describe. The rules are a first draft, in order: the first
/// that holds names the class.
pub fn driver_class(summary: &Summary) -> DriverClass {
    let facts = class_facts(summary);
    let longest = summary
        .longest_delivery()
        .map_or(0, |delivery| delivery.distance_km);
    if facts.deliveries < DELIVERIES_FOR_A_CLASS {
        DriverClass::FreshStart
    } else if facts.red_lights >= 10 && facts.red_lights * 2 >= facts.deliveries {
        DriverClass::AmberGambler
    } else if facts.speeding >= 10 && facts.speeding * 3 >= facts.deliveries {
        DriverClass::LeadFoot
    } else if facts.offences == 0 {
        DriverClass::ModelCitizen
    } else if longest >= 1500 {
        DriverClass::LongHauler
    } else {
        DriverClass::RoadRegular
    }
}

pub fn class_facts(summary: &Summary) -> ClassFacts {
    ClassFacts {
        deliveries: count(summary.deliveries.len()),
        offences: summary.offence_count(),
        red_lights: summary.offences_of(OffenceKind::RedLight),
        speeding: summary.offences_of(OffenceKind::SpeedCamera)
            + summary.offences_of(OffenceKind::Speeding),
        wrong_way: summary.offences_of(OffenceKind::WrongWay),
    }
}

/// A count as the number the words take. (A count never comes near the limit of either type.)
fn count(length: usize) -> i64 {
    i64::try_from(length).unwrap_or(i64::MAX)
}

fn slide(kind: SlideKind, theme: Theme, label: String, blocks: Vec<Block>) -> Slide {
    Slide {
        kind,
        theme,
        label,
        label_right: None,
        foot_left: None,
        foot_right: None,
        blocks,
        seconds: SLIDE_SECONDS,
    }
}

/// A figure that counts up, as large as fits (the size is found for the number it ends on).
fn figure(words: &dyn Words, before: &str, value: i64, largest: f32, is_marked: bool) -> Block {
    let text = format!("{before}{}", words.number(value));
    Block::Figure {
        before: before.to_string(),
        value,
        after: String::new(),
        size: fitting_size(&text, largest),
        is_marked,
    }
}

/// Each delivery as a journey between two places on the map (in the game's metres), where both
/// are known: what [`Roads::route_trips`] takes.
pub fn journeys(summary: &Summary, names: &dyn Names) -> Vec<([f32; 2], [f32; 2])> {
    summary
        .deliveries
        .iter()
        .filter_map(|delivery| {
            Some((
                names.place(&delivery.from_city)?,
                names.place(&delivery.to_city)?,
            ))
        })
        .collect()
}

/// What a story leaves out or adds, as its owner chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// Whether the business slide says what's in the bank.
    pub shows_bank: bool,
    /// A line for every slide's foot (what made the picture), in the story's language.
    pub credit: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            shows_bank: true,
            credit: None,
        }
    }
}

/// Writes the story of a career: its slides, in order. `game` and `save` are the game's and the
/// save's names, shown on the cover and the closing card.
pub fn slides(
    summary: &Summary,
    roads: &Roads,
    names: &dyn Names,
    words: &dyn Words,
    game: &str,
    save: &str,
    options: &Options,
) -> Vec<Slide> {
    let deliveries = count(summary.deliveries.len());
    let cities: Vec<&String> = summary
        .visited_cities
        .iter()
        .filter(|city| names.city(city).is_some())
        .collect();
    let regions: HashSet<String> = cities
        .iter()
        .filter_map(|city| names.region(city))
        .collect();
    let class = driver_class(summary);
    let mut slides = Vec::new();

    // The cover: the game, the save's name, and the career replayed on the map.
    let one_line_size = fitting_size(save, 32.0);
    let mut cover = vec![
        Block::Map {
            view: MapView::Replay,
            height: 92.0,
        },
        Block::Push,
        Block::Title {
            text: save.to_string(),
            // On one line where that leaves it readable; a longer name goes on two, smaller
            // (the renderer wraps it, and cuts what still doesn't fit).
            size: if one_line_size >= 12.0 {
                one_line_size
            } else {
                13.0
            },
            is_marked: true,
        },
        Block::Lead(words.cover_lead()),
    ];
    if let Some(home) = names.city(&summary.home_city) {
        cover.push(Block::Small(words.cover_home(&home)));
    }
    let mut cover = slide(SlideKind::Cover, Theme::Black, game.to_string(), cover);
    cover.seconds = COVER_SECONDS;
    slides.push(cover);

    if summary.truck_km > 0 {
        let laps = (summary.truck_km as f64 / EARTH_KM) as f32;
        let mut blocks = vec![
            Block::Lead(words.distance_before()),
            figure(
                words,
                "",
                words.distance_amount(summary.truck_km),
                25.0,
                false,
            ),
            Block::Lead(words.distance_after()),
            Block::Laps(laps),
            Block::Lead(words.laps(laps)),
        ];
        if summary.coach_km > 0 {
            blocks.push(Block::Note(
                words.coach(summary.coach_km, summary.coach_passengers),
            ));
        }
        slides.push(slide(
            SlideKind::Distance,
            Theme::Amber,
            words.label(Label::Distance),
            blocks,
        ));
    }

    if let Some(most) = summary.trucks.first() {
        // The make is the first word of a model's name.
        let brand = names
            .truck(&most.token)
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        let in_brand: i64 = summary
            .trucks
            .iter()
            .filter(|truck| names.truck(&truck.token).starts_with(&brand))
            .map(|truck| truck.count)
            .sum();
        let rows = summary
            .trucks
            .iter()
            .take(5)
            .map(|truck| StackRow {
                name: names.truck(&truck.token),
                amount: words.distance(truck.km),
                weight: truck.km as f32,
            })
            .collect();
        slides.push(slide(
            SlideKind::Trucks,
            Theme::White,
            words.label(Label::Trucks),
            vec![
                Block::Headline(words.trucks_headline(in_brand, deliveries, &brand)),
                Block::Stack(rows),
                Block::Small(words.trucks_owned(summary.owned_trucks, count(summary.trucks.len()))),
            ],
        ));
    }

    if summary.truck_minutes > 0 {
        let years = (summary.game_days as f64 / 365.0).round() as i64;
        slides.push(slide(
            SlideKind::Time,
            Theme::Black,
            words.label(Label::Time),
            vec![
                figure(words, "", summary.truck_minutes / 60, 38.0, true),
                Block::Lead(words.hours_lead()),
                Block::Push,
                Block::Facts(vec![
                    (
                        words.number(summary.game_days),
                        words.game_days_caption(years),
                    ),
                    (
                        words.number(summary.workshop_visits),
                        words.workshop_caption(),
                    ),
                    (words.number(summary.fuel_stops), words.fuel_stops_caption()),
                ]),
            ],
        ));
    }

    // Several of the save's cargoes can share one name (the same goods on another trailer):
    // they count as one. Cargo the game has no name for (a mod's) is left out.
    let mut by_name: HashMap<String, i64> = HashMap::new();
    for cargo in &summary.cargoes {
        if let Some(name) = names.cargo(&cargo.token) {
            *by_name.entry(name).or_default() += cargo.count;
        }
    }
    let mut cargoes: Vec<(String, i64)> = by_name.into_iter().collect();
    cargoes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if let Some((top, times)) = cargoes.first() {
        let headline = if *times > 1 {
            words.cargo_headline(top, *times)
        } else {
            words.cargo_never_twice()
        };
        let rows = cargoes
            .iter()
            .take(6)
            .map(|(cargo, times)| StackRow {
                name: cargo.clone(),
                amount: words.times(*times),
                weight: *times as f32,
            })
            .collect();
        slides.push(slide(
            SlideKind::Cargo,
            Theme::White,
            words.label(Label::Cargo),
            vec![
                Block::Headline(headline),
                Block::Stack(rows),
                Block::Small(words.cargo_kinds(count(cargoes.len()))),
            ],
        ));
    }

    if !cities.is_empty() {
        let mut by_region: HashMap<String, i64> = HashMap::new();
        for destination in &summary.destinations {
            if let Some(region) = names.region(&destination.token) {
                *by_region.entry(region).or_default() += destination.count;
            }
        }
        let mut ranking: Vec<(String, i64)> = by_region.into_iter().collect();
        ranking.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut blocks = vec![Block::Headline(
            words.borders_headline(count(cities.len()), count(regions.len())),
        )];
        if !ranking.is_empty() {
            blocks.push(Block::Small(words.borders_lead()));
            blocks.push(Block::Push);
            blocks.push(Block::Ranking(
                ranking
                    .into_iter()
                    .take(6)
                    .map(|(region, times)| (region, words.number(times)))
                    .collect(),
            ));
        }
        slides.push(slide(
            SlideKind::Borders,
            Theme::Amber,
            words.label(Label::Borders),
            blocks,
        ));
    }

    if let Some(longest) = summary.longest_delivery()
        && let (Some(from), Some(to)) =
            (names.city(&longest.from_city), names.city(&longest.to_city))
    {
        let mut blocks = Vec::new();
        if let (Some(start), Some(end)) = (
            names.place(&longest.from_city),
            names.place(&longest.to_city),
        ) {
            blocks.push(Block::Map {
                view: MapView::Journey {
                    from: roads.point(start),
                    from_name: from.clone(),
                    to: roads.point(end),
                    to_name: to.clone(),
                },
                height: 92.0,
            });
        }
        let cargo = names.cargo(&longest.cargo).unwrap_or_default();
        // Damage is worth a word from half the cargo up.
        let damage =
            (longest.cargo_damage >= 0.5).then(|| (longest.cargo_damage * 100.0).round() as i64);
        blocks.push(Block::Push);
        blocks.push(Block::Headline(words.haul_headline(&from, &to)));
        blocks.push(Block::Small(words.haul_about(
            longest.distance_km,
            &cargo,
            damage,
            longest.income == 0,
        )));
        slides.push(slide(
            SlideKind::LongestHaul,
            Theme::Black,
            words.label(Label::LongestHaul),
            blocks,
        ));
    }

    if summary.offence_count() > 0 {
        let rows = summary
            .offences
            .iter()
            .take(5)
            .map(|offence| {
                [
                    words.times(offence.count),
                    words.offence(offence.kind),
                    words.money(offence.fines),
                ]
            })
            .collect();
        slides.push(slide(
            SlideKind::Fines,
            Theme::Red,
            words.label(Label::Fines),
            vec![
                figure(words, &words.currency(), summary.fines(), 23.0, false),
                Block::Lead(words.fines_lead(
                    summary.offence_count(),
                    summary.truck_km / summary.offence_count().max(1),
                )),
                Block::Push,
                Block::Table(rows),
            ],
        ));
    }

    if summary.fuel_litres > 0 {
        let mut facts = vec![
            (
                words.fuel_figure(summary.fuel_litres),
                words.fuel_caption(summary.fuel_litres, summary.truck_km),
            ),
            (
                words.number(summary.traffic_collisions),
                words.collisions_caption(),
            ),
        ];
        if summary.ferry_crossings > 0 {
            facts.push((
                words.number(summary.ferry_crossings),
                words.ferries_caption(summary.ferry_routes),
            ));
        }
        slides.push(slide(
            SlideKind::OnTheWay,
            Theme::White,
            words.label(Label::OnTheWay),
            vec![
                Block::Headline(words.road_headline(summary.ferry_crossings > 0)),
                Block::Push,
                Block::Facts(facts),
            ],
        ));
    }

    if summary.delivery_income > 0 {
        let mut pairs = Vec::new();
        if let Some(best) = summary.best_paid_delivery()
            && let (Some(from), Some(to)) = (names.city(&best.from_city), names.city(&best.to_city))
        {
            pairs.push([
                words.best_job_heading(),
                words.haul_headline(&from, &to),
                words.best_job_line(
                    &names.cargo(&best.cargo).unwrap_or_default(),
                    best.distance_km,
                    best.income,
                ),
            ]);
        }
        // A fortune, and more than twice what the deliveries and the drivers ever earned:
        // someone has a save editor. (A new career's starting money is more than it has earned
        // too, and is no fortune.)
        let earned = summary.delivery_income + summary.hired_drivers_revenue;
        if options.shows_bank {
            pairs.push([
                words.bank_heading(),
                words.money(summary.money),
                words.bank_aside(summary.money >= 1_000_000 && summary.money > earned * 2),
            ]);
        }
        slides.push(slide(
            SlideKind::Business,
            Theme::Black,
            words.label(Label::Business),
            vec![
                figure(
                    words,
                    &words.currency(),
                    summary.delivery_income,
                    16.5,
                    true,
                ),
                Block::Lead(words.earned(summary.hired_drivers, summary.hired_drivers_revenue)),
                Block::Push,
                Block::Pairs(pairs),
            ],
        ));
    }

    let class_name = words.class_name(class);
    slides.push(slide(
        SlideKind::DriverClass,
        Theme::Amber,
        words.label(Label::DriverClass),
        vec![
            Block::Lead(words.class_lead(class)),
            Block::Title {
                size: fitting_title_size(&class_name, 24.0),
                text: class_name.clone(),
                is_marked: false,
            },
            // The lights belong to the one class named after them.
            if class == DriverClass::AmberGambler {
                Block::Lights
            } else {
                Block::Push
            },
            Block::Note(words.class_why(class, class_facts(summary))),
        ],
    ));

    // The card: the whole career on one picture.
    let fines = summary.fines();
    let fines_short = if fines >= 10_000 {
        words.fines_in_thousands((fines as f64 / 1000.0).round() as i64)
    } else {
        words.money(fines)
    };
    let tile = |figure: String, caption: Caption, count: i64| Tile {
        figure,
        caption: words.caption(caption, count),
        is_name: caption == Caption::DriverClass,
    };
    let distance = words.distance_amount(summary.truck_km);
    let (city_count, region_count) = (count(cities.len()), count(regions.len()));
    let card = slide(
        SlideKind::Card,
        Theme::Black,
        game.to_string(),
        vec![
            Block::Map {
                view: MapView::Whole,
                height: 86.0,
            },
            Block::Push,
            Block::Tiles(vec![
                tile(words.number(distance), Caption::Distance, distance),
                tile(words.number(deliveries), Caption::Deliveries, deliveries),
                tile(words.number(city_count), Caption::Cities, city_count),
                tile(words.number(region_count), Caption::Regions, region_count),
                tile(fines_short, Caption::Fines, fines),
                tile(class_name, Caption::DriverClass, 1),
            ]),
        ],
    );
    slides.push(card);
    // Every slide says at its foot whose story it is and what made it. Not the cover, of whose
    // story: that's its title.
    for slide in &mut slides {
        if slide.kind != SlideKind::Cover {
            slide.foot_left = Some(save.to_string());
        }
        slide.foot_right = options.credit.clone();
    }
    slides
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::summary::Offences;

    fn summary_with(deliveries: usize, offences: &[(OffenceKind, i64)]) -> Summary {
        let delivery = save::Delivery {
            day: 1,
            from_company: "acme".to_string(),
            from_city: "lyon".to_string(),
            to_company: "bolt".to_string(),
            to_city: "rome".to_string(),
            cargo: "apples".to_string(),
            xp: 100,
            income: 5000,
            distance_km: 700,
            minutes: 600,
            cargo_damage: 0.0,
            truck: "volvo.fh16".to_string(),
            kind: save::DeliveryKind::FreightMarket,
        };
        Summary {
            deliveries: vec![delivery; deliveries],
            offences: offences
                .iter()
                .map(|(kind, count)| Offences {
                    kind: *kind,
                    count: *count,
                    fines: count * 100,
                })
                .collect(),
            ..Summary::default()
        }
    }

    #[test]
    fn names_a_class_from_the_numbers() {
        assert_eq!(driver_class(&summary_with(0, &[])), DriverClass::FreshStart);
        // One delivery, even with fines, is no habit yet.
        assert_eq!(
            driver_class(&summary_with(1, &[(OffenceKind::Collision, 3)])),
            DriverClass::FreshStart
        );
        assert_eq!(
            driver_class(&summary_with(20, &[])),
            DriverClass::ModelCitizen
        );
        assert_eq!(
            driver_class(&summary_with(20, &[(OffenceKind::RedLight, 12)])),
            DriverClass::AmberGambler
        );
        assert_eq!(
            driver_class(&summary_with(
                30,
                &[(OffenceKind::SpeedCamera, 6), (OffenceKind::Speeding, 5)]
            )),
            DriverClass::LeadFoot
        );
        assert_eq!(
            driver_class(&summary_with(30, &[(OffenceKind::NoLights, 2)])),
            DriverClass::RoadRegular
        );
    }

    #[test]
    fn a_few_red_lights_arent_a_habit() {
        // Under ten, or under half the deliveries, it's something else.
        assert_ne!(
            driver_class(&summary_with(4, &[(OffenceKind::RedLight, 4)])),
            DriverClass::AmberGambler
        );
        assert_ne!(
            driver_class(&summary_with(100, &[(OffenceKind::RedLight, 12)])),
            DriverClass::AmberGambler
        );
    }

    #[test]
    fn counts_both_kinds_of_speeding_together() {
        let summary = summary_with(
            9,
            &[(OffenceKind::SpeedCamera, 3), (OffenceKind::Speeding, 4)],
        );
        let facts = class_facts(&summary);
        assert_eq!(
            (facts.deliveries, facts.speeding, facts.offences),
            (9, 7, 7)
        );
    }
}
