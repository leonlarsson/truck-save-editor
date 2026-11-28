//! Makes a save's Wrapped: a PNG of every slide, and a film if asked.
//!
//! `cargo run --release -p wrapped --example wrapped -- <game.sii> <install folder> <out folder>
//! [--game ats] [--name <the save's name>] [--film mp4|webm|gif] [--width 1080] [--fps 30]
//! [--frame <slide> <seconds>] [--accent <r,g,b>]`
//!
//! `--frame 1 4.5` also writes the first slide as it looks 4.5 seconds in (`01-at-4.5.png`): for
//! looking at an animation part-way without making a film.
//!
//! For trying the slides out while developing. Run it on a copy of a save, and keep what it
//! writes out of the repository: the pictures show a real career.
//!
//! The story's words are here in plain English (`English`): the app has its own, in every
//! language, in its `locales/`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gamedata::{GameData, MapPlaceKind};
use save::Game;
use wrapped::{
    Caption, ClassFacts, DriverClass, Film, Label, Names, OffenceKind, Renderer, Roads, Story,
    Words, grouped,
};

const KM_PER_MILE: f64 = 1.609_344;
const LITRES_PER_GALLON: f64 = 3.785_41;

struct Options {
    /// The line at each slide's foot saying what made it (the app writes its own).
    credit: Option<String>,
    save: PathBuf,
    install: PathBuf,
    out: PathBuf,
    game: Game,
    name: String,
    film: Option<Film>,
    /// The story's accent colour, when it isn't the usual one.
    accent: Option<wrapped::Colour>,
    /// A slide (counted from 1) and a moment of it to write as well.
    frame: Option<(usize, f32)>,
    width: u32,
    frames_per_second: u32,
}

fn options() -> Result<Options, String> {
    let usage = "usage: wrapped <game.sii> <install folder> <out folder> [--game ats] [--name <name>] [--credit <text>] [--film mp4|webm|gif] [--width 1080] [--fps 30] [--frame <slide> <seconds>] [--accent <r,g,b>]";
    let mut plain: Vec<String> = Vec::new();
    let mut options = Options {
        credit: None,
        save: PathBuf::new(),
        install: PathBuf::new(),
        out: PathBuf::new(),
        game: Game::Ets2,
        name: "My career".to_string(),
        film: None,
        frame: None,
        accent: None,
        width: 1080,
        frames_per_second: 30,
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or_else(|| usage.to_string());
        match argument.as_str() {
            "--game" => {
                options.game = match value()?.as_str() {
                    "ats" => Game::Ats,
                    "ets2" => Game::Ets2,
                    other => return Err(format!("unknown game {other}")),
                }
            }
            "--name" => options.name = value()?,
            "--credit" => options.credit = Some(value()?),
            "--film" => {
                options.film = Some(match value()?.as_str() {
                    "mp4" => Film::Mp4,
                    "webm" => Film::WebM,
                    "gif" => Film::Gif,
                    other => return Err(format!("unknown kind of film {other}")),
                })
            }
            "--frame" => {
                let slide = value()?.parse().map_err(|_| usage.to_string())?;
                let seconds = value()?.parse().map_err(|_| usage.to_string())?;
                options.frame = Some((slide, seconds));
            }
            "--accent" => {
                // Red, green and blue, 0 to 255: `--accent 61,220,151`.
                let parts: Vec<u8> = value()?
                    .split(',')
                    .filter_map(|part| part.trim().parse().ok())
                    .collect();
                let [red, green, blue] = parts.as_slice() else {
                    return Err(usage.to_string());
                };
                options.accent = Some(wrapped::Colour(*red, *green, *blue));
            }
            "--width" => options.width = value()?.parse().map_err(|_| usage.to_string())?,
            "--fps" => {
                options.frames_per_second = value()?.parse().map_err(|_| usage.to_string())?
            }
            _ => plain.push(argument),
        }
    }
    let [save, install, out] = plain.as_slice() else {
        return Err(usage.to_string());
    };
    options.save = PathBuf::from(save);
    options.install = PathBuf::from(install);
    options.out = PathBuf::from(out);
    Ok(options)
}

/// The game's names for what the save names by token, and where its cities are.
struct GameNames {
    data: GameData,
    /// Each city's middle, in the game's metres.
    places: HashMap<String, [f32; 2]>,
}

impl Names for GameNames {
    fn city(&self, token: &str) -> Option<String> {
        self.data.city_name(token).filter(|name| !name.is_empty())
    }

    fn region(&self, city: &str) -> Option<String> {
        let country = self.data.city_country(city)?;
        self.data
            .country_name(country)
            .filter(|name| !name.is_empty())
    }

    fn cargo(&self, token: &str) -> Option<String> {
        self.data.cargo_name(token).filter(|name| !name.is_empty())
    }

    fn truck(&self, token: &str) -> String {
        self.data
            .model_name(token)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| token.to_string())
    }

    fn place(&self, city: &str) -> Option<[f32; 2]> {
        self.places.get(city).copied()
    }
}

/// The story in English, counted the way the game counts (kilometres and euros, or miles and
/// dollars).
struct English {
    game: Game,
}

impl English {
    fn region_word(&self) -> &'static str {
        if self.game == Game::Ats {
            "states"
        } else {
            "countries"
        }
    }
}

impl Words for English {
    fn number(&self, value: i64) -> String {
        grouped(value, " ")
    }

    fn thousands(&self) -> String {
        " ".to_string()
    }

    fn distance(&self, km: i64) -> String {
        format!(
            "{} {}",
            self.number(self.distance_amount(km)),
            self.distance_unit()
        )
    }

    fn distance_amount(&self, km: i64) -> i64 {
        if self.game.uses_miles() {
            (km as f64 / KM_PER_MILE).round() as i64
        } else {
            km
        }
    }

    fn distance_unit(&self) -> String {
        if self.game.uses_miles() { "mi" } else { "km" }.to_string()
    }

    fn money(&self, amount: i64) -> String {
        format!("{}{}", self.currency(), self.number(amount))
    }

    fn currency(&self) -> String {
        self.game.currency_symbol().to_string()
    }

    fn times(&self, count: i64) -> String {
        format!("{count}×")
    }

    fn label(&self, label: Label) -> String {
        match label {
            Label::Distance => "Distance",
            Label::Trucks => "Your trucks",
            Label::Time => "Time",
            Label::Cargo => "Cargo",
            Label::Borders => "Borders",
            Label::LongestHaul => "Longest haul",
            Label::Fines => "Fines",
            Label::OnTheWay => "On the way",
            Label::Business => "The business",
            Label::DriverClass => "Driver class",
        }
        .to_string()
    }

    fn cover_lead(&self) -> String {
        "Every road so far.".to_string()
    }

    fn cover_home(&self, city: &str) -> String {
        format!("Based in {city}")
    }

    fn distance_before(&self) -> String {
        "You drove".to_string()
    }

    fn distance_after(&self) -> String {
        let unit = if self.game.uses_miles() {
            "miles"
        } else {
            "kilometres"
        };
        format!("{unit} by truck.")
    }

    fn laps(&self, laps: f32) -> String {
        format!("That's {laps:.1} times around the Earth.")
    }

    fn coach(&self, km: i64, passengers: i64) -> String {
        format!(
            "Plus {} by coach, carrying {} passengers.",
            self.distance(km),
            self.number(passengers)
        )
    }

    fn trucks_headline(&self, in_brand: i64, deliveries: i64, brand: &str) -> String {
        format!("{in_brand} of {deliveries} deliveries in a {brand}.")
    }

    fn trucks_owned(&self, owned: i64, used: i64) -> String {
        format!(
            "You own {} trucks. Your deliveries used {used} of them.",
            self.number(owned)
        )
    }

    fn hours_lead(&self) -> String {
        "real hours behind the wheel.".to_string()
    }

    fn game_days_caption(&self, years: i64) -> String {
        format!("in-game days, about {years} years")
    }

    fn workshop_caption(&self) -> String {
        "workshop visits".to_string()
    }

    fn fuel_stops_caption(&self) -> String {
        "fuel stops".to_string()
    }

    fn cargo_headline(&self, cargo: &str, count: i64) -> String {
        format!("{cargo}, {count} times.")
    }

    fn cargo_never_twice(&self) -> String {
        "Never the same load twice.".to_string()
    }

    fn cargo_kinds(&self, kinds: i64) -> String {
        format!("{kinds} different cargoes.")
    }

    fn borders_headline(&self, cities: i64, regions: i64) -> String {
        format!("{cities} cities, {regions} {}.", self.region_word())
    }

    fn borders_lead(&self) -> String {
        "Most deliveries went to:".to_string()
    }

    fn haul_headline(&self, from: &str, to: &str) -> String {
        format!("{from} to {to}")
    }

    fn haul_about(&self, km: i64, cargo: &str, damage: Option<i64>, is_unpaid: bool) -> String {
        let mut about = format!(
            "{} of {}, in one job.",
            self.distance(km),
            cargo.to_lowercase()
        );
        if let Some(damage) = damage {
            about.push_str(&format!(" It arrived {damage}% damaged."));
        }
        if is_unpaid {
            about.push_str(" You were paid nothing.");
        }
        about
    }

    fn fines_lead(&self, offences: i64, km_between: i64) -> String {
        format!(
            "across {} offences. That is one every {}.",
            self.number(offences),
            self.distance(km_between)
        )
    }

    fn offence(&self, kind: OffenceKind) -> String {
        match kind {
            OffenceKind::Collision => "Collisions",
            OffenceKind::NoSleep => "Driving without sleep",
            OffenceKind::WrongWay => "Wrong way",
            OffenceKind::SpeedCamera => "Speed cameras",
            OffenceKind::NoLights => "No headlights",
            OffenceKind::RedLight => "Red lights",
            OffenceKind::Speeding => "Speeding, stopped",
            OffenceKind::AvoidedWeighing => "Skipped weigh stations",
            OffenceKind::IllegalTrailer => "Illegal trailer",
            OffenceKind::AvoidedInspection => "Skipped inspections",
            OffenceKind::IllegalBorderCrossing => "Illegal border crossing",
            OffenceKind::HardShoulder => "Hard shoulder",
            OffenceKind::DamagedVehicle => "Damaged vehicle",
            OffenceKind::Other => "Other offences",
        }
        .to_string()
    }

    fn road_headline(&self, has_ferries: bool) -> String {
        if has_ferries {
            "Fuel, crashes and ferries."
        } else {
            "Fuel and crashes."
        }
        .to_string()
    }

    fn fuel_figure(&self, litres: i64) -> String {
        if self.game.uses_miles() {
            let gallons = (litres as f64 / LITRES_PER_GALLON).round() as i64;
            format!("{} gal", self.number(gallons))
        } else {
            format!("{} L", self.number(litres))
        }
    }

    fn fuel_caption(&self, litres: i64, km: i64) -> String {
        if self.game.uses_miles() {
            let gallons = (litres as f64 / LITRES_PER_GALLON).max(1.0);
            let miles = km as f64 / KM_PER_MILE;
            format!(
                "of diesel, about {:.1} miles to the gallon",
                miles / gallons
            )
        } else {
            let per_100 = litres as f64 / (km.max(1) as f64) * 100.0;
            format!("of diesel, about {per_100:.0} L per 100 km")
        }
    }

    fn collisions_caption(&self) -> String {
        "crashes".to_string()
    }

    fn ferries_caption(&self, routes: i64) -> String {
        format!("ferries and trains, on {routes} routes")
    }

    fn earned(&self, drivers: i64, drivers_revenue: i64) -> String {
        if drivers == 0 {
            return "earned by you.".to_string();
        }
        format!(
            "earned by you. Your {} hired drivers brought in {}{:.1} million.",
            self.number(drivers),
            self.currency(),
            drivers_revenue as f64 / 1e6
        )
    }

    fn best_job_heading(&self) -> String {
        "Best paying job".to_string()
    }

    fn best_job_line(&self, cargo: &str, km: i64, income: i64) -> String {
        format!("{cargo}, {}, {}", self.distance(km), self.money(income))
    }

    fn bank_heading(&self) -> String {
        "In the bank".to_string()
    }

    fn bank_aside(&self, is_beyond_earnings: bool) -> String {
        if is_beyond_earnings {
            "We won't ask."
        } else {
            "After the bills."
        }
        .to_string()
    }

    fn class_lead(&self, class: DriverClass) -> String {
        let article = if class == DriverClass::AmberGambler {
            "an"
        } else {
            "a"
        };
        format!("Which makes you {article}")
    }

    fn class_name(&self, class: DriverClass) -> String {
        match class {
            DriverClass::FreshStart => "Rookie",
            DriverClass::AmberGambler => "Amber Gambler",
            DriverClass::LeadFoot => "Lead Foot",
            DriverClass::ModelCitizen => "Model Citizen",
            DriverClass::LongHauler => "Long Hauler",
            DriverClass::RoadRegular => "Road Regular",
        }
        .to_string()
    }

    fn class_why(&self, class: DriverClass, facts: ClassFacts) -> String {
        let ClassFacts {
            deliveries,
            offences,
            red_lights,
            speeding,
            wrong_way,
        } = facts;
        match class {
            DriverClass::FreshStart => match deliveries {
                0 => "No deliveries on record yet. The road is waiting.".to_string(),
                1 => "1 delivery so far. The road is waiting.".to_string(),
                _ => format!("{deliveries} deliveries so far. The road is waiting."),
            },
            DriverClass::AmberGambler => format!(
                "{red_lights} red lights in {deliveries} deliveries. {speeding} speeding fines. {wrong_way} times the wrong way."
            ),
            DriverClass::LeadFoot => {
                format!("{speeding} speeding fines in {deliveries} deliveries.")
            }
            DriverClass::ModelCitizen => format!("{deliveries} deliveries and not one fine."),
            DriverClass::LongHauler => "You take the jobs that cross the whole map.".to_string(),
            DriverClass::RoadRegular => {
                format!("{deliveries} deliveries, {offences} fines, and still on the road.")
            }
        }
    }

    fn caption(&self, caption: Caption, count: i64) -> String {
        let one = count == 1;
        match caption {
            Caption::Distance => match (self.game.uses_miles(), one) {
                (true, true) => "mile",
                (true, false) => "miles",
                (false, true) => "kilometre",
                (false, false) => "kilometres",
            },
            Caption::Deliveries => {
                if one {
                    "delivery"
                } else {
                    "deliveries"
                }
            }
            Caption::Cities => {
                if one {
                    "city"
                } else {
                    "cities"
                }
            }
            Caption::Regions => match (self.game == Game::Ats, one) {
                (true, true) => "state",
                (true, false) => "states",
                (false, true) => "country",
                (false, false) => "countries",
            },
            Caption::Fines => "in fines",
            Caption::DriverClass => "driver class",
        }
        .to_string()
    }

    fn fines_in_thousands(&self, thousands: i64) -> String {
        format!("{}{}k", self.currency(), self.number(thousands))
    }
}

fn run(options: &Options) -> Result<(), String> {
    let started = std::time::Instant::now();
    let bytes = std::fs::read(&options.save).map_err(|error| error.to_string())?;
    let document = sii::read(&bytes).map_err(|error| error.to_string())?;
    let summary = wrapped::summary(&document);

    let data = GameData::load(options.game, &options.install, "en_us")
        .map_err(|error| error.to_string())?;
    let mut map = gamedata::map_contents(options.game, &options.install);
    // As the app's own map does: without the roads of map DLCs that aren't installed.
    let installed: HashSet<String> = data.cities().map(|(city, _)| city.to_string()).collect();
    gamedata::keep_installed_roads(&mut map, &installed);
    // A city's area can be several boxes: its middle is their average.
    let mut boxes: HashMap<String, Vec<[f32; 2]>> = HashMap::new();
    for place in map
        .places
        .iter()
        .filter(|place| place.kind == MapPlaceKind::CityArea)
    {
        boxes
            .entry(place.city.clone())
            .or_default()
            .push([place.x, place.z]);
    }
    let places: HashMap<String, [f32; 2]> = boxes
        .into_iter()
        .map(|(city, boxes)| {
            let count = boxes.len() as f32;
            let x = boxes.iter().map(|at| at[0]).sum::<f32>() / count;
            let z = boxes.iter().map(|at| at[1]).sum::<f32>() / count;
            (city, [x, z])
        })
        .collect();
    let names = GameNames { data, places };

    let driven: HashSet<u64> = document
        .first_of_kind("economy")
        .map(|economy| {
            economy
                .items("discovered_items")
                .iter()
                .filter_map(|id| id.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default();
    let mut roads = Roads::new(&map.lines, &driven);
    roads.route_trips(&wrapped::journeys(&summary, &names));
    println!(
        "{} deliveries, a map of {} by {} cells, {} driven pieces of road, {} trips, read in {:.1?}",
        summary.deliveries.len(),
        roads.width,
        roads.height,
        roads.driven.len(),
        roads.trips.len(),
        started.elapsed()
    );

    let home = names
        .places
        .get(&summary.home_city)
        .zip(names.city(&summary.home_city))
        .map(|(at, name)| (roads.point(*at), name));
    let words = English { game: options.game };
    let slides = wrapped::slides(
        &summary,
        &roads,
        &names,
        &words,
        options.game.name(),
        &options.name,
        &wrapped::Options {
            credit: options.credit.clone(),
            ..wrapped::Options::default()
        },
    );
    let story = Story {
        slides,
        roads,
        home,
        thousands: words.thousands(),
        colours: wrapped::Colours {
            accent: options.accent.unwrap_or(wrapped::Colours::default().accent),
            ..wrapped::Colours::default()
        },
    };

    std::fs::create_dir_all(&options.out).map_err(|error| error.to_string())?;
    let mut renderer = Renderer::new(options.width);
    let drawing = std::time::Instant::now();
    for index in 0..story.slides.len() {
        let picture = renderer
            .still(&story, index)
            .ok_or("a slide couldn't be drawn")?;
        let path = options.out.join(format!("{:02}.png", index + 1));
        wrapped::write_png(&picture, &path).map_err(|error| error.to_string())?;
    }
    println!(
        "{} slides drawn in {:.1?}",
        story.slides.len(),
        drawing.elapsed()
    );

    if let Some((number, seconds)) = options.frame {
        let picture = renderer
            .frame(&story, number.saturating_sub(1), seconds)
            .ok_or("there is no such slide")?;
        let path = options.out.join(format!("{number:02}-at-{seconds}.png"));
        wrapped::write_png(&picture, &path).map_err(|error| error.to_string())?;
    }

    if let Some(film) = options.film {
        let ffmpeg = wrapped::find_ffmpeg()
            .ok_or("ffmpeg wasn't found (on the PATH, or named by TSE_FFMPEG)")?;
        let path = options.out.join(format!("wrapped.{}", film.extension()));
        let filming = std::time::Instant::now();
        write(&story, options, film, &ffmpeg, &path)?;
        println!("{} written in {:.1?}", path.display(), filming.elapsed());
    }
    Ok(())
}

fn write(
    story: &Story,
    options: &Options,
    film: Film,
    ffmpeg: &Path,
    path: &Path,
) -> Result<(), String> {
    wrapped::write_film(
        story,
        options.width,
        options.frames_per_second,
        film,
        ffmpeg,
        path,
        |_| true,
    )
    .map_err(|error| error.to_string())
}

fn main() {
    let result = options().and_then(|options| run(&options));
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
