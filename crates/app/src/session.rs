//! The open save: what was loaded, what's been changed, and what saving would write.
//!
//! One `Entity<Session>` holds it; the pages read from it and change it through its methods, and
//! the header counts its changes. Nothing is written to disk here: `prepared` builds the slot as
//! it would be saved, and the workspace hands that to `save::save` in the background.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use gpui_kit::{App, Context, SharedString};
use save::{Career, Driver, Game, Garage, LoadedSlot, Place, Profile, Slot, Vehicle, VehicleKind};

use crate::format::thousands;
use crate::game_data;
use crate::i18n::t;
use crate::labels::{adr_summary, coach_skill_name, skill_name};

pub struct Session {
    game: Game,
    profile: Profile,
    slot: Slot,
    loaded: LoadedSlot,
    /// The career as it is on disk.
    saved_career: Career,
    /// The vehicles (trucks and coaches) as they are on disk.
    saved_vehicles: Vec<Vehicle>,
    /// The garages as they are on disk.
    saved_garages: Vec<Garage>,
    /// The hired drivers as they are on disk.
    saved_drivers: Vec<Driver>,
    /// The game's cities the save may have (its map DLCs'; on the map once that's read), for the
    /// towns without a garage: see `save::cities_including`. Set by the workspace.
    game_cities: Vec<String>,
    /// The game's viewpoints the save may have (its map DLCs'), by their cutscene's map item id:
    /// what Visit every viewpoint covers. Set by the workspace.
    game_viewpoints: Vec<u64>,
    /// The photo trophies captured in this profile (its album; read only).
    captured_landmarks: BTreeSet<String>,
    /// The profile's `profile.sii`, as on disk. Held only to write it back with a new company
    /// name; it also holds the World of Trucks login, which nothing here reads or shows.
    profile_file: Option<sii::Document>,
    /// Every change not saved yet.
    pending: Pending,
    /// What `pending` was before each change, latest last: Undo goes back through these.
    undo: Vec<Pending>,
    /// What Undo went back from, latest last: Redo goes forward again. A new change clears it.
    redo: Vec<Pending>,
    is_saving: bool,
    /// The save as it would be written (the loaded save with every change), built when first
    /// asked for after a change. Every page reads from it, so they all agree: a repair shows in
    /// All data, an All data edit shows in Fleet. A `RefCell` because building it is a cache
    /// fill, not a change, and reading the session only gives `&self`.
    preview: std::cell::RefCell<Option<Preview>>,
}

/// The files of a save that All data's Text shows: the slot's two, and the profile's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SaveFile {
    /// `game.sii`: the save itself.
    Game,
    /// `info.sii`: the summary the game's list of saves shows (money, level, DLCs).
    Info,
    /// `profile.sii`: the profile's (company and profile name, face, mods), for every save in
    /// it. Never with its World of Trucks login (`save::without_login`).
    Profile,
}

impl SaveFile {
    /// The file's name, as the game names it.
    pub fn name(self) -> &'static str {
        match self {
            SaveFile::Game => "game.sii",
            SaveFile::Info => "info.sii",
            SaveFile::Profile => "profile.sii",
        }
    }
}

/// A value edited as text (All data's Text, or a file imported) that All data's own edits can't
/// hold: a list made longer or shorter, or a value in `info.sii` or `profile.sii`.
#[derive(Clone, Debug, PartialEq)]
enum FileEdit {
    /// A value, or one item of a list (the path's index).
    Value(String),
    /// A whole list (the path has no index).
    Items(Vec<String>),
}

impl FileEdit {
    fn apply(&self, path: &FieldPath, document: &mut sii::Document) {
        match self {
            FileEdit::Value(text) => path.apply(document, text),
            FileEdit::Items(items) => {
                if let Some(mut unit) = document.unit_mut(&path.unit) {
                    unit.set(&path.field, sii::Value::Array(items.clone()));
                }
            }
        }
    }
}

/// The slot as it would be written: its `game.sii`, and its `info.sii` when it has one.
#[derive(Clone)]
struct Preview {
    game: Arc<sii::Document>,
    info: Option<Arc<sii::Document>>,
}

/// Everything changed since the save was loaded (or last saved). Undo and Redo swap whole copies
/// of it: it's small (a career and a few lists of ids), so copies are cheap, and an undo can never
/// get out of step with what it undoes.
/// What happens to the map's discovered roads.
#[derive(Clone, Debug, PartialEq)]
enum RoadsChange {
    /// Every road driven is forgotten.
    Forget,
    /// Every road and junction on the map is driven (their ids, read from the game's map; shared,
    /// since every undo step keeps a copy of the pending changes).
    DiscoverAll(Arc<Vec<u64>>),
}

#[derive(Clone, Debug, PartialEq)]
struct Pending {
    career: Career,
    /// Vehicles to repair when saving, by id.
    repaired: HashSet<String>,
    /// Trucks and coaches to fill up when saving, by id.
    refueled: HashSet<String>,
    /// Garages to buy or upgrade to large when saving, by id.
    upgraded_garages: HashSet<String>,
    /// Drivers to max out when saving, by id.
    maxed_drivers: HashSet<String>,
    /// Whether to mark every city as visited when saving.
    visit_all_cities: bool,
    /// Cities to mark as visited one by one (a city's panel), by token.
    visited_cities: BTreeSet<String>,
    /// Cities to mark as never visited (a city's panel), by token; applied after the visits.
    unvisited_cities: BTreeSet<String>,
    /// Values changed in All data, by where they are; applied before the other changes.
    raw_edits: BTreeMap<FieldPath, String>,
    /// Edits made as text that `raw_edits` can't hold (`FileEdit`), by file and where they are.
    /// `game.sii`'s are applied just before `raw_edits`, `info.sii`'s after the editor brings it
    /// in step with the save, `profile.sii`'s after the names.
    file_edits: BTreeMap<(SaveFile, FieldPath), FileEdit>,
    /// Whether to make every job offer last at least a week (game time) when saving.
    keep_offers: bool,
    /// The company's new name (in the profile, so for every save in it).
    company_name: Option<String>,
    /// The profile's new name (in the profile file, like the company's).
    profile_name: Option<String>,
    /// Cities whose truck dealer to unlock when saving.
    unlock_dealers: BTreeSet<String>,
    /// Cities whose recruitment agency to unlock when saving.
    unlock_recruitments: BTreeSet<String>,
    /// Cities whose truck dealer (unlocked in the save) to lock again; applied after the unlocks.
    lock_dealers: BTreeSet<String>,
    /// Cities whose recruitment agency (unlocked in the save) to lock again.
    lock_recruitments: BTreeSet<String>,
    /// Trucks and drivers to move to another garage (id, garage id), in the order asked; each
    /// takes its whole slot along (see `save::move_to_garage`).
    garage_moves: Vec<(String, String)>,
    /// Trucks and trailers added to the company (copied or bought), in the order asked and
    /// applied in that order, so a copy of one bought just before finds it. An added vehicle's id
    /// is the same in the preview and when saving, since both add them to the same save in the
    /// same order.
    added: Vec<Addition>,
    /// Drivers for hire added to the company, in the order asked; applied after the additions,
    /// so a driver finds the truck added for it.
    hired: Vec<Hire>,
    /// Whether to cancel the job in progress when saving.
    cancel_job: bool,
    /// Whether to remove the job in progress's deadline when saving.
    remove_job_deadline: bool,
    /// Where to send the job in progress instead (company, city).
    redirect_job: Option<(String, String)>,
    /// Drivers, trucks, trailers and garages to remove from the company, in the order asked.
    removed: Vec<save::Removal>,
    /// Every road driven forgotten, or every road on the map discovered.
    roads: Option<RoadsChange>,
    /// Changes to single trucks and trailers (cargo, weight, countries, fuel, badge); a later one
    /// of the same kind for the same vehicle replaces the earlier.
    vehicle_edits: Vec<save::VehicleEdit>,
    /// Another of the company's trucks for the player to drive.
    drive_truck: Option<String>,
    /// Where to move the player's truck, and the save that position comes from (its name).
    move_to: Option<(save::Position, String)>,
    /// Whether the game is asked for a free quick travel when the save loads.
    quick_travel: bool,
    /// Changes to the player's day (rest, the police record, cargo damage, the clock, the
    /// trailer); a later one of the same kind replaces the earlier.
    player_edits: Vec<save::PlayerEdit>,
    /// Changes to the coach career's services and bus stops.
    coach: CoachChanges,
    /// The colours saved in the game's paint screen, when changed.
    saved_colours: Option<Vec<save::SavedColour>>,
    /// Jobs to put on the market, in the order made.
    new_jobs: Vec<save::NewJob>,
    /// Viewpoints (by map item id) to mark as visited, and to forget as never found.
    visited_viewpoints: BTreeSet<u64>,
    forgotten_viewpoints: BTreeSet<u64>,
    /// Whether to open buying trucks online, the used trucks and the map of truck dealers,
    /// whatever the career holds (Quick start, issue #11).
    open_online_dealer: bool,
}

/// Changes to the coach career's numbers (see `save::coach_stats`): each is a line of its own.
#[derive(Clone, Debug, Default, PartialEq)]
struct CoachChanges {
    /// Every logged service's satisfaction to 100 %.
    perfect_satisfaction: bool,
    /// Every bus stop on the map found.
    discover_stops: bool,
    /// The passengers transported, spread over the logged services.
    passengers: Option<i64>,
    /// The coach distance, in km.
    distance_km: Option<i64>,
}

impl CoachChanges {
    fn count(&self) -> usize {
        usize::from(self.perfect_satisfaction)
            + usize::from(self.discover_stops)
            + usize::from(self.passengers.is_some())
            + usize::from(self.distance_km.is_some())
    }
}

impl Pending {
    /// No changes: the career as it is on disk.
    fn none(career: Career) -> Self {
        Self {
            career,
            repaired: HashSet::new(),
            refueled: HashSet::new(),
            upgraded_garages: HashSet::new(),
            maxed_drivers: HashSet::new(),
            visit_all_cities: false,
            visited_cities: BTreeSet::new(),
            unvisited_cities: BTreeSet::new(),
            raw_edits: BTreeMap::new(),
            file_edits: BTreeMap::new(),
            keep_offers: false,
            company_name: None,
            profile_name: None,
            unlock_dealers: BTreeSet::new(),
            unlock_recruitments: BTreeSet::new(),
            lock_dealers: BTreeSet::new(),
            lock_recruitments: BTreeSet::new(),
            garage_moves: Vec::new(),
            hired: Vec::new(),
            added: Vec::new(),
            cancel_job: false,
            remove_job_deadline: false,
            redirect_job: None,
            removed: Vec::new(),
            roads: None,
            vehicle_edits: Vec::new(),
            drive_truck: None,
            move_to: None,
            quick_travel: false,
            player_edits: Vec::new(),
            coach: CoachChanges::default(),
            saved_colours: None,
            new_jobs: Vec::new(),
            visited_viewpoints: BTreeSet::new(),
            forgotten_viewpoints: BTreeSet::new(),
            open_online_dealer: false,
        }
    }

    fn unlocks(&self, place: Place) -> &BTreeSet<String> {
        match place {
            Place::Dealer => &self.unlock_dealers,
            Place::Recruitment => &self.unlock_recruitments,
        }
    }

    fn unlocks_mut(&mut self, place: Place) -> &mut BTreeSet<String> {
        match place {
            Place::Dealer => &mut self.unlock_dealers,
            Place::Recruitment => &mut self.unlock_recruitments,
        }
    }

    fn locks(&self, place: Place) -> &BTreeSet<String> {
        match place {
            Place::Dealer => &self.lock_dealers,
            Place::Recruitment => &self.lock_recruitments,
        }
    }

    fn locks_mut(&mut self, place: Place) -> &mut BTreeSet<String> {
        match place {
            Place::Dealer => &mut self.lock_dealers,
            Place::Recruitment => &mut self.lock_recruitments,
        }
    }

    /// Unlocks the dealers (or agencies) in `cities` that the save doesn't have unlocked; any of
    /// them asked to be locked again aren't any more.
    fn unlock_cities(&mut self, place: Place, cities: &BTreeSet<String>, saved: &BTreeSet<String>) {
        *self.unlocks_mut(place) = cities.difference(saved).cloned().collect();
        self.locks_mut(place).retain(|city| !cities.contains(city));
    }

    /// Every city visited; none asked to be unvisited any more.
    fn visit_all(&mut self) {
        self.visit_all_cities = true;
        self.unvisited_cities.clear();
    }
}

/// How long "Keep every offer" keeps them: a week of game time, in minutes.
pub const KEEP_OFFERS_MINUTES: i64 = 7 * 24 * 60;

/// How many steps Undo remembers.
const UNDO_LIMIT: usize = 200;

/// A set of changes made together, for a fresh start (see `quick_start.rs`): one step of Undo.
#[derive(Clone, Debug, Default)]
pub struct QuickStartPlan {
    pub money: Option<i64>,
    pub truck_skills: bool,
    pub adr: bool,
    pub coach_skills: bool,
    /// Buy (or make large) the garage in the headquarters city.
    pub hq_garage: bool,
    pub visit_cities: bool,
    /// Open buying trucks online, whatever the career holds.
    pub online_dealer: bool,
    /// Dealers and agencies to unlock (the cities the game has them in), when asked for.
    pub dealers: Option<BTreeSet<String>>,
    pub recruitments: Option<BTreeSet<String>>,
}

/// A truck or trailer added to the company.
#[derive(Clone, Debug, PartialEq)]
enum Addition {
    /// A copy of a truck or trailer (id), into a garage (id), with plates for its trucks and
    /// trailers made the game's way for that garage's country (none without the game's data).
    Copy(String, String, Vec<String>),
    Truck(BoughtTruck),
    Trailer(BoughtTrailer),
    /// A coach from the coach dealer (Coaches DLC): it joins the player's coaches, not a garage
    /// (its `garage` is empty).
    Coach(BoughtTruck),
    /// A copy of one of the player's coaches (id), with a plate.
    CopyCoach(String, Vec<String>),
}

impl Addition {
    /// The garage it goes in (`None` for a coach: coaches aren't kept in garages).
    fn garage(&self) -> Option<&str> {
        match self {
            Addition::Copy(_, garage, _) => Some(garage),
            Addition::Truck(truck) => Some(&truck.garage),
            Addition::Trailer(trailer) => Some(&trailer.garage),
            Addition::Coach(_) | Addition::CopyCoach(..) => None,
        }
    }
}

/// A driver for hire added to the company.
#[derive(Clone, Debug, PartialEq)]
struct Hire {
    /// The driver (`driver.12`).
    driver: String,
    /// The garage it goes in (for a truck's driver, the truck's garage when it was asked for).
    garage: String,
    /// The truck it drives, when it was added from a truck's panel: it takes the slot beside that
    /// truck, wherever the truck is by then. `None`: the garage's first free slot.
    truck: Option<String>,
}

impl Hire {
    fn into_garage((driver, garage): (String, String)) -> Hire {
        Hire {
            driver,
            garage,
            truck: None,
        }
    }
}

/// A truck bought from a dealer's stock: what saving it needs (its accessories as the game's dealer
/// file has them, each with its `refund`), and its model for the list of changes.
#[derive(Clone, Debug, PartialEq)]
pub struct BoughtTruck {
    /// The model (`volvo.vnl2018`).
    pub model: String,
    /// Shared: filling garages adds the same truck many times, and every undo step keeps a copy
    /// of the pending changes.
    pub accessories: Arc<Vec<sii::Unit>>,
    pub garage: String,
    /// Its plate, made the game's way for the garage's country (`game_data::new_plates`); none
    /// without the game's data.
    pub plates: Vec<String>,
}

/// A trailer (or road train) bought from the dealer's stock: what saving it needs, and its model
/// and body for the list of changes.
#[derive(Clone, Debug, PartialEq)]
pub struct BoughtTrailer {
    pub model: String,
    pub body_type: String,
    /// The dealer file's units, the front trailer first (see `gamedata::DealerTrailer`).
    pub units: Vec<sii::Unit>,
    pub definitions: Vec<sii::Unit>,
    pub garage: String,
    /// A plate for each trailer of the train, as `BoughtTruck::plates`.
    pub plates: Vec<String>,
}

/// One change, for the list shown before saving.
/// The wear fields a vehicle keeps on itself, with their parts' label keys.
const VEHICLE_WEAR_FIELDS: [&str; 6] = [
    "engine_wear",
    "transmission_wear",
    "cabin_wear",
    "chassis_wear",
    "trailer_body_wear",
    "wheels_wear",
];

/// A plate's text without the game's markup or its country (`AB 123`).
fn plate_text(value: &str) -> String {
    let text = sii::value::parse_string(value);
    let plate = text
        .split_once('|')
        .map_or(text.as_ref(), |(plate, _)| plate);
    let mut clean = String::with_capacity(plate.len());
    let mut in_tag = false;
    for c in plate.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => clean.push(c),
            _ => {}
        }
    }
    clean.trim().to_string()
}

/// A colour as `#RRGGBB`, as the save dialog shows paint.
pub fn colour_text([r, g, b]: save::Rgb8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// What a paint colour is called: the base colour, or the pattern's first, second or third.
pub fn paint_colour_label(cx: &App, colour: save::PaintColour) -> SharedString {
    match colour {
        save::PaintColour::Base => t!(cx, "paint-base"),
        save::PaintColour::MaskR => t!(cx, "paint-colour-1"),
        save::PaintColour::MaskG => t!(cx, "paint-colour-2"),
        save::PaintColour::MaskB => t!(cx, "paint-colour-3"),
    }
}

pub struct Change {
    /// What it belongs to, the list's heading: the career, a truck, a driver, the map …
    pub subject: SharedString,
    /// What about it changed ("Money", "Engine"); empty when it's removed as a whole.
    pub what: SharedString,
    pub before: SharedString,
    pub after: SharedString,
}

impl Change {
    /// Taken out of the company (a truck, driver, trailer or garage), shown as one line.
    pub fn is_removal(&self) -> bool {
        self.what.is_empty()
    }
}

impl Session {
    /// A truck's or trailer's plate, odometer or wear, as the change list shows it: the vehicle
    /// by model and plate, then the value before and after in words. `None` for anything else.
    fn describe_vehicle_field(
        &self,
        cx: &App,
        path: &FieldPath,
        text: &str,
    ) -> Option<(SharedString, SharedString, SharedString, SharedString)> {
        let vehicle = self.saved_vehicles.iter().find(|v| v.id == path.unit)?;
        let subject = t!(
            cx,
            "move-what-truck",
            model = crate::game_data::model_name(cx, vehicle).unwrap_or_default(),
            plate = vehicle.plate.clone()
        );
        let saved = self.saved_value(path).unwrap_or_default();
        let field = path.field.as_str();
        if field == "license_plate" {
            let scheme = |value: &str| {
                crate::labels::plate_scheme_name(cx, crate::labels::plate_scheme_of(value))
            };
            let (old_text, new_text) = (plate_text(&saved), plate_text(text));
            // Only the colours changed: say so; otherwise it's the plate.
            let what = if old_text == new_text {
                t!(cx, "plate-colours")
            } else {
                t!(cx, "column-plate")
            };
            let (old_scheme, new_scheme) = (scheme(&saved), scheme(text));
            let (old, new) = if old_text == new_text {
                (old_scheme, new_scheme)
            } else if old_scheme == new_scheme {
                (old_text.into(), new_text.into())
            } else {
                (
                    t!(cx, "edit-plate", plate = old_text, colours = old_scheme),
                    t!(cx, "edit-plate", plate = new_text, colours = new_scheme),
                )
            };
            return Some((subject, what, old, new));
        }
        if field == "odometer" {
            let km = |value: &str| sii::value::parse_i64(value).unwrap_or(0);
            return Some((
                subject,
                t!(cx, "column-odometer"),
                crate::units::distance(cx, self.game(), km(&saved)),
                crate::units::distance(cx, self.game(), km(text)),
            ));
        }
        if VEHICLE_WEAR_FIELDS.contains(&field) {
            // The most worn item (a wheel, say), before and after.
            let worst = |document: &sii::Document| -> i64 {
                let values: Vec<String> =
                    match document.unit(&path.unit).and_then(|unit| unit.get(field)) {
                        Some(sii::Value::Single(value)) => vec![value.clone()],
                        Some(sii::Value::Array(items)) => items.clone(),
                        None => Vec::new(),
                    };
                let worst = values
                    .iter()
                    .filter_map(|value| sii::value::parse_f32(value))
                    .fold(0.0_f32, f32::max);
                (f64::from(worst) * 100.0).round() as i64
            };
            let part = match field {
                "engine_wear" => t!(cx, "part-engine"),
                "transmission_wear" => t!(cx, "part-transmission"),
                "cabin_wear" => t!(cx, "part-cabin"),
                "chassis_wear" => t!(cx, "part-chassis"),
                "trailer_body_wear" => t!(cx, "part-body"),
                _ => t!(cx, "part-wheels"),
            };
            return Some((
                subject,
                t!(cx, "change-wear", part = part),
                t!(cx, "percent", amount = worst(&self.loaded.game)),
                t!(cx, "percent", amount = worst(&self.preview())),
            ));
        }
        None
    }

    pub fn open(profile: Profile, slot: Slot, loaded: LoadedSlot) -> save::Result<Self> {
        let career = Career::read(&loaded.game)?;
        Ok(Self {
            game: profile.game,
            saved_vehicles: save::vehicles(&loaded.game),
            saved_garages: save::garages(&loaded.game),
            saved_drivers: save::drivers(&loaded.game),
            profile_file: save::load_profile_file(&profile.dir).ok(),
            game_cities: Vec::new(),
            game_viewpoints: Vec::new(),
            captured_landmarks: save::read_captured_landmarks(&profile.dir),
            pending: Pending::none(career.clone()),
            undo: Vec::new(),
            redo: Vec::new(),
            saved_career: career,
            profile,
            slot,
            loaded,
            is_saving: false,
            preview: std::cell::RefCell::new(None),
        })
    }

    pub fn game(&self) -> Game {
        self.game
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn slot(&self) -> &Slot {
        &self.slot
    }

    /// Whether the open save changed on disk since it was opened (or last saved here): the game
    /// saved over it, and saving these changes would throw that away.
    pub fn has_changed_on_disk(&self) -> bool {
        save::changed_on_disk(&self.loaded)
    }

    pub fn career(&self) -> &Career {
        &self.pending.career
    }

    pub fn is_saving(&self) -> bool {
        self.is_saving
    }

    pub fn set_saving(&mut self, is_saving: bool, cx: &mut Context<Self>) {
        self.is_saving = is_saving;
        cx.notify();
    }

    /// Makes a change: everything that changes the save goes through here, so each change is
    /// one step of Undo.
    fn change(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Pending, &Self)) {
        let before = self.pending.clone();
        let mut pending = self.pending.clone();
        edit(&mut pending, self);
        if pending == before {
            return;
        }
        self.pending = pending;
        self.forget_preview();
        self.undo.push(before);
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        cx.notify();
    }

    /// The save as it would be written, every change in it (see `preview`).
    /// The DLCs and mods the save was made with (from its `info.sii`; none if it has none).
    pub fn requirements(&self) -> Vec<save::Requirement> {
        self.loaded
            .info
            .as_ref()
            .map(save::requirements)
            .unwrap_or_default()
    }

    pub fn preview(&self) -> Arc<sii::Document> {
        self.cached_preview().game
    }

    /// The slot's `info.sii` (the summary the game's list of saves shows) as it would be written,
    /// if the slot has one.
    pub fn preview_info(&self) -> Option<Arc<sii::Document>> {
        self.cached_preview().info
    }

    /// A file as it would be written, for All data's Text (`None`: the slot has no readable
    /// `info.sii`, or the profile no readable `profile.sii`). The profile's never holds its World
    /// of Trucks login.
    pub fn file_preview(&self, file: SaveFile) -> Option<Arc<sii::Document>> {
        match file {
            SaveFile::Game => Some(self.preview()),
            SaveFile::Info => self.preview_info(),
            SaveFile::Profile => {
                let profile = self
                    .prepared_profile()
                    .or_else(|| self.profile_file.clone())?;
                Some(Arc::new(save::without_login(&profile)))
            }
        }
    }

    /// Makes the changes found in a file edited as text (or imported), as one step of Undo.
    /// `game.sii`'s values are All data edits like any other (Values shows them, Revert puts them
    /// back); a list made longer or shorter, and `info.sii`'s and `profile.sii`'s values, are kept
    /// apart (`FileEdit`).
    pub fn apply_text_changes(
        &mut self,
        file: SaveFile,
        changes: Vec<save::TextChange>,
        cx: &mut Context<Self>,
    ) {
        if changes.is_empty() {
            return;
        }
        self.change(cx, |pending, this| {
            for change in changes {
                match change {
                    save::TextChange::Value {
                        unit,
                        field,
                        index,
                        text,
                    } => {
                        let path = FieldPath { unit, field, index };
                        if file == SaveFile::Game {
                            // Back to what's on disk is no edit at all.
                            if this.saved_value(&path).as_deref() == Some(text.as_str()) {
                                pending.raw_edits.remove(&path);
                            } else {
                                pending.raw_edits.insert(path, text);
                            }
                        } else {
                            pending
                                .file_edits
                                .insert((file, path), FileEdit::Value(text));
                        }
                    }
                    save::TextChange::Items { unit, field, items } => {
                        // The whole list replaces any edit of one of its items.
                        pending.raw_edits.retain(|path, _| {
                            !(file == SaveFile::Game && path.unit == unit && path.field == field)
                        });
                        pending.file_edits.retain(|(edited_file, path), _| {
                            !(*edited_file == file && path.unit == unit && path.field == field)
                        });
                        let path = FieldPath {
                            unit,
                            field,
                            index: None,
                        };
                        pending
                            .file_edits
                            .insert((file, path), FileEdit::Items(items));
                    }
                }
            }
        });
    }

    fn cached_preview(&self) -> Preview {
        if let Some(preview) = self.preview.borrow().as_ref() {
            return preview.clone();
        }
        // If a change can't be applied (it can't, short of a bug), show the save as loaded
        // rather than nothing; saving reports the error.
        let slot = self.prepared().unwrap_or_else(|_| self.loaded.clone());
        let preview = Preview {
            game: Arc::new(slot.game),
            info: slot.info.map(Arc::new),
        };
        *self.preview.borrow_mut() = Some(preview.clone());
        preview
    }

    fn forget_preview(&mut self) {
        *self.preview.get_mut() = None;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Goes back one change (Discard counts as one, so it can be undone too).
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(previous) = self.undo.pop() {
            let current = std::mem::replace(&mut self.pending, previous);
            self.forget_preview();
            self.redo.push(current);
            cx.notify();
        }
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.redo.pop() {
            let current = std::mem::replace(&mut self.pending, next);
            self.forget_preview();
            self.undo.push(current);
            cx.notify();
        }
    }

    /// Changes the career.
    pub fn edit_career(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Career)) {
        self.change(cx, |pending, _| edit(&mut pending.career));
    }

    /// The vehicles as they'll be after saving.
    pub fn vehicles(&self) -> Vec<Vehicle> {
        save::vehicles(&self.preview())
    }

    /// Applies a quick-start plan: everything in it is one change.
    pub fn apply_quick_start(&mut self, plan: QuickStartPlan, cx: &mut Context<Self>) {
        self.change(cx, |pending, this| {
            let career = &mut pending.career;
            if let Some(money) = plan.money {
                career.money = money;
            }
            if plan.truck_skills {
                career.skills = save::Skills {
                    adr: career.skills.adr,
                    ..save::Skills::maxed()
                };
            }
            if plan.adr {
                career.skills.adr = save::ADR_ALL;
            }
            if plan.coach_skills && career.coach_skills.is_some() {
                career.coach_skills = Some(save::CoachSkills::maxed());
            }
            if plan.hq_garage {
                let hq = career.hq_city.clone();
                if let Some(garage) = this
                    .saved_garages
                    .iter()
                    .find(|garage| garage.city == hq && !garage.is_large())
                {
                    pending.upgraded_garages.insert(garage.id.clone());
                }
            }
            if plan.visit_cities {
                pending.visit_all();
            }
            if plan.online_dealer {
                pending.open_online_dealer = true;
            }
            for (place, cities) in [
                (Place::Dealer, &plan.dealers),
                (Place::Recruitment, &plan.recruitments),
            ] {
                if let Some(cities) = cities {
                    let saved: BTreeSet<String> = save::unlocked(&this.loaded.game, place)
                        .into_iter()
                        .collect();
                    pending.unlock_cities(place, cities, &saved);
                }
            }
        });
    }

    /// Fills the tank of every truck or coach of a kind that isn't full.
    pub fn refuel_all(&mut self, kind: VehicleKind, cx: &mut Context<Self>) {
        self.change(cx, |pending, this| {
            for vehicle in this.saved_vehicles.iter().filter(|v| v.kind == kind) {
                if vehicle.fuel.is_some_and(|fuel| fuel < 1.0) {
                    pending.refueled.insert(vehicle.id.clone());
                }
            }
        });
    }

    /// The job in progress, as it'll be after saving (none once cancelled).
    pub fn current_job(&self) -> Option<save::CurrentJob> {
        save::current_job(&self.preview())
    }

    /// The job in progress as the save on disk has it, and whether it's to be cancelled.
    pub fn saved_job(&self) -> Option<(save::CurrentJob, bool)> {
        save::current_job(&self.loaded.game).map(|job| (job, self.pending.cancel_job))
    }

    /// Cancels the job in progress (the kinds `save::cancel_job` handles).
    pub fn cancel_job(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.cancel_job = true;
            // A cancelled job goes nowhere.
            pending.redirect_job = None;
        });
    }

    /// Sends the job in progress to another company; back to the one it has on disk is no change.
    pub fn redirect_job(&mut self, company: &str, city: &str, cx: &mut Context<Self>) {
        let target = (company.to_string(), city.to_string());
        self.change(cx, |pending, this| {
            let is_saved = save::current_job(&this.loaded.game)
                .is_some_and(|job| (job.to_company, job.to_city) == target);
            pending.redirect_job = (!is_saved).then_some(target);
        });
    }

    /// Takes the deadline off the job in progress.
    pub fn remove_job_deadline(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.remove_job_deadline = true);
    }

    /// The job offers as they'll be after saving, and the game's clock (minutes).
    pub fn jobs(&self) -> (Vec<save::Job>, i64) {
        let preview = self.preview();
        (save::jobs(&preview), save::game_time(&preview).unwrap_or(0))
    }

    /// Makes every job offer last at least a week of game time from now.
    pub fn keep_offers(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.keep_offers = true);
    }

    /// Fills one truck's or coach's tank.
    pub fn refuel(&mut self, id: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.refueled.insert(id.to_string());
        });
    }

    /// Gives one driver every skill at its highest level and all ADR classes.
    pub fn max_driver(&mut self, id: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.maxed_drivers.insert(id.to_string());
        });
    }

    /// Buys one garage (if needed) and makes it large.
    pub fn upgrade_garage(&mut self, id: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.upgraded_garages.insert(id.to_string());
        });
    }

    /// Changes one value of a unit by name, as a detail panel does (see `set_raw_value`).
    pub fn set_field(
        &mut self,
        unit: &str,
        field: &str,
        index: Option<usize>,
        text: String,
        cx: &mut Context<Self>,
    ) {
        let path = FieldPath {
            unit: unit.to_string(),
            field: field.to_string(),
            index,
        };
        self.set_raw_value(path, text, cx);
    }

    /// Sets a part's wear (0 is like new, 1 is worn out) on a vehicle that keeps it on itself,
    /// for every item of the field (each wheel, say), as one change: one step for Undo. A value
    /// equal to the save's own isn't a change.
    pub fn set_wear(&mut self, unit: &str, field: &str, wear: f32, cx: &mut Context<Self>) {
        let Some(value) = self
            .preview()
            .unit(unit)
            .and_then(|unit| unit.get(field).cloned())
        else {
            return;
        };
        let indices: Vec<Option<usize>> = match value {
            sii::Value::Single(_) => vec![None],
            sii::Value::Array(items) => (0..items.len()).map(Some).collect(),
        };
        let wear = wear.clamp(0.0, 1.0);
        let text = sii::value::format_f32(wear);
        let paths: Vec<(FieldPath, bool)> = indices
            .into_iter()
            .map(|index| {
                let path = FieldPath {
                    unit: unit.to_string(),
                    field: field.to_string(),
                    index,
                };
                // Compared as numbers: the save may write the same value another way (`&3f000000`).
                let is_saved = self
                    .saved_value(&path)
                    .and_then(|saved| sii::value::parse_f32(&saved))
                    .is_some_and(|saved| saved == wear);
                (path, is_saved)
            })
            .collect();
        self.change(cx, |pending, _| {
            for (path, is_saved) in paths {
                if is_saved {
                    pending.raw_edits.remove(&path);
                } else {
                    pending.raw_edits.insert(path, text.clone());
                }
            }
        });
    }

    /// A unit as it'll be saved (for detail panels: every field, every change in it).
    pub fn unit(&self, id: &str) -> Option<sii::Unit> {
        self.preview().unit(id).cloned()
    }

    /// The company's name as it'll be saved (`None` if the profile couldn't be read).
    pub fn company_name(&self) -> Option<String> {
        self.pending
            .company_name
            .clone()
            .or_else(|| self.profile_file.as_ref().and_then(save::company_name))
    }

    /// Renames the company (for the whole profile). Back to the name on disk removes the change.
    pub fn set_company_name(&mut self, name: String, cx: &mut Context<Self>) {
        let saved = self.profile_file.as_ref().and_then(save::company_name);
        let name = name.trim().to_string();
        if name.is_empty() || self.profile_file.is_none() {
            return;
        }
        self.change(cx, |pending, _| {
            pending.company_name = (saved.as_deref() != Some(name.as_str())).then_some(name);
        });
    }

    /// The plate set on World of Trucks, by its text: the game puts it on whichever truck is the
    /// player's whenever a save loads, so that truck's plate can't be changed here.
    pub fn world_of_trucks_plate(&self) -> Option<String> {
        self.profile_file
            .as_ref()
            .and_then(save::world_of_trucks_plate)
    }

    /// The profile's name as it'll be saved (`None` if the profile couldn't be read).
    pub fn profile_name(&self) -> Option<String> {
        self.pending
            .profile_name
            .clone()
            .or_else(|| self.profile_file.as_ref().and_then(save::profile_name))
    }

    /// Renames the profile. Back to the name on disk removes the change.
    pub fn set_profile_name(&mut self, name: String, cx: &mut Context<Self>) {
        let saved = self.profile_file.as_ref().and_then(save::profile_name);
        let name = name.trim().to_string();
        if name.is_empty() || self.profile_file.is_none() {
            return;
        }
        self.change(cx, |pending, _| {
            pending.profile_name = (saved.as_deref() != Some(name.as_str())).then_some(name);
        });
    }

    /// The profile file as it would be written, if the company's or the profile's name changed.
    pub fn prepared_profile(&self) -> Option<sii::Document> {
        let has_text_edits = self
            .pending
            .file_edits
            .keys()
            .any(|(file, _)| *file == SaveFile::Profile);
        if self.pending.company_name.is_none()
            && self.pending.profile_name.is_none()
            && !has_text_edits
        {
            return None;
        }
        let mut document = self.profile_file.clone()?;
        if let Some(name) = &self.pending.company_name {
            save::set_company_name(&mut document, name);
        }
        if let Some(name) = &self.pending.profile_name {
            save::set_profile_name(&mut document, name);
        }
        save::set_cached_experience(&mut document, self.pending.career.experience);
        for ((file, path), edit) in &self.pending.file_edits {
            if *file == SaveFile::Profile {
                edit.apply(path, &mut document);
            }
        }
        Some(document)
    }

    /// Marks one vehicle for repair.
    pub fn repair(&mut self, id: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.repaired.insert(id.to_string());
        });
    }

    /// Marks every worn vehicle of a kind for repair.
    pub fn repair_all(&mut self, kind: VehicleKind, cx: &mut Context<Self>) {
        self.change(cx, |pending, this| {
            for truck in this.saved_vehicles.iter().filter(|v| v.kind == kind) {
                if truck.wear.worst() > 0.0 {
                    pending.repaired.insert(truck.id.clone());
                }
            }
        });
    }

    pub fn change_count(&self) -> usize {
        self.pending.career.changes_from(&self.saved_career)
            + usize::from(!self.pending.repaired.is_empty())
            + usize::from(!self.pending.refueled.is_empty())
            + usize::from(!self.pending.upgraded_garages.is_empty())
            + usize::from(!self.pending.maxed_drivers.is_empty())
            + self.raw_edit_count()
            + self.pending.file_edits.len()
            // Every city or some, visited or not, it's one line: the cities visited.
            + usize::from(self.visits_changed())
            + usize::from(self.pending.keep_offers)
            + usize::from(self.pending.company_name.is_some())
            + usize::from(self.pending.profile_name.is_some())
            + usize::from(self.places_changed(Place::Dealer))
            + usize::from(self.places_changed(Place::Recruitment))
            + self.moved().len()
            // The same truck or trailer into the same garage several times is one line.
            + self.added_groups().len()
            // One line for each garage that gets drivers.
            + self.hired_by_garage().len()
            + usize::from(self.pending.cancel_job)
            + usize::from(self.pending.remove_job_deadline)
            + usize::from(self.pending.redirect_job.is_some())
            + self.pending.removed.len()
            + self.pending.vehicle_edits.len()
            + usize::from(self.pending.drive_truck.is_some())
            + usize::from(self.pending.move_to.is_some())
            + usize::from(self.pending.quick_travel)
            + self.pending.player_edits.len()
            + self.pending.coach.count()
            + usize::from(self.pending.saved_colours.is_some())
            + self.pending.new_jobs.len()
            + usize::from(
                !self.pending.visited_viewpoints.is_empty()
                    || !self.pending.forgotten_viewpoints.is_empty(),
            )
            + usize::from(self.pending.roads.is_some())
            + usize::from(self.pending.open_online_dealer)
    }

    /// Every city with how often it was visited, as it'll be after saving: the save's, and the
    /// game's towns without a garage.
    pub fn cities(&self) -> Vec<save::City> {
        self.known_cities(&self.preview())
    }

    /// A document's cities as the game counts them: once the game's list is known, only cities in
    /// it (the save also names places that aren't cities: multiplayer's `truckersmp`, event
    /// places `x_…`); without the game, the save's own.
    fn known_cities(&self, document: &sii::Document) -> Vec<save::City> {
        let mut cities = save::cities_including(document, &self.game_cities);
        if !self.game_cities.is_empty() {
            cities.retain(|city| self.game_cities.contains(&city.token));
        }
        cities
    }

    /// Whether the installed game has a city (always, without the game's list): the save also
    /// lists places from map DLCs that aren't installed, which the game doesn't show.
    fn is_game_city(&self, token: &str) -> bool {
        self.game_cities.is_empty() || self.game_cities.iter().any(|city| city == token)
    }

    /// The game's cities the save may have (see `game_cities`): not a change, but Visit every city
    /// covers them, so the preview is made again.
    pub fn set_game_cities(&mut self, cities: Vec<String>, cx: &mut Context<Self>) {
        if self.game_cities != cities {
            self.game_cities = cities;
            self.forget_preview();
            cx.notify();
        }
    }

    /// The cities with a truck dealer (or a recruitment agency), as the game counts them: of the
    /// cities it counts (see `set_game_cities`), so a port or a village the game leaves out isn't
    /// counted for its dealer either. `None` without the game's data.
    pub fn place_cities(&self, place: save::Place, cx: &App) -> Option<BTreeSet<String>> {
        let cities = game_data::place_cities(cx, place)?;
        if self.game_cities.is_empty() {
            return Some(cities);
        }
        Some(
            cities
                .into_iter()
                .filter(|city| self.game_cities.contains(city))
                .collect(),
        )
    }

    /// The cities whose dealer (or agency) is unlocked, as it'll be after saving.
    pub fn unlocked(&self, place: Place) -> BTreeSet<String> {
        save::unlocked(&self.preview(), place).into_iter().collect()
    }

    /// Unlocks the dealers (or agencies) in every city of `cities` (which the game's data knows).
    pub fn unlock_all(&mut self, place: Place, cities: &BTreeSet<String>, cx: &mut Context<Self>) {
        let saved: BTreeSet<String> = save::unlocked(&self.loaded.game, place)
            .into_iter()
            .collect();
        self.change(cx, |pending, _| {
            pending.unlock_cities(place, cities, &saved)
        });
    }

    pub fn visit_all_cities(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.visit_all());
    }

    /// Values changed in All data or a detail panel, counted as the save dialog lists them: a
    /// part's wear is one line however many items it has (each wheel).
    fn raw_edit_count(&self) -> usize {
        let mut wear_fields = HashSet::new();
        self.pending
            .raw_edits
            .keys()
            .filter(|path| {
                !VEHICLE_WEAR_FIELDS.contains(&path.field.as_str())
                    || wear_fields.insert((path.unit.as_str(), path.field.as_str()))
            })
            .count()
    }

    /// Whether the save may use content from `dlc` (an id like `eut2_sstrip`; `None` is the base
    /// game's): the DLCs the game had active when it saved, as `info.sii` lists them. Every DLC's
    /// files come with the game, owned or not, so this, not what's installed, says what the
    /// player has: the editor offers paint jobs and parts only from those, as the game's shops do.
    pub fn has_dlc(&self, dlc: Option<&str>) -> bool {
        let Some(dlc) = dlc else {
            return true;
        };
        self.requirements().iter().any(|requirement| {
            matches!(
                requirement.kind,
                save::RequirementKind::Dlc | save::RequirementKind::RemovableDlc
            ) && requirement.id == dlc
        })
    }

    /// The game's viewpoints the save may have (see `game_viewpoints`): not a change.
    pub fn set_game_viewpoints(&mut self, viewpoints: Vec<u64>, cx: &mut Context<Self>) {
        if self.game_viewpoints != viewpoints {
            self.game_viewpoints = viewpoints;
            cx.notify();
        }
    }

    /// Whether buying trucks online is shut in the save as it'll be written (or the used trucks,
    /// or the map of truck dealers it's on): what Quick start can open.
    pub fn is_online_dealer_locked(&self) -> bool {
        save::locked_screens(&self.preview())
            .iter()
            .any(|screen| save::BUY_ONLINE_SCREENS.contains(&screen.as_str()))
    }

    /// Whether the save as it'll be written has a truck dealer discovered: Buy online is on the
    /// map of truck dealers, which lists only those.
    pub fn has_dealer(&self) -> bool {
        !save::unlocked(&self.preview(), Place::Dealer).is_empty()
    }

    /// The viewpoints' states as they'll be after saving, by map item id (others aren't found).
    pub fn viewpoint_states(&self) -> std::collections::HashMap<u64, save::ViewpointState> {
        save::cutscene_states(&self.preview())
            .into_iter()
            .filter_map(|(id, state)| Some((id, state?)))
            .collect()
    }

    /// The photo trophies captured in this profile, by id.
    pub fn captured_landmarks(&self) -> &BTreeSet<String> {
        &self.captured_landmarks
    }

    /// Marks viewpoints as visited (watched), as if the player had seen each. Those visited
    /// already are no change. One step for Undo, however many; returns how many were new.
    pub fn visit_viewpoints(&mut self, ids: &[u64], cx: &mut Context<Self>) -> usize {
        let states = self.viewpoint_states();
        let saved: std::collections::HashMap<u64, Option<save::ViewpointState>> =
            save::cutscene_states(&self.loaded.game)
                .into_iter()
                .collect();
        let new: Vec<u64> = ids
            .iter()
            .copied()
            .filter(|id| states.get(id) != Some(&save::ViewpointState::Visited))
            .collect();
        if new.is_empty() {
            return 0;
        }
        let count = new.len();
        self.change(cx, |pending, _| {
            for id in new {
                // Forgotten earlier: taking that back is enough when the save had it visited.
                pending.forgotten_viewpoints.remove(&id);
                if saved.get(&id) != Some(&Some(save::ViewpointState::Visited)) {
                    pending.visited_viewpoints.insert(id);
                }
            }
        });
        count
    }

    /// Every viewpoint the save may have, visited.
    pub fn visit_every_viewpoint(&mut self, cx: &mut Context<Self>) {
        let all = self.game_viewpoints.clone();
        let _ = self.visit_viewpoints(&all, cx);
    }

    /// Forgets a viewpoint, as never found (the game finds it again when driven past).
    pub fn forget_viewpoint(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.viewpoint_states().contains_key(&id) {
            return;
        }
        let in_save = save::cutscene_states(&self.loaded.game)
            .iter()
            .any(|(saved, _)| *saved == id);
        self.change(cx, |pending, _| {
            pending.visited_viewpoints.remove(&id);
            if in_save {
                pending.forgotten_viewpoints.insert(id);
            }
        });
    }

    /// Forgets several viewpoints, as one change (one step for Undo). Returns how many were
    /// found or visited.
    pub fn forget_viewpoints(&mut self, ids: &[u64], cx: &mut Context<Self>) -> usize {
        let states = self.viewpoint_states();
        let saved: std::collections::HashSet<u64> = save::cutscene_states(&self.loaded.game)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let known: Vec<u64> = ids
            .iter()
            .copied()
            .filter(|id| states.contains_key(id))
            .collect();
        if known.is_empty() {
            return 0;
        }
        let count = known.len();
        self.change(cx, |pending, _| {
            for id in known {
                pending.visited_viewpoints.remove(&id);
                if saved.contains(&id) {
                    pending.forgotten_viewpoints.insert(id);
                }
            }
        });
        count
    }

    /// How many of the game's viewpoints a document has visited.
    fn viewpoints_visited(&self, document: &sii::Document) -> usize {
        save::cutscene_states(document)
            .iter()
            .filter(|(id, state)| {
                *state == Some(save::ViewpointState::Visited)
                    && (self.game_viewpoints.is_empty() || self.game_viewpoints.contains(id))
            })
            .count()
    }

    /// Puts a job on the market when saving.
    pub fn add_job(&mut self, job: save::NewJob, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.new_jobs.push(job));
    }

    /// The colours saved in the game's paint screen, as they'll be after saving.
    pub fn saved_colours(&self) -> Vec<save::SavedColour> {
        save::saved_colours(&self.preview())
    }

    /// Sets the saved colours; the save's own aren't a change.
    pub fn set_saved_colours(&mut self, colours: Vec<save::SavedColour>, cx: &mut Context<Self>) {
        let mut colours = colours;
        colours.resize(save::SAVED_COLOURS, [None; save::COLOURS_PER_SAVED]);
        let is_saved = save::saved_colours(&self.loaded.game) == colours;
        self.change(cx, |pending, _| {
            pending.saved_colours = (!is_saved).then_some(colours);
        });
    }

    /// The coach career's numbers as they'll be after saving (`None` without a coach career).
    pub fn coach_stats(&self) -> Option<save::CoachStats> {
        save::coach_stats(&self.preview())
    }

    /// Every logged coach service's passengers left as happy as can be.
    pub fn perfect_coach_satisfaction(&mut self, cx: &mut Context<Self>) {
        let is_perfect = self.coach_stats().is_none_or(|stats| {
            stats
                .average_satisfaction
                .is_none_or(|average| average >= 1.0)
        });
        if !is_perfect {
            self.change(cx, |pending, _| pending.coach.perfect_satisfaction = true);
        }
    }

    /// Every bus stop on the map found, as if the player had been to each.
    pub fn discover_bus_stops(&mut self, cx: &mut Context<Self>) {
        let is_all = self
            .coach_stats()
            .is_none_or(|stats| stats.stops_found >= stats.stops_total);
        if !is_all {
            self.change(cx, |pending, _| pending.coach.discover_stops = true);
        }
    }

    /// The passengers transported, spread over the logged services; the save's own total isn't a
    /// change.
    pub fn set_coach_passengers(&mut self, total: i64, cx: &mut Context<Self>) {
        let saved = save::coach_stats(&self.loaded.game).map(|stats| stats.passengers);
        self.change(cx, |pending, _| {
            pending.coach.passengers = (saved != Some(total)).then_some(total);
        });
    }

    /// The coach distance, in km; the save's own isn't a change.
    pub fn set_coach_distance(&mut self, km: i64, cx: &mut Context<Self>) {
        let saved = save::coach_stats(&self.loaded.game).map(|stats| stats.distance_km);
        self.change(cx, |pending, _| {
            pending.coach.distance_km = (saved != Some(km)).then_some(km);
        });
    }

    /// Whether any change touches which cities are visited.
    fn visits_changed(&self) -> bool {
        self.pending.visit_all_cities
            || !self.pending.visited_cities.is_empty()
            || !self.pending.unvisited_cities.is_empty()
    }

    /// Whether any change touches which dealers (or agencies) are unlocked.
    fn places_changed(&self, place: Place) -> bool {
        !self.pending.unlocks(place).is_empty() || !self.pending.locks(place).is_empty()
    }

    /// Whether the city is visited in the save as loaded.
    fn was_visited(&self, token: &str) -> bool {
        save::cities(&self.loaded.game)
            .iter()
            .any(|city| city.token == token && city.visits > 0)
    }

    /// Marks one city as visited (once), as if the player had driven through it.
    pub fn visit_city(&mut self, token: &str, cx: &mut Context<Self>) {
        // One visited already is left alone: no change, so no step for Undo.
        let is_visited = self
            .cities()
            .iter()
            .any(|city| city.token == token && city.visits > 0);
        if is_visited {
            return;
        }
        self.change(cx, |pending, _| {
            // Asked to be unvisited earlier: taking that back brings back its count.
            if !pending.unvisited_cities.remove(token) {
                pending.visited_cities.insert(token.to_string());
            }
        });
    }

    /// Marks one city as never visited, as on a new profile; the game counts it again the next
    /// time the player drives through.
    pub fn unvisit_city(&mut self, token: &str, cx: &mut Context<Self>) {
        let is_visited = self
            .cities()
            .iter()
            .any(|city| city.token == token && city.visits > 0);
        if !is_visited {
            return;
        }
        let is_visited_otherwise = self.was_visited(token) || self.pending.visit_all_cities;
        self.change(cx, |pending, _| {
            pending.visited_cities.remove(token);
            // Visited in the save, or by Visit every city: taken out when saving.
            if is_visited_otherwise {
                pending.unvisited_cities.insert(token.to_string());
            }
        });
    }

    /// Marks several cities as visited, as one change (one step for Undo). Returns how many
    /// weren't visited before.
    pub fn visit_cities_many(&mut self, tokens: &[String], cx: &mut Context<Self>) -> usize {
        let cities = self.cities();
        let is_visited = |token: &String| {
            cities
                .iter()
                .any(|city| &city.token == token && city.visits > 0)
        };
        let new: Vec<String> = tokens
            .iter()
            .filter(|token| !is_visited(token))
            .cloned()
            .collect();
        if new.is_empty() {
            return 0;
        }
        let count = new.len();
        self.change(cx, |pending, _| {
            for token in new {
                // Asked to be unvisited earlier: taking that back brings back its count.
                if !pending.unvisited_cities.remove(&token) {
                    pending.visited_cities.insert(token);
                }
            }
        });
        count
    }

    /// Marks several cities as never visited, as one change. Returns how many were visited.
    pub fn unvisit_cities_many(&mut self, tokens: &[String], cx: &mut Context<Self>) -> usize {
        let cities = self.cities();
        // Each with whether the save itself (or Visit every city) has it visited: those are
        // taken out when saving.
        let visited: Vec<(String, bool)> = tokens
            .iter()
            .filter(|token| {
                cities
                    .iter()
                    .any(|city| &city.token == *token && city.visits > 0)
            })
            .map(|token| {
                let otherwise = self.was_visited(token) || self.pending.visit_all_cities;
                (token.clone(), otherwise)
            })
            .collect();
        if visited.is_empty() {
            return 0;
        }
        let count = visited.len();
        self.change(cx, |pending, _| {
            for (token, is_visited_otherwise) in visited {
                pending.visited_cities.remove(&token);
                if is_visited_otherwise {
                    pending.unvisited_cities.insert(token);
                }
            }
        });
        count
    }

    /// Unlocks several cities' dealers (or agencies), as one change. Returns how many were
    /// locked. The caller passes only cities that have one.
    pub fn unlock_many(
        &mut self,
        place: Place,
        tokens: &[String],
        cx: &mut Context<Self>,
    ) -> usize {
        let unlocked = self.unlocked(place);
        let new: Vec<String> = tokens
            .iter()
            .filter(|token| !unlocked.contains(*token))
            .cloned()
            .collect();
        if new.is_empty() {
            return 0;
        }
        let count = new.len();
        self.change(cx, |pending, _| {
            for token in new {
                // Asked to be locked earlier: taking that back is enough.
                if !pending.locks_mut(place).remove(&token) {
                    pending.unlocks_mut(place).insert(token);
                }
            }
        });
        count
    }

    /// Locks several cities' dealers (or agencies) again, as one change. Returns how many were
    /// unlocked.
    pub fn lock_many(&mut self, place: Place, tokens: &[String], cx: &mut Context<Self>) -> usize {
        let unlocked = self.unlocked(place);
        let in_save = save::unlocked(&self.loaded.game, place);
        // Each with whether the save itself has it unlocked: those are taken out when saving.
        let old: Vec<(String, bool)> = tokens
            .iter()
            .filter(|token| unlocked.contains(*token))
            .map(|token| (token.clone(), in_save.contains(token)))
            .collect();
        if old.is_empty() {
            return 0;
        }
        let count = old.len();
        self.change(cx, |pending, _| {
            for (token, was_unlocked) in old {
                pending.unlocks_mut(place).remove(&token);
                if was_unlocked {
                    pending.locks_mut(place).insert(token);
                }
            }
        });
        count
    }

    /// Unlocks one city's dealer (or agency), as if the player had driven past it.
    pub fn unlock(&mut self, place: Place, token: &str, cx: &mut Context<Self>) {
        if self.unlocked(place).contains(token) {
            return;
        }
        self.change(cx, |pending, _| {
            // Asked to be locked earlier: taking that back is enough.
            if !pending.locks_mut(place).remove(token) {
                pending.unlocks_mut(place).insert(token.to_string());
            }
        });
    }

    /// Locks one city's dealer (or agency) again, as if the player had never driven past it.
    pub fn lock(&mut self, place: Place, token: &str, cx: &mut Context<Self>) {
        if !self.unlocked(place).contains(token) {
            return;
        }
        let was_unlocked = save::unlocked(&self.loaded.game, place)
            .iter()
            .any(|city| city == token);
        self.change(cx, |pending, _| {
            pending.unlocks_mut(place).remove(token);
            // Unlocked in the save: taken out when saving.
            if was_unlocked {
                pending.locks_mut(place).insert(token.to_string());
            }
        });
    }

    /// A value as it'll be saved (every change in it), in its text form.
    pub fn raw_value(&self, path: &FieldPath) -> Option<String> {
        path.read(&self.preview())
    }

    /// Whether a value will be saved different from what's on disk (by an All data edit or any
    /// other change).
    pub fn is_edited(&self, path: &FieldPath) -> bool {
        self.pending.raw_edits.contains_key(path)
            || path.read(&self.preview()) != self.saved_value(path)
    }

    /// Changes one value (in its text form, as All data shows it). A value the career pages own
    /// (money, experience, skills …) becomes a career change, so those pages show it and it's
    /// undone like one; anything else is kept as an All data edit. Setting a value back to
    /// what's on disk removes the edit.
    pub fn set_raw_value(&mut self, path: FieldPath, text: String, cx: &mut Context<Self>) {
        let mut edited = (*self.preview()).clone();
        path.apply(&mut edited, &text);
        if let Ok(career) = Career::read(&edited)
            && career != self.pending.career
        {
            self.change(cx, |pending, _| {
                pending.career = career;
                pending.raw_edits.remove(&path);
            });
            return;
        }
        let original = self.saved_value(&path);
        self.change(cx, |pending, _| {
            if original.as_deref() == Some(text.as_str()) {
                pending.raw_edits.remove(&path);
            } else {
                pending.raw_edits.insert(path, text);
            }
        });
    }

    /// A value as it is in the save on disk.
    pub fn saved_value(&self, path: &FieldPath) -> Option<String> {
        path.read(&self.loaded.game)
    }

    /// The hired drivers as they'll be after saving.
    pub fn drivers(&self) -> Vec<Driver> {
        save::drivers(&self.preview())
    }

    /// Gives every hired driver every skill at its highest level and all ADR classes.
    pub fn max_all_drivers(&mut self, cx: &mut Context<Self>) {
        // As the save will be: drivers added since it was loaded count too.
        let drivers = self.drivers();
        self.change(cx, |pending, _| {
            for driver in &drivers {
                if driver.skills != save::Skills::maxed() {
                    pending.maxed_drivers.insert(driver.id.clone());
                }
            }
        });
    }

    /// The garages as they'll be after saving.
    /// The company's garages as the save will be after the changes so far: owned ones, and the
    /// ones for sale in the installed game's cities (the save has a garage for every city of
    /// every map DLC, installed or not).
    pub fn garages(&self) -> Vec<Garage> {
        let mut garages = save::garages(&self.preview());
        garages.retain(|garage| garage.is_owned || self.is_game_city(&garage.city));
        garages
    }

    /// Where a truck or driver could move, as the save will be after the changes so far.
    pub fn move_options(&self, id: &str) -> Result<save::MoveOptions, save::MoveProblem> {
        save::move_options(&self.preview(), id)
    }

    /// The drivers that can be added to the company, best first, as the save will be after the
    /// changes so far.
    pub fn drivers_for_hire(&self) -> Vec<Driver> {
        save::drivers_for_hire(&self.preview())
    }

    /// The garages a driver could be added to (a free driver slot), as the save will be after the
    /// changes so far.
    pub fn hire_targets(&self) -> Vec<String> {
        save::hire_targets(&self.preview())
    }

    /// Adds a driver for hire to a garage when saving (Undo takes it back).
    pub fn hire_driver(&mut self, driver: &str, garage: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending
                .hired
                .push(Hire::into_garage((driver.to_string(), garage.to_string())));
        });
    }

    /// Adds a driver for hire to drive one truck when saving: into the slot beside it (Undo takes
    /// it back).
    pub fn hire_driver_for_truck(&mut self, driver: &str, truck: &str, cx: &mut Context<Self>) {
        let garage = save::garage_of(&self.preview(), truck).unwrap_or_default();
        self.change(cx, |pending, _| {
            pending.hired.push(Hire {
                driver: driver.to_string(),
                garage,
                truck: Some(truck.to_string()),
            });
        });
    }

    /// The driver in a truck's garage slot (hired, or the player's own), as the save will be after
    /// the changes so far.
    pub fn truck_driver(&self, truck: &str) -> Option<String> {
        save::truck_driver(&self.preview(), truck)
    }

    /// How many drivers Fill the garages would add: one for each free driver slot, as far as the
    /// drivers for hire go. With `only`, in those garages alone.
    pub fn fill_garages_count(&self, only: Option<&[String]>) -> usize {
        save::fill_plan(&self.preview(), only).len()
    }

    /// Adds a driver to every free driver slot there's a driver for (with `only`, in those
    /// garages alone), as one change; returns how many were added.
    pub fn fill_garages(&mut self, only: Option<&[String]>, cx: &mut Context<Self>) -> usize {
        let plan = save::fill_plan(&self.preview(), only);
        let count = plan.len();
        if count > 0 {
            // `plan` moves into the change: its length is read first.
            self.change(cx, |pending, _| {
                pending
                    .hired
                    .extend(plan.into_iter().map(Hire::into_garage))
            });
        }
        count
    }

    /// The additions as the list of changes shows them: each with how many times it was asked
    /// for. The same dealer's truck (or trailer) into the same garage counts up (Fill with trucks
    /// adds five alike to a garage); copies and coaches stay one each. In the order first asked.
    fn added_groups(&self) -> Vec<(&Addition, usize)> {
        // What makes two additions the same line: the kind, the model (and a trailer's body) and
        // the garage. Borrowed, and looked up by hash: this runs on every draw of the header
        // and of the save dialog, with a thousand additions after a big fill.
        type Key<'a> = (u8, &'a str, &'a str, &'a str);
        // (A function, not a closure: it says the key borrows from the addition it's given.)
        fn key(addition: &Addition) -> Option<Key<'_>> {
            match addition {
                Addition::Truck(truck) => Some((0, &truck.model, "", &truck.garage)),
                Addition::Trailer(trailer) => {
                    Some((1, &trailer.model, &trailer.body_type, &trailer.garage))
                }
                Addition::Copy(..) | Addition::Coach(_) | Addition::CopyCoach(..) => None,
            }
        }
        let mut groups: Vec<(&Addition, usize)> = Vec::new();
        // Where each key's line is in `groups`.
        let mut lines: HashMap<Key<'_>, usize> = HashMap::new();
        for addition in &self.pending.added {
            match key(addition) {
                Some(key) => match lines.get(&key) {
                    Some(&line) => groups[line].1 += 1,
                    None => {
                        lines.insert(key, groups.len());
                        groups.push((addition, 1));
                    }
                },
                None => groups.push((addition, 1)),
            }
        }
        groups
    }

    /// The garages that get drivers, in the order first asked, with how many each gets.
    fn hired_by_garage(&self) -> Vec<(String, usize)> {
        let mut garages: Vec<(String, usize)> = Vec::new();
        for Hire { garage, .. } in &self.pending.hired {
            match garages.iter_mut().find(|(id, _)| id == garage) {
                Some((_, count)) => *count += 1,
                None => garages.push((garage.clone(), 1)),
            }
        }
        garages
    }

    /// Whether a driver, truck, trailer or garage can be removed, as the save will be after the
    /// changes so far, and if not, why.
    pub fn can_remove(&self, removal: &save::Removal) -> Result<(), save::RemoveProblem> {
        save::can_remove(&self.preview(), removal)
    }

    /// Removes a driver, truck, trailer or garage from the company.
    pub fn remove(&mut self, removal: save::Removal, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            // A driver added since the save was loaded goes back to being for hire: taking the
            // addition back, rather than removing the driver from the save for good.
            if let save::Removal::Driver(id) = &removal
                && pending.hired.iter().any(|hire| &hire.driver == id)
            {
                pending.hired.retain(|hire| &hire.driver != id);
                pending.garage_moves.retain(|(moved, _)| moved != id);
                pending.maxed_drivers.remove(id);
                return;
            }
            if !pending.removed.contains(&removal) {
                pending.removed.push(removal);
            }
        });
    }

    /// The truck the player drives, as it'll be after saving.
    pub fn own_truck(&self) -> Option<String> {
        save::own_truck(&self.preview())
    }

    /// Whether the player can drive another of the company's trucks.
    pub fn can_drive(&self, truck: &str) -> Result<(), save::PlayerProblem> {
        save::can_drive(&self.preview(), truck)
    }

    /// Makes another of the company's trucks the player's.
    pub fn drive_truck(&mut self, truck: &str, cx: &mut Context<Self>) {
        let truck = truck.to_string();
        self.change(cx, |pending, _| pending.drive_truck = Some(truck));
    }

    /// Whether the player's truck can be moved.
    pub fn can_move_player(&self) -> Result<(), save::PlayerProblem> {
        save::can_move_player(&self.preview())
    }

    /// Moves the player's truck to a position from another save (named `from`).
    pub fn move_player(&mut self, to: save::Position, from: String, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.move_to = Some((to, from));
            pending.quick_travel = false;
        });
    }

    /// Picked rows, acted on together: one change each, so one Undo takes it all back.
    pub fn repair_many(&mut self, ids: &[String], cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.repaired.extend(ids.iter().cloned())
        });
    }

    pub fn refuel_many(&mut self, ids: &[String], cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.refueled.extend(ids.iter().cloned())
        });
    }

    pub fn max_drivers_many(&mut self, ids: &[String], cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.maxed_drivers.extend(ids.iter().cloned())
        });
    }

    pub fn upgrade_garages_many(&mut self, ids: &[String], cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.upgraded_garages.extend(ids.iter().cloned())
        });
    }

    /// Moves several trucks or drivers to one garage, as many as it has room for (in order);
    /// returns how many fit.
    pub fn move_many(&mut self, ids: &[String], garage: &str, cx: &mut Context<Self>) -> usize {
        // Check each against the save as it'd be after the ones before it.
        let mut document = (*self.preview()).clone();
        let fitting: Vec<String> = ids
            .iter()
            .filter(|id| save::move_to_garage(&mut document, id, garage).is_ok())
            .cloned()
            .collect();
        if !fitting.is_empty() {
            self.change(cx, |pending, _| {
                for id in &fitting {
                    pending.garage_moves.push((id.clone(), garage.to_string()));
                }
            });
        }
        fitting.len()
    }

    /// Removes several things; those that can't go (see `can_remove`) stay. Returns how many go.
    pub fn remove_many(&mut self, removals: Vec<save::Removal>, cx: &mut Context<Self>) -> usize {
        let mut document = (*self.preview()).clone();
        let going: Vec<save::Removal> = removals
            .into_iter()
            .filter(|removal| save::remove(&mut document, removal).is_ok())
            .collect();
        let count = going.len();
        if count > 0 {
            self.change(cx, |pending, _| {
                for removal in going {
                    if !pending.removed.contains(&removal) {
                        pending.removed.push(removal);
                    }
                }
            });
        }
        count
    }

    /// Changes the player's day (rest, the police record, cargo damage, the clock, the trailer).
    pub fn edit_player(&mut self, edit: save::PlayerEdit, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending
                .player_edits
                .retain(|earlier| !earlier.same_kind(&edit));
            pending.player_edits.push(edit);
        });
    }

    /// Whether the player can pull one of the company's trailers.
    pub fn can_take_trailer(&self, trailer: &str) -> Result<(), save::PlayerProblem> {
        save::can_take_trailer(&self.preview(), trailer)
    }

    /// Whether the game can be asked for a quick travel when the save loads.
    pub fn can_travel(&self) -> Result<(), save::PlayerProblem> {
        save::can_travel(&self.preview())
    }

    /// Whether a quick travel is asked for when the save loads.
    pub fn quick_travel(&self) -> bool {
        self.pending.quick_travel
    }

    /// Asks the game for a free quick travel when the save loads (or stops asking): the player
    /// picks the city in the game (see `save::schedule_quick_travel`).
    pub fn set_quick_travel(&mut self, on: bool, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.quick_travel = on;
            if on {
                pending.move_to = None;
            }
        });
    }

    /// Changes one truck or trailer (cargo, weight, countries, fuel, badge).
    pub fn edit_vehicle(&mut self, edit: save::VehicleEdit, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending
                .vehicle_edits
                .retain(|earlier| !earlier.same_kind(&edit));
            pending.vehicle_edits.push(edit);
        });
    }

    /// Changes parts of a vehicle (`VehicleEdit::Accessory`), as one step of Undo. A slot put back
    /// to the part it has on disk is no change.
    pub fn edit_accessories(&mut self, edits: Vec<save::VehicleEdit>, cx: &mut Context<Self>) {
        self.change(cx, |pending, session| {
            for edit in edits {
                pending
                    .vehicle_edits
                    .retain(|earlier| !earlier.same_kind(&edit));
                let save::VehicleEdit::Accessory {
                    vehicle,
                    slot,
                    part,
                } = &edit
                else {
                    continue;
                };
                // With another truck's parts on it, or a vehicle added here, what's on disk isn't
                // what the change is made to.
                let has_outfit = pending.vehicle_edits.iter().any(|earlier| {
                    matches!(earlier, save::VehicleEdit::Outfit { .. })
                        && earlier.vehicle() == vehicle
                });
                let on_disk = &session.loaded.game;
                let is_as_saved = !has_outfit
                    && on_disk.unit(vehicle).is_some()
                    && save::slot_part(on_disk, vehicle, slot).as_deref()
                        == part.as_ref().map(|part| part.data_path.as_str());
                if !is_as_saved {
                    pending.vehicle_edits.push(edit);
                }
            }
        });
    }

    /// Puts an outfit on every one of these that can wear it, as one step of Undo. What was changed
    /// on them before gives way to it. Returns how many wear it now.
    pub fn wear_outfit(
        &mut self,
        vehicles: &[String],
        outfit: &Arc<save::Outfit>,
        cx: &mut Context<Self>,
    ) -> usize {
        let preview = self.preview();
        let able: Vec<&String> = vehicles
            .iter()
            .filter(|vehicle| save::can_wear(&preview, vehicle, outfit).is_ok())
            .collect();
        self.change(cx, |pending, _| {
            for vehicle in &able {
                pending.vehicle_edits.retain(|earlier| {
                    earlier.vehicle() != vehicle.as_str() || !earlier.is_part_of_outfit()
                });
                pending.vehicle_edits.push(save::VehicleEdit::Outfit {
                    vehicle: (*vehicle).clone(),
                    outfit: outfit.clone(),
                });
            }
        });
        able.len()
    }

    /// A trailer's cargo, own weight and allowed countries, as they'll be after saving.
    pub fn trailer_load(&self, trailer: &str) -> Option<save::TrailerLoad> {
        save::trailer_load(&self.preview(), trailer)
    }

    /// Whether a truck has a badge, as it'll be after saving.
    pub fn has_badge(&self, vehicle: &str) -> bool {
        save::badge(&self.preview(), vehicle).is_some()
    }

    /// How many road pieces are discovered: (on disk, after saving).
    pub fn discovered_roads(&self) -> (usize, usize) {
        (
            save::discovered_roads(&self.loaded.game),
            save::discovered_roads(&self.preview()),
        )
    }

    /// Forgets every road driven.
    pub fn forget_roads(&mut self, cx: &mut Context<Self>) {
        // None driven on disk: forgetting them is no change (an earlier Discover is dropped).
        let is_as_saved = save::discovered_roads(&self.loaded.game) == 0;
        self.change(cx, |pending, _| {
            pending.roads = (!is_as_saved).then_some(RoadsChange::Forget)
        });
    }

    /// Marks every road and junction on the map (`ids`, from the game's map) as driven.
    pub fn discover_roads(&mut self, ids: Arc<Vec<u64>>, cx: &mut Context<Self>) {
        // Every one already driven on disk: no change (an earlier Forget is dropped), so the save
        // isn't counted as changed with nothing to show.
        let saved: std::collections::HashSet<u64> = self
            .loaded
            .game
            .first_of_kind("economy")
            .map(|economy| {
                economy
                    .items("discovered_items")
                    .iter()
                    .filter_map(|id| id.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        let is_as_saved = ids.iter().all(|id| saved.contains(id));
        self.change(cx, |pending, _| {
            pending.roads = (!is_as_saved).then_some(RoadsChange::DiscoverAll(ids))
        });
    }

    /// The trucks and drivers asked to move that end up in another garage than on disk: (id,
    /// garage on disk, garage after saving), in the order asked, each once.
    fn moved(&self) -> Vec<(String, String, String)> {
        if self.pending.garage_moves.is_empty() {
            return Vec::new();
        }
        let preview = self.preview();
        let mut moved: Vec<(String, String, String)> = Vec::new();
        for (id, _) in &self.pending.garage_moves {
            if moved.iter().any(|(seen, _, _)| seen == id) {
                continue;
            }
            // On disk, or for a driver added since, the garage it was added to.
            let from = save::garage_of(&self.loaded.game, id)
                .or_else(|| {
                    let hire = self.pending.hired.iter().find(|hire| &hire.driver == id);
                    hire.map(|hire| hire.garage.clone())
                })
                .unwrap_or_default();
            let to = save::garage_of(&preview, id).unwrap_or_default();
            if from != to {
                moved.push((id.clone(), from, to));
            }
        }
        moved
    }

    /// The garages a truck or trailer could be copied into, as the save will be after the changes
    /// so far, or why it can't be copied.
    pub fn copy_targets(&self, id: &str) -> Result<Vec<String>, save::VehicleCopyProblem> {
        save::copy_targets(&self.preview(), id)
    }

    /// The garages a truck could be bought into (a free truck slot), as the save will be after the
    /// changes so far.
    pub fn buy_targets(&self) -> Vec<String> {
        save::buy_targets(&self.preview())
    }

    /// The garages a trailer could be bought into (fewer trailers than truck slots), as the save
    /// will be after the changes so far.
    pub fn trailer_targets(&self) -> Vec<String> {
        save::trailer_targets(&self.preview())
    }

    /// Buys a dealer's trailer into a garage when saving (Undo takes it back).
    pub fn buy_trailer(&mut self, trailer: BoughtTrailer, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending.added.push(Addition::Trailer(trailer));
        });
    }

    /// Buys a dealer's truck into a garage when saving (Undo takes it back).
    pub fn buy_truck(&mut self, truck: BoughtTruck, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.added.push(Addition::Truck(truck)));
    }

    /// Buys several dealer's trucks at once (Fill with trucks), as one change.
    pub fn buy_trucks(&mut self, trucks: Vec<BoughtTruck>, cx: &mut Context<Self>) {
        if trucks.is_empty() {
            return;
        }
        self.change(cx, |pending, _| {
            pending
                .added
                .extend(trucks.into_iter().map(Addition::Truck));
        });
    }

    /// Adds a coach from the coach dealer when saving (Undo takes it back).
    pub fn buy_coach(&mut self, coach: BoughtTruck, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| pending.added.push(Addition::Coach(coach)));
    }

    /// Copies one of the player's coaches when saving (Undo takes it back).
    pub fn copy_coach(&mut self, id: &str, plates: Vec<String>, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending
                .added
                .push(Addition::CopyCoach(id.to_string(), plates));
        });
    }

    /// Copies a truck or trailer into a garage when saving (Undo takes it back).
    pub fn copy_vehicle(
        &mut self,
        id: &str,
        garage: &str,
        plates: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        self.change(cx, |pending, _| {
            pending
                .added
                .push(Addition::Copy(id.to_string(), garage.to_string(), plates));
        });
    }

    /// Moves a truck or driver, with the rest of its slot, to another garage.
    pub fn move_to_garage(&mut self, id: &str, garage: &str, cx: &mut Context<Self>) {
        self.change(cx, |pending, _| {
            pending
                .garage_moves
                .push((id.to_string(), garage.to_string()));
        });
    }

    /// Makes every owned garage large; with `buy_all`, buys every garage too.
    pub fn upgrade_garages(&mut self, buy_all: bool, cx: &mut Context<Self>) {
        self.change(cx, |pending, this| {
            for garage in &this.saved_garages {
                let can_buy = buy_all && this.is_game_city(&garage.city);
                if !garage.is_large() && (garage.is_owned || can_buy) {
                    pending.upgraded_garages.insert(garage.id.clone());
                }
            }
        });
    }

    /// Every change, described for people.
    pub fn changes(&self, cx: &App) -> Vec<Change> {
        let (before, after) = (&self.saved_career, &self.pending.career);
        let currency = self.game.currency_symbol();
        let money = |amount: i64| format!("{currency} {}", thousands(amount));
        let mut changes = Vec::new();
        // Under `subject`, `what` went from `before` to `after` (nothing when they're the same).
        let mut add = |subject: &SharedString,
                       what: SharedString,
                       before: SharedString,
                       after: SharedString| {
            if before != after {
                changes.push(Change {
                    subject: subject.clone(),
                    what,
                    before,
                    after,
                });
            }
        };
        // Headings for what isn't one truck, driver or garage.
        let career = t!(cx, "change-career");
        let your_day = t!(cx, "day-section");
        let you = t!(cx, "change-you");
        let company = t!(cx, "company-section");
        let map = t!(cx, "page-map");
        let jobs = t!(cx, "page-jobs");
        let all_data = t!(cx, "page-all-data");
        // A truck or trailer by model and plate, a driver by hometown, a garage by city.
        // Vehicles added in this session aren't in the save as loaded: those are named as the
        // save will be (only looked up when needed, since it builds the preview's list).
        let added_vehicles = std::cell::OnceCell::new();
        let vehicle_subject = |id: &str| -> SharedString {
            let vehicle = self.saved_vehicles.iter().find(|v| v.id == id).or_else(|| {
                added_vehicles
                    .get_or_init(|| save::vehicles(&self.preview()))
                    .iter()
                    .find(|v| v.id == id)
            });
            match vehicle {
                Some(vehicle) => {
                    let model = crate::game_data::model_name(cx, vehicle).unwrap_or_default();
                    t!(
                        cx,
                        "move-what-truck",
                        model = model,
                        plate = vehicle.plate.clone()
                    )
                }
                None => id.to_string().into(),
            }
        };
        // A driver added in this session isn't in the save as loaded: named as the save will be.
        let added_drivers = std::cell::OnceCell::new();
        let driver_subject = |id: &str| -> SharedString {
            let hometown = self
                .saved_drivers
                .iter()
                .find(|driver| driver.id == id)
                .or_else(|| {
                    added_drivers
                        .get_or_init(|| save::drivers(&self.preview()))
                        .iter()
                        .find(|driver| driver.id == id)
                })
                .map(|driver| crate::game_data::city_name(cx, &driver.hometown))
                .unwrap_or_default();
            t!(cx, "move-what-driver", city = hometown)
        };

        add(
            &career,
            t!(cx, "money"),
            money(before.money).into(),
            money(after.money).into(),
        );
        add(
            &career,
            t!(cx, "experience"),
            t!(
                cx,
                "experience-amount",
                amount = thousands(before.experience)
            ),
            t!(
                cx,
                "experience-amount",
                amount = thousands(after.experience)
            ),
        );
        if let (Some(old), Some(new)) = (before.coach_experience, after.coach_experience) {
            add(
                &career,
                t!(cx, "coach-experience"),
                t!(cx, "experience-amount", amount = thousands(old)),
                t!(cx, "experience-amount", amount = thousands(new)),
            );
        }
        for index in 0..before.skills.levels().len() {
            add(
                &career,
                skill_name(cx, index),
                t!(cx, "skill-level", level = before.skills.levels()[index].1),
                t!(cx, "skill-level", level = after.skills.levels()[index].1),
            );
        }
        if let (Some(old), Some(new)) = (before.coach_skills, after.coach_skills) {
            for index in 0..old.levels().len() {
                add(
                    &career,
                    coach_skill_name(cx, index),
                    t!(cx, "skill-level", level = old.levels()[index].1),
                    t!(cx, "skill-level", level = new.levels()[index].1),
                );
            }
        }
        add(
            &career,
            t!(cx, "adr", game = crate::labels::current_game_key(cx)),
            adr_summary(cx, before.skills.adr),
            adr_summary(cx, after.skills.adr),
        );
        add(
            &career,
            t!(cx, "hq"),
            game_data::city_name(cx, &before.hq_city).into(),
            game_data::city_name(cx, &after.hq_city).into(),
        );
        // A vehicle panel's edits (plate, odometer, repairs) read like the panel; each part's wear
        // once, however many wheels it has.
        let mut described_wear: std::collections::HashSet<(&str, &str)> =
            std::collections::HashSet::new();
        for (path, text) in &self.pending.raw_edits {
            if let Some((subject, what, old, new)) = self.describe_vehicle_field(cx, path, text) {
                if VEHICLE_WEAR_FIELDS.contains(&path.field.as_str())
                    && !described_wear.insert((path.unit.as_str(), path.field.as_str()))
                {
                    continue;
                }
                add(&subject, what, old, new);
                continue;
            }
            let before = self
                .loaded
                .game
                .unit(&path.unit)
                .and_then(|unit| unit.get(&path.field))
                .and_then(|value| match path.index {
                    None => value.as_single().map(str::to_string),
                    Some(index) => value.items().get(index).cloned(),
                })
                .unwrap_or_default();
            let kind = self
                .loaded
                .game
                .unit(&path.unit)
                .map(|unit| unit.kind.clone())
                .unwrap_or_default();
            add(
                &all_data,
                format!("{kind} › {}", path.field_name()).into(),
                before.into(),
                text.clone().into(),
            );
        }
        // Edits made as text: a list made longer or shorter by its items' count, a value as it's
        // written; `info.sii`'s and `profile.sii`'s under their file's name.
        for ((file, path), edit) in &self.pending.file_edits {
            let document = match file {
                SaveFile::Game => Some(&self.loaded.game),
                SaveFile::Info => self.loaded.info.as_ref(),
                SaveFile::Profile => self.profile_file.as_ref(),
            };
            let kind = document
                .and_then(|document| document.unit(&path.unit))
                .map(|unit| unit.kind.clone())
                .unwrap_or_default();
            let (before, after): (SharedString, SharedString) = match edit {
                FileEdit::Value(text) => (
                    document
                        .and_then(|document| path.read(document))
                        .unwrap_or_default()
                        .into(),
                    text.clone().into(),
                ),
                FileEdit::Items(items) => {
                    let count = document
                        .and_then(|document| document.unit(&path.unit))
                        .map(|unit| unit.items(&path.field).len())
                        .unwrap_or(0);
                    (
                        t!(cx, "all-data-items", count = count),
                        t!(cx, "all-data-items", count = items.len()),
                    )
                }
            };
            let what = match file {
                SaveFile::Game => format!("{kind} › {}", path.field_name()),
                _ => format!("{} › {kind} › {}", file.name(), path.field_name()),
            };
            add(&all_data, what.into(), before, after);
        }
        for job in &self.pending.new_jobs {
            let city = |token: &str| crate::game_data::city_name(cx, token);
            add(
                &jobs,
                t!(cx, "new-job"),
                t!(cx, "new-job-before"),
                t!(
                    cx,
                    "new-job-after",
                    cargo = crate::game_data::cargo_name(cx, &job.cargo),
                    from = city(&job.from_city),
                    to = city(&job.to_city)
                ),
            );
        }
        if self.pending.open_online_dealer {
            add(
                &map,
                t!(cx, "buy-online"),
                t!(cx, "buy-online-locked"),
                t!(cx, "buy-online-unlocked"),
            );
        }
        if !self.pending.visited_viewpoints.is_empty()
            || !self.pending.forgotten_viewpoints.is_empty()
        {
            let count = self.game_viewpoints.len();
            add(
                &map,
                t!(cx, "gallery-viewpoints"),
                t!(
                    cx,
                    "gallery-visited-of",
                    visited = self.viewpoints_visited(&self.loaded.game),
                    count = count
                ),
                t!(
                    cx,
                    "gallery-visited-of",
                    visited = self.viewpoints_visited(&self.preview()),
                    count = count
                ),
            );
        }
        if self.pending.saved_colours.is_some() {
            // Saved colours with any colour in them.
            let count = |colours: Vec<save::SavedColour>| {
                colours
                    .iter()
                    .filter(|saved| saved.iter().any(Option::is_some))
                    .count()
            };
            add(
                &company,
                t!(cx, "saved-colours"),
                t!(
                    cx,
                    "saved-colours-count",
                    count = count(save::saved_colours(&self.loaded.game))
                ),
                t!(
                    cx,
                    "saved-colours-count",
                    count = count(self.saved_colours())
                ),
            );
        }
        if self.pending.coach.count() > 0
            && let (Some(saved), Some(after)) =
                (save::coach_stats(&self.loaded.game), self.coach_stats())
        {
            let coaches = t!(cx, "coach-services");
            let percent = |satisfaction: Option<f32>| -> SharedString {
                t!(
                    cx,
                    "percent",
                    amount = (satisfaction.unwrap_or(0.0) * 100.0).round() as i64
                )
            };
            let stops = |stats: &save::CoachStats| {
                t!(
                    cx,
                    "coach-stops-found",
                    found = stats.stops_found,
                    count = stats.stops_total
                )
            };
            add(
                &coaches,
                t!(cx, "coach-passengers"),
                thousands(saved.passengers).into(),
                thousands(after.passengers).into(),
            );
            add(
                &coaches,
                t!(cx, "coach-average-satisfaction"),
                percent(saved.average_satisfaction),
                percent(after.average_satisfaction),
            );
            add(
                &coaches,
                t!(cx, "coach-distance"),
                crate::units::distance(cx, self.game(), saved.distance_km),
                crate::units::distance(cx, self.game(), after.distance_km),
            );
            add(
                &coaches,
                t!(cx, "coach-stops"),
                stops(&saved),
                stops(&after),
            );
        }
        if self.visits_changed() {
            // How many cities are visited, of how many, before and after.
            let summary = |cities: Vec<save::City>| {
                let visited = cities.iter().filter(|city| city.visits > 0).count();
                t!(cx, "map-summary", visited = visited, count = cities.len())
            };
            add(
                &map,
                t!(cx, "change-cities"),
                summary(self.known_cities(&self.loaded.game)),
                summary(self.cities()),
            );
        }
        for (place, what) in [
            (Place::Dealer, t!(cx, "map-dealers")),
            (Place::Recruitment, t!(cx, "map-recruitments")),
        ] {
            if !self.places_changed(place) {
                continue;
            }
            let saved: BTreeSet<String> = save::unlocked(&self.loaded.game, place)
                .into_iter()
                .collect();
            let after = self.unlocked(place);
            // Counted as the Map page counts them: only where the game has one, of how many.
            match self.place_cities(place, cx) {
                Some(cities) => add(
                    &map,
                    what,
                    t!(
                        cx,
                        "map-unlocked-of",
                        unlocked = saved.intersection(&cities).count(),
                        count = cities.len()
                    ),
                    t!(
                        cx,
                        "map-unlocked-of",
                        unlocked = after.intersection(&cities).count(),
                        count = cities.len()
                    ),
                ),
                None => add(
                    &map,
                    what,
                    t!(cx, "map-unlocked-count", count = saved.len()),
                    t!(cx, "map-unlocked-count", count = after.len()),
                ),
            }
        }
        if !self.pending.maxed_drivers.is_empty() {
            add(
                &company,
                t!(cx, "page-drivers"),
                t!(cx, "garages-before"),
                t!(
                    cx,
                    "drivers-maxed",
                    count = self.pending.maxed_drivers.len()
                ),
            );
        }
        if !self.pending.upgraded_garages.is_empty() {
            let (bought, upgraded): (Vec<&Garage>, Vec<&Garage>) = self
                .saved_garages
                .iter()
                .filter(|g| self.pending.upgraded_garages.contains(&g.id))
                .partition(|g| !g.is_owned);
            add(
                &company,
                t!(cx, "garages"),
                t!(cx, "garages-before"),
                t!(
                    cx,
                    "garages-after",
                    bought = bought.len(),
                    upgraded = upgraded.len()
                ),
            );
        }
        // Each truck or driver moved: under it, from which garage to which.
        for (id, from, to) in self.moved() {
            let subject = if self.saved_vehicles.iter().any(|v| v.id == id) {
                vehicle_subject(&id)
            } else {
                driver_subject(&id)
            };
            let city = |garage: &str| {
                crate::game_data::city_name(cx, garage.strip_prefix("garage.").unwrap_or(garage))
            };
            add(
                &subject,
                t!(cx, "column-garage"),
                city(&from).into(),
                city(&to).into(),
            );
        }
        // Each truck or trailer added: a line under it (a copy under what it's a copy of, which
        // may itself have been added just before), saying where it goes.
        for (addition, count) in self.added_groups() {
            // Where it goes: a garage's city, or the player's coaches.
            let place: SharedString = match addition.garage() {
                Some(garage) => crate::game_data::city_name(
                    cx,
                    garage.strip_prefix("garage.").unwrap_or(garage),
                )
                .into(),
                None => t!(cx, "coach-change-after"),
            };
            let (subject, what): (SharedString, SharedString) = match addition {
                Addition::Copy(id, _, _) | Addition::CopyCoach(id, _) => {
                    (vehicle_subject(id), t!(cx, "copy-change"))
                }
                Addition::Coach(coach) => (
                    crate::game_data::model_name_by_id(cx, &coach.model).into(),
                    t!(cx, "buy-coach-change"),
                ),
                Addition::Truck(truck) => (
                    crate::game_data::model_name_by_id(cx, &truck.model).into(),
                    t!(cx, "buy-change"),
                ),
                Addition::Trailer(trailer) => (
                    crate::game_data::trailer_name(cx, &trailer.model, &trailer.body_type).into(),
                    t!(cx, "buy-trailer-change"),
                ),
            };
            // Several alike into one garage: how many, and where.
            let after = if count > 1 {
                t!(cx, "buy-change-many", count = count, place = place)
            } else {
                place
            };
            add(&subject, what, t!(cx, "copy-change-before"), after);
        }
        // Drivers added: a line under each garage that gets some.
        for (garage, count) in self.hired_by_garage() {
            let subject = t!(
                cx,
                "detail-garage-in",
                city = crate::game_data::city_name(
                    cx,
                    garage.strip_prefix("garage.").unwrap_or(&garage)
                )
            );
            add(
                &subject,
                t!(cx, "hire-change"),
                t!(cx, "copy-change-before"),
                t!(cx, "hire-change-after", count = count),
            );
        }
        // Each truck, trailer, driver or garage taken out: one line under it.
        for removal in &self.pending.removed {
            let subject: SharedString = match removal {
                save::Removal::Truck(id) | save::Removal::Trailer(id) => vehicle_subject(id),
                save::Removal::Driver(id) => driver_subject(id),
                save::Removal::Garage(id) => t!(
                    cx,
                    "detail-garage-in",
                    city =
                        crate::game_data::city_name(cx, id.strip_prefix("garage.").unwrap_or(id))
                ),
            };
            add(
                &subject,
                SharedString::default(),
                t!(cx, "removal-before"),
                t!(cx, "removal-after"),
            );
        }
        for edit in &self.pending.vehicle_edits {
            let id = edit.vehicle();
            let subject = vehicle_subject(id);
            let saved = save::trailer_load(&self.loaded.game, id);
            let weight = |kg: f64| crate::units::weight(cx, self.game(), kg);
            let (what, before, after) = match edit {
                save::VehicleEdit::CargoMass { kg, .. } => (
                    t!(cx, "trailer-cargo"),
                    weight(saved.as_ref().map_or(0.0, |l| l.cargo_kg)),
                    weight(*kg),
                ),
                save::VehicleEdit::EmptyMass { kg, .. } => (
                    t!(cx, "trailer-empty-weight"),
                    weight(saved.as_ref().map_or(0.0, |l| l.empty_kg)),
                    weight(*kg),
                ),
                save::VehicleEdit::Unrestrict { .. } => (
                    t!(
                        cx,
                        "trailer-countries",
                        game = crate::labels::current_game_key(cx)
                    ),
                    t!(
                        cx,
                        "edit-restricted",
                        game = crate::labels::current_game_key(cx)
                    ),
                    t!(cx, "edit-unrestricted"),
                ),
                save::VehicleEdit::Fuel { ratio, .. } => {
                    let saved_ratio = self
                        .saved_vehicles
                        .iter()
                        .find(|v| v.id == id)
                        .and_then(|v| v.fuel)
                        .unwrap_or(0.0);
                    (
                        t!(cx, "column-fuel"),
                        t!(
                            cx,
                            "percent",
                            amount = (f64::from(saved_ratio) * 100.0).round() as i64
                        ),
                        t!(cx, "percent", amount = (ratio * 100.0).round() as i64),
                    )
                }
                save::VehicleEdit::RemoveBadge { .. } => (
                    t!(cx, "truck-badge"),
                    t!(cx, "change-on"),
                    t!(cx, "removal-after"),
                ),
                save::VehicleEdit::PaintColour { colour, linear, .. } => {
                    let saved = save::vehicle_paint(&self.loaded.game, id)
                        .and_then(|paint| paint.colour(*colour))
                        .map(|saved| colour_text(save::to_display(saved)))
                        .unwrap_or_default();
                    (
                        paint_colour_label(cx, *colour),
                        saved.into(),
                        colour_text(save::to_display(*linear)).into(),
                    )
                }
                save::VehicleEdit::PaintJob { job, .. } => {
                    let saved = save::vehicle_paint(&self.loaded.game, id)
                        .map(|paint| crate::game_data::paint_job_name(cx, &paint.data_path))
                        .unwrap_or_default();
                    (
                        t!(cx, "paint-job"),
                        saved.into(),
                        crate::game_data::paint_job_name(cx, &job.data_path).into(),
                    )
                }
                save::VehicleEdit::Accessory { slot, part, .. } => {
                    let name = |path: Option<String>| match path {
                        Some(path) => crate::game_data::accessory_name(cx, &path).into(),
                        None => t!(cx, "parts-none"),
                    };
                    let before = save::slot_part(&self.loaded.game, id, slot);
                    let after = part.as_ref().map(|part| part.data_path.clone());
                    let (mut was, mut is) = (name(before.clone()), name(after.clone()));
                    if was == is {
                        // Parts can share a name; their files tell them apart.
                        let file = |path: Option<String>| {
                            let path = path.unwrap_or_default();
                            let file = path.rsplit('/').next().unwrap_or_default();
                            file.trim_end_matches(".sii").to_string()
                        };
                        was = format!("{was} ({})", file(before)).into();
                        is = format!("{is} ({})", file(after)).into();
                    }
                    (
                        crate::labels::part_area_name(cx, crate::labels::part_area(slot)),
                        was,
                        is,
                    )
                }
                save::VehicleEdit::Outfit { .. } => (
                    t!(cx, "outfit-change"),
                    t!(cx, "outfit-before"),
                    t!(cx, "outfit-after"),
                ),
                save::VehicleEdit::Part {
                    part, data_path, ..
                } => {
                    let saved = save::vehicle_part(&self.loaded.game, id, part)
                        .map(|(_, path)| crate::game_data::part_name(cx, &path))
                        .unwrap_or_default();
                    let what = if part == "engine" {
                        t!(cx, "truck-engine")
                    } else {
                        t!(cx, "truck-transmission")
                    };
                    (
                        what,
                        saved.into(),
                        crate::game_data::part_name(cx, data_path).into(),
                    )
                }
            };
            add(&subject, what, before, after);
        }
        let vehicle_name = vehicle_subject;
        if let Some(truck) = &self.pending.drive_truck {
            let before = save::own_truck(&self.loaded.game)
                .map(|id| vehicle_name(&id))
                .unwrap_or_default();
            add(&you, t!(cx, "player-truck"), before, vehicle_name(truck));
        }
        if let Some((to, from)) = &self.pending.move_to {
            let place = |position: &save::Position| -> SharedString {
                match &position.city {
                    Some(city) => crate::game_data::city_name(cx, city).into(),
                    None => t!(cx, "player-position-somewhere"),
                }
            };
            let before = save::position(&self.loaded.game)
                .map(|position| place(&position))
                .unwrap_or_default();
            add(
                &you,
                t!(cx, "player-position"),
                before,
                t!(cx, "player-position-from", place = place(to), save = from),
            );
        }
        let saved = &self.loaded.game;
        for edit in &self.pending.player_edits {
            let (what, before, after) = match edit {
                save::PlayerEdit::Rest => (
                    t!(cx, "day-rest-what"),
                    crate::labels::duration(cx, save::minutes_since_break(saved).unwrap_or(0)),
                    t!(cx, "day-rested"),
                ),
                save::PlayerEdit::ClearOffences => {
                    let (count, fines) = save::offences(saved);
                    (
                        t!(cx, "day-record"),
                        t!(
                            cx,
                            "day-record-summary",
                            count = count,
                            amount = crate::format::thousands(fines)
                        ),
                        t!(cx, "day-record-clear"),
                    )
                }
                save::PlayerEdit::RepairCargo => (
                    t!(cx, "day-cargo-damage"),
                    t!(
                        cx,
                        "percent",
                        amount = (save::cargo_damage(saved).unwrap_or(0.0) * 100.0).round() as i64
                    ),
                    t!(cx, "percent", amount = 0),
                ),
                save::PlayerEdit::SkipTo { hour } => {
                    let (day, minutes) = save::time_of_day(saved).unwrap_or((0, 0));
                    let later_day = if *hour * 60 > minutes {
                        day
                    } else {
                        (day + 1) % 7
                    };
                    (
                        t!(cx, "day-time"),
                        crate::labels::day_time(cx, day, minutes),
                        crate::labels::day_time(cx, later_day, hour * 60),
                    )
                }
                save::PlayerEdit::TakeTrailer { trailer } => (
                    t!(cx, "player-trailer"),
                    save::own_trailer(saved)
                        .map(|id| vehicle_name(&id))
                        .unwrap_or_else(|| t!(cx, "player-trailer-none")),
                    vehicle_name(trailer),
                ),
            };
            let subject = if matches!(edit, save::PlayerEdit::TakeTrailer { .. }) {
                &you
            } else {
                &your_day
            };
            add(subject, what, before, after);
        }
        if self.pending.quick_travel {
            let before = save::position(&self.loaded.game)
                .and_then(|position| position.city)
                .map(|city| SharedString::from(crate::game_data::city_name(cx, &city)))
                .unwrap_or_else(|| t!(cx, "player-position-somewhere"));
            add(
                &you,
                t!(cx, "player-position"),
                before,
                t!(cx, "player-quick-travel-after"),
            );
        }
        if self.pending.roads.is_some() {
            let (saved, after) = self.discovered_roads();
            add(
                &map,
                t!(cx, "roads-what"),
                t!(
                    cx,
                    "roads-count",
                    count = saved,
                    amount = crate::format::thousands(saved as i64)
                ),
                if after == 0 {
                    t!(cx, "roads-none")
                } else {
                    t!(
                        cx,
                        "roads-count",
                        count = after,
                        amount = crate::format::thousands(after as i64)
                    )
                },
            );
        }
        if let Some((company, city)) = &self.pending.redirect_job {
            let place = |company: &str, city: &str| {
                t!(
                    cx,
                    "job-place",
                    company = crate::game_data::company_name(cx, company),
                    city = crate::game_data::city_name(cx, city)
                )
            };
            let before = save::current_job(&self.loaded.game)
                .map(|job| place(&job.to_company, &job.to_city))
                .unwrap_or_default();
            add(
                &jobs,
                t!(cx, "current-job-destination"),
                before,
                place(company, city),
            );
        }
        if self.pending.cancel_job || self.pending.remove_job_deadline {
            let saved = save::current_job(&self.loaded.game);
            let before = saved
                .map(|job| {
                    t!(
                        cx,
                        "current-job-summary",
                        cargo = crate::game_data::cargo_name(cx, &job.cargo),
                        city = crate::game_data::city_name(cx, &job.to_city)
                    )
                })
                .unwrap_or_default();
            if self.pending.remove_job_deadline {
                add(
                    &jobs,
                    t!(cx, "current-job"),
                    before.clone(),
                    t!(cx, "current-job-no-deadline"),
                );
            }
            if self.pending.cancel_job {
                add(
                    &jobs,
                    t!(cx, "current-job"),
                    before,
                    t!(cx, "current-job-cancelled"),
                );
            }
        }
        if let Some(name) = &self.pending.profile_name {
            let before = self
                .profile_file
                .as_ref()
                .and_then(save::profile_name)
                .unwrap_or_default();
            add(
                &company,
                t!(cx, "profile-name"),
                before.into(),
                name.clone().into(),
            );
        }
        if let Some(name) = &self.pending.company_name {
            let before = self
                .profile_file
                .as_ref()
                .and_then(save::company_name)
                .unwrap_or_default();
            add(
                &company,
                t!(cx, "company-name"),
                before.into(),
                name.clone().into(),
            );
        }
        if self.pending.keep_offers {
            add(
                &jobs,
                t!(cx, "jobs-offers"),
                t!(cx, "garages-before"),
                t!(cx, "jobs-kept-week"),
            );
        }
        if !self.pending.refueled.is_empty() {
            add(
                &company,
                t!(cx, "fuel"),
                t!(cx, "fuel-before"),
                t!(cx, "fuel-after", count = self.pending.refueled.len()),
            );
        }
        if !self.pending.repaired.is_empty() {
            add(
                &company,
                t!(cx, "repairs"),
                t!(cx, "repairs-before"),
                t!(cx, "repairs-after", count = self.pending.repaired.len()),
            );
        }
        changes
    }

    /// Drops every change. One step of Undo brings them back.
    pub fn discard(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |pending, this| {
            *pending = Pending::none(this.saved_career.clone());
        });
    }

    /// The slot as it would be saved: the loaded save with every change applied.
    pub fn prepared(&self) -> save::Result<LoadedSlot> {
        let mut slot = self.loaded.clone();
        // Lists edited as text, then All data edits (which may change an item of one), first, so
        // the typed changes (which name exactly what they change) win.
        for ((file, path), edit) in &self.pending.file_edits {
            if *file == SaveFile::Game {
                edit.apply(path, &mut slot.game);
            }
        }
        for (path, text) in &self.pending.raw_edits {
            path.apply(&mut slot.game, text);
        }
        self.pending
            .career
            .write_changes(&self.saved_career, &mut slot.game)?;
        for id in &self.pending.repaired {
            save::repair(&mut slot.game, id, false);
        }
        for id in &self.pending.refueled {
            save::refuel(&mut slot.game, id);
        }
        for id in &self.pending.upgraded_garages {
            save::upgrade_garage(&mut slot.game, id);
        }
        for id in &self.pending.maxed_drivers {
            save::max_driver(&mut slot.game, id);
        }
        for (id, garage) in &self.pending.garage_moves {
            // A move that no longer fits (an earlier one took the slot) is skipped; the page
            // only offers moves that fit the preview, which this builds.
            let _ = save::move_to_garage(&mut slot.game, id, garage);
        }
        // After the moves (an addition goes where there's room once they're done), before the
        // vehicle edits (an edit made to an added truck finds it); in the order asked.
        for addition in &self.pending.added {
            // One that no longer fits (an earlier change took the room) is skipped; the panels
            // only offer garages with room in the preview, which this builds.
            match addition {
                Addition::Copy(id, garage, plates) => {
                    let _ = save::copy_vehicle(&mut slot.game, id, garage, plates);
                }
                Addition::Truck(truck) => {
                    let _ = save::buy_truck(
                        &mut slot.game,
                        &truck.accessories,
                        &truck.garage,
                        &truck.plates,
                    );
                }
                Addition::Trailer(trailer) => {
                    let _ = save::buy_trailer(
                        &mut slot.game,
                        &trailer.units,
                        &trailer.definitions,
                        &trailer.garage,
                        &trailer.plates,
                    );
                }
                Addition::Coach(coach) => {
                    let _ = save::buy_coach(&mut slot.game, &coach.accessories, &coach.plates);
                }
                Addition::CopyCoach(id, plates) => {
                    let _ = save::copy_coach(&mut slot.game, id, plates);
                }
            }
        }
        // Drivers after the trucks, so one added for a new truck takes its slot. One that no
        // longer fits is skipped, like an addition.
        for hire in &self.pending.hired {
            let _ = match &hire.truck {
                Some(truck) => save::hire_driver_for_truck(&mut slot.game, &hire.driver, truck),
                None => save::hire_driver(&mut slot.game, &hire.driver, &hire.garage),
            };
        }
        // A move asked of a driver added above had no slot to move when the moves ran: now it has.
        // (A move already done is refused as "already there", so nothing moves twice.)
        for (id, garage) in &self.pending.garage_moves {
            if self.pending.hired.iter().any(|hire| &hire.driver == id) {
                let _ = save::move_to_garage(&mut slot.game, id, garage);
            }
        }
        for edit in &self.pending.vehicle_edits {
            save::apply_vehicle_edit(&mut slot.game, edit);
        }
        if let Some(truck) = &self.pending.drive_truck {
            let _ = save::drive_truck(&mut slot.game, truck);
        }
        if let Some((position, _)) = &self.pending.move_to {
            let _ = save::move_player(&mut slot.game, position);
        }
        if self.pending.quick_travel {
            let _ = save::schedule_quick_travel(&mut slot.game);
        }
        for edit in &self.pending.player_edits {
            save::apply_player_edit(&mut slot.game, edit);
        }
        for removal in &self.pending.removed {
            // One that no longer can (an earlier change took its place) is skipped; pages only
            // offer what the preview, built from this, allows.
            let _ = save::remove(&mut slot.game, removal);
        }
        if let Some((company, city)) = &self.pending.redirect_job {
            save::redirect_job(&mut slot.game, company, city);
        }
        if self.pending.remove_job_deadline {
            save::remove_job_deadline(&mut slot.game);
        }
        if self.pending.cancel_job {
            save::cancel_job(&mut slot.game);
        }
        if let Some(colours) = &self.pending.saved_colours {
            save::set_saved_colours(&mut slot.game, colours);
        }
        for job in &self.pending.new_jobs {
            save::add_job(&mut slot.game, job);
        }
        if !self.pending.visited_viewpoints.is_empty()
            || !self.pending.forgotten_viewpoints.is_empty()
        {
            let visit: Vec<u64> = self.pending.visited_viewpoints.iter().copied().collect();
            let forget: Vec<u64> = self.pending.forgotten_viewpoints.iter().copied().collect();
            save::set_viewpoints(&mut slot.game, &visit, &forget);
        }
        // The passengers first: setting satisfaction doesn't touch them.
        if let Some(total) = self.pending.coach.passengers {
            save::set_coach_passengers(&mut slot.game, total);
        }
        if self.pending.coach.perfect_satisfaction {
            save::perfect_satisfaction(&mut slot.game);
        }
        if self.pending.coach.discover_stops {
            save::discover_bus_stops(&mut slot.game);
        }
        if let Some(km) = self.pending.coach.distance_km {
            save::set_coach_distance(&mut slot.game, km);
        }
        let visited: Vec<String> = self.pending.visited_cities.iter().cloned().collect();
        save::visit_cities(&mut slot.game, &visited);
        if self.pending.visit_all_cities {
            // Every city the game counts; without the game's list, every city the save names.
            if self.game_cities.is_empty() {
                save::visit_all_cities(&mut slot.game, &[]);
            } else {
                save::visit_cities(&mut slot.game, &self.game_cities);
            }
        }
        let unvisited: Vec<String> = self.pending.unvisited_cities.iter().cloned().collect();
        save::unvisit_cities(&mut slot.game, &unvisited);
        if self.pending.keep_offers
            && let Some(now) = save::game_time(&slot.game)
        {
            save::extend_offers(&mut slot.game, now + KEEP_OFFERS_MINUTES);
        }
        for place in [Place::Dealer, Place::Recruitment] {
            let cities: Vec<String> = self.pending.unlocks(place).iter().cloned().collect();
            save::unlock(&mut slot.game, place, &cities);
            let cities: Vec<String> = self.pending.locks(place).iter().cloned().collect();
            save::lock(&mut slot.game, place, &cities);
        }
        // Buying trucks online, opened by Quick start whatever the career holds (issue #11).
        if self.pending.open_online_dealer {
            save::open_online_dealer(&mut slot.game);
        }
        // Screens the career has earned by what it now holds (an own truck or trailer, an unlocked
        // agency) open, as the game opens them when it sells or discovers one (`save::screens`).
        save::unlock_earned_screens(&mut slot.game);
        // The game reads a save as one tree from the economy; drop anything an edit cut off
        // (a cancelled job's units, a reference cleared in All data).
        save::drop_unreachable(&mut slot.game);
        if let Some(info) = &mut slot.info {
            save::update_info(info, &self.pending.career);
            // Edited as text after the editor's own update: what was typed is what's asked for.
            for ((file, path), edit) in &self.pending.file_edits {
                if *file == SaveFile::Info {
                    edit.apply(path, info);
                }
            }
        }
        match &self.pending.roads {
            Some(RoadsChange::Forget) => save::forget_roads(&mut slot.game, slot.info.as_mut()),
            Some(RoadsChange::DiscoverAll(ids)) => {
                save::discover_roads(&mut slot.game, ids, slot.info.as_mut());
            }
            None => {}
        }
        Ok(slot)
    }

    /// After a successful save: what was written is now what's on disk.
    /// `profile_written` says whether the profile file (the company's name) was written too; if
    /// it wasn't, that change stays pending.
    pub fn mark_saved(
        &mut self,
        written: LoadedSlot,
        profile_written: bool,
        cx: &mut Context<Self>,
    ) {
        self.saved_vehicles = save::vehicles(&written.game);
        self.saved_garages = save::garages(&written.game);
        self.saved_drivers = save::drivers(&written.game);
        self.loaded = written;
        self.forget_preview();
        self.saved_career = self.pending.career.clone();
        let unwritten_names = if profile_written {
            if let Some(profile) = self.prepared_profile() {
                self.profile_file = Some(profile);
            }
            (None, None, BTreeMap::new())
        } else {
            (
                self.pending.company_name.clone(),
                self.pending.profile_name.clone(),
                // The profile's edits made as text wait with the names.
                self.pending
                    .file_edits
                    .iter()
                    .filter(|((file, _), _)| *file == SaveFile::Profile)
                    .map(|(key, edit)| (key.clone(), edit.clone()))
                    .collect(),
            )
        };
        self.pending = Pending::none(self.saved_career.clone());
        (
            self.pending.company_name,
            self.pending.profile_name,
            self.pending.file_edits,
        ) = unwritten_names;
        // What's on disk changed under the history; undoing past a save would describe changes
        // against a save that no longer exists.
        self.undo.clear();
        self.redo.clear();
        self.is_saving = false;
        cx.notify();
    }

    /// After "Save as new slot": the session now edits the new slot, as written.
    pub fn moved_to(
        &mut self,
        dir: std::path::PathBuf,
        written: LoadedSlot,
        profile_written: bool,
        cx: &mut Context<Self>,
    ) {
        let folder = dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.slot = Slot {
            kind: folder
                .parse()
                .map(save::SlotKind::Manual)
                .unwrap_or(save::SlotKind::Other),
            info: written
                .info
                .as_ref()
                .map(save::SlotInfo::read)
                .unwrap_or_default(),
            modified: Some(std::time::SystemTime::now()),
            folder,
            dir,
        };
        self.mark_saved(written, profile_written, cx);
    }

    /// The profile's folder name, used to keep its backups apart.
    /// Whether the save has a coach career to edit: a game with coach services, and a save that
    /// has the coach career's fields.
    pub fn has_coach_career(&self) -> bool {
        self.game().has_coaches() && self.career().coach_experience.is_some()
    }

    pub fn profile_folder(&self) -> String {
        self.profile
            .dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "profile".to_string())
    }
}

/// Where a value is: a unit, a field, and for arrays the item.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FieldPath {
    pub unit: String,
    pub field: String,
    pub index: Option<usize>,
}

impl FieldPath {
    /// `money_account`, or `trucks[3]` for an array item.
    pub fn field_name(&self) -> String {
        match self.index {
            Some(index) => format!("{}[{index}]", self.field),
            None => self.field.clone(),
        }
    }

    /// The value at this path in a document, in its text form.
    pub fn read(&self, document: &sii::Document) -> Option<String> {
        let value = document.unit(&self.unit)?.get(&self.field)?;
        match self.index {
            None => value.as_single().map(str::to_string),
            Some(index) => value.items().get(index).cloned(),
        }
    }

    fn apply(&self, document: &mut sii::Document, text: &str) {
        let Some(mut unit) = document.unit_mut(&self.unit) else {
            return;
        };
        match self.index {
            None => unit.set(&self.field, sii::Value::single(text)),
            Some(index) => {
                let mut items = unit
                    .get(&self.field)
                    .map(|value| value.items().to_vec())
                    .unwrap_or_default();
                if let Some(item) = items.get_mut(index) {
                    *item = text.to_string();
                    unit.set(&self.field, sii::Value::Array(items));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AppContext as _, Entity, TestAppContext};
    use save::{Game, Location, Profile, Slot, SlotKind};

    use super::*;

    /// A tiny made-up save: a career and one worn truck.
    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: lyon\r\n}\r\n\r\n}\r\n";

    fn session(cx: &mut TestAppContext) -> Entity<Session> {
        session_of(SAVE, cx)
    }

    fn session_of(text: &str, cx: &mut TestAppContext) -> Entity<Session> {
        let loaded = LoadedSlot {
            dir: "slot".into(),
            game: sii::parse_text(text).expect("parses"),
            info: None,
            modified: None,
        };
        let profile = Profile {
            game: Game::Ets2,
            name: "Tester".into(),
            dir: "profile".into(),
            location: Location::Local,
            last_saved: None,
        };
        let slot = Slot {
            dir: "slot".into(),
            folder: "1".into(),
            kind: SlotKind::Manual(1),
            info: Default::default(),
            modified: None,
        };
        cx.new(|_| Session::open(profile, slot, loaded).expect("opens"))
    }

    fn money(session: &Entity<Session>, cx: &mut TestAppContext) -> i64 {
        cx.update(|cx| session.read(cx).career().money)
    }

    fn set_money(session: &Entity<Session>, amount: i64, cx: &mut TestAppContext) {
        session.update(cx, |session, cx| {
            session.edit_career(cx, |career| career.money = amount)
        });
    }

    #[gpui_kit::test]
    fn undo_and_redo_step_through_changes(cx: &mut TestAppContext) {
        let session = session(cx);
        set_money(&session, 2000, cx);
        set_money(&session, 3000, cx);

        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(money(&session, cx), 2000);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(money(&session, cx), 1000);
        cx.update(|cx| assert!(!session.read(cx).can_undo()));

        session.update(cx, |session, cx| session.redo(cx));
        assert_eq!(money(&session, cx), 2000);

        // A new change after undoing drops what Redo could have brought back.
        set_money(&session, 5000, cx);
        cx.update(|cx| assert!(!session.read(cx).can_redo()));
    }

    #[gpui_kit::test]
    fn changes_that_change_nothing_arent_steps(cx: &mut TestAppContext) {
        let session = session(cx);
        set_money(&session, 1000, cx);
        cx.update(|cx| assert!(!session.read(cx).can_undo()));
    }

    /// One truck, in Lyon's garage, which has a free slot.
    const FLEET: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n garages: 1\r\n garages[0]: garage.lyon\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: lyon\r\n trucks: 1\r\n trucks[0]: _nameless.10\r\n truck_profit_logs: 1\r\n truck_profit_logs[0]: _nameless.18\r\n trailers: 0\r\n}\r\n\r\nvehicle : _nameless.10 {\r\n license_plate: \"AB 123|france\"\r\n odometer: 5000\r\n accessories: 1\r\n accessories[0]: _nameless.20\r\n}\r\n\r\nvehicle_accessory : _nameless.20 {\r\n data_path: \"/def/vehicle/truck/x/engine/a.sii\"\r\n}\r\n\r\nprofit_log : _nameless.18 {\r\n stats_data: 0\r\n acc_distance_free: 0\r\n acc_distance_on_job: 0\r\n history_age: 4294967295\r\n}\r\n\r\ngarage : garage.lyon {\r\n vehicles: 2\r\n vehicles[0]: _nameless.10\r\n vehicles[1]: null\r\n drivers: 2\r\n drivers[0]: null\r\n drivers[1]: null\r\n trailers: 0\r\n status: 2\r\n}\r\n\r\n}\r\n";

    #[gpui_kit::test]
    fn copies_a_truck_as_one_undoable_change(cx: &mut TestAppContext) {
        let session = session_of(FLEET, cx);
        let trucks = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).vehicles().len())
        };
        cx.update(|cx| {
            assert_eq!(
                session.read(cx).copy_targets("_nameless.10"),
                Ok(vec!["garage.lyon".to_string()])
            )
        });
        session.update(cx, |session, cx| {
            session.copy_vehicle("_nameless.10", "garage.lyon", Vec::new(), cx)
        });
        assert_eq!(trucks(&session, cx), 2);
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 1);
            // Lyon is full now: nowhere to copy another.
            assert_eq!(session.copy_targets("_nameless.10"), Ok(Vec::new()));
        });
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(trucks(&session, cx), 1);
    }

    /// `FLEET` with the player and two drivers for hire: one at an agency, a better one in the
    /// pool.
    fn fleet_with_drivers_for_hire() -> String {
        FLEET
            .replace(
                " garages: 1\r\n",
                " drivers_offer: 1\r\n drivers_offer[0]: driver.7\r\n driver_pool: 1\r\n driver_pool[0]: driver.8\r\n garages: 1\r\n",
            )
            .replace(
                " hq_city: lyon\r\n",
                " hq_city: lyon\r\n drivers: 1\r\n drivers[0]: me\r\n driver_readiness_timer: 1\r\n driver_readiness_timer[0]: 0\r\n",
            )
            .replace(
                "garage : garage.lyon {",
                "driver_player : me {\r\n profit_log: null\r\n}\r\n\r\ndriver_ai : driver.7 {\r\n adr: 0\r\n long_dist: 1\r\n hometown: \"\"\r\n current_city: \"\"\r\n state: 1\r\n experience_points: 40\r\n training_policy: 0\r\n}\r\n\r\ndriver_ai : driver.8 {\r\n adr: 3\r\n long_dist: 4\r\n hometown: \"\"\r\n current_city: \"\"\r\n state: 1\r\n experience_points: 300\r\n training_policy: 0\r\n}\r\n\r\ngarage : garage.lyon {",
            )
    }

    #[gpui_kit::test]
    fn adds_drivers_as_undoable_changes(cx: &mut TestAppContext) {
        let session = session_of(&fleet_with_drivers_for_hire(), cx);
        let hired = |session: &Entity<Session>, cx: &mut TestAppContext| -> Vec<String> {
            cx.update(|cx| {
                let drivers = session.read(cx).drivers();
                drivers.into_iter().map(|driver| driver.id).collect()
            })
        };
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.hire_targets(), ["garage.lyon"]);
            // Best first.
            let for_hire = session.drivers_for_hire();
            assert_eq!(for_hire[0].id, "driver.8");
            assert_eq!(session.fill_garages_count(None), 2);
        });

        // One driver: it takes the truck that had none, and the garage has one line of changes.
        session.update(cx, |session, cx| {
            session.hire_driver("driver.7", "garage.lyon", cx)
        });
        assert_eq!(hired(&session, cx), ["driver.7"]);
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 1);
            let driver = &session.drivers()[0];
            assert_eq!(driver.hometown, "lyon");
            assert_eq!(driver.truck.as_deref(), Some("_nameless.10"));
            // Max all drivers counts the one just added.
            assert_eq!(session.fill_garages_count(None), 1);
        });
        session.update(cx, |session, cx| session.max_all_drivers(cx));
        cx.update(|cx| {
            assert_eq!(session.read(cx).drivers()[0].skills, save::Skills::maxed());
        });
        session.update(cx, |session, cx| session.undo(cx));

        // Fill the garages adds the rest as one change; the garage is full then.
        let added = session.update(cx, |session, cx| session.fill_garages(None, cx));
        assert_eq!(added, 1);
        assert_eq!(hired(&session, cx), ["driver.7", "driver.8"]);
        cx.update(|cx| {
            let session = session.read(cx);
            assert!(session.hire_targets().is_empty());
            assert!(session.drivers_for_hire().is_empty());
            // Still one line: both went to the same garage.
            assert_eq!(session.change_count(), 1);
        });
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(hired(&session, cx), ["driver.7"]);

        // Removing a driver added since the save was loaded takes the addition back: the driver
        // is for hire again, not gone from the save.
        session.update(cx, |session, cx| {
            session.remove(save::Removal::Driver("driver.7".into()), cx)
        });
        assert!(hired(&session, cx).is_empty());
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 0);
            assert_eq!(session.drivers_for_hire().len(), 2);
        });

        // From a truck's panel: the driver takes the slot beside that truck.
        cx.update(|cx| assert_eq!(session.read(cx).truck_driver("_nameless.10"), None));
        session.update(cx, |session, cx| {
            session.hire_driver_for_truck("driver.8", "_nameless.10", cx)
        });
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(
                session.truck_driver("_nameless.10").as_deref(),
                Some("driver.8")
            );
            assert_eq!(session.change_count(), 1);
        });
        session.update(cx, |session, cx| session.undo(cx));
        cx.update(|cx| assert_eq!(session.read(cx).truck_driver("_nameless.10"), None));
    }

    #[gpui_kit::test]
    fn buys_a_truck_as_one_undoable_change(cx: &mut TestAppContext) {
        let session = session_of(FLEET, cx);
        let parts = sii::parse_text(
            "SiiNunit\r\n{\r\nvehicle_accessory : .t.data {\r\n data_path: \"/def/vehicle/truck/x/data.sii\"\r\n refund: 0\r\n}\r\n\r\n}\r\n",
        )
        .expect("parses")
        .units()
        .to_vec();
        cx.update(|cx| assert_eq!(session.read(cx).buy_targets(), ["garage.lyon"]));
        session.update(cx, |session, cx| {
            session.buy_truck(
                BoughtTruck {
                    model: "x".into(),
                    accessories: Arc::new(parts),
                    garage: "garage.lyon".into(),
                    plates: Vec::new(),
                },
                cx,
            )
        });
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.vehicles().len(), 2);
            assert_eq!(session.change_count(), 1);
            assert!(session.buy_targets().is_empty());
        });
        session.update(cx, |session, cx| session.undo(cx));
        cx.update(|cx| assert_eq!(session.read(cx).vehicles().len(), 1));
    }

    #[gpui_kit::test]
    fn fills_one_garage_with_drivers_and_trucks(cx: &mut TestAppContext) {
        // Lyon (one truck, a free slot) and Rome (two free slots); two drivers for hire.
        let text = fleet_with_drivers_for_hire()
            .replace(
                " garages: 1\r\n garages[0]: garage.lyon\r\n",
                " garages: 2\r\n garages[0]: garage.lyon\r\n garages[1]: garage.rome\r\n",
            )
            .replace(
                "garage : garage.lyon {",
                "garage : garage.rome {\r\n vehicles: 2\r\n vehicles[0]: null\r\n vehicles[1]: null\r\n drivers: 2\r\n drivers[0]: null\r\n drivers[1]: null\r\n trailers: 0\r\n status: 2\r\n}\r\n\r\ngarage : garage.lyon {",
            );
        let session = session_of(&text, cx);
        let rome = ["garage.rome".to_string()];
        let parts = Arc::new(
            sii::parse_text(
                "SiiNunit\r\n{\r\nvehicle_accessory : .t.data {\r\n data_path: \"/def/vehicle/truck/x/data.sii\"\r\n refund: 0\r\n}\r\n\r\n}\r\n",
            )
            .expect("parses")
            .units()
            .to_vec(),
        );
        // Two trucks into Rome, as one change that one Undo takes back.
        let trucks: Vec<BoughtTruck> = (0..2)
            .map(|_| BoughtTruck {
                model: "x".into(),
                accessories: parts.clone(),
                garage: "garage.rome".into(),
                plates: Vec::new(),
            })
            .collect();
        session.update(cx, |session, cx| session.buy_trucks(trucks, cx));
        cx.update(|cx| assert_eq!(session.read(cx).vehicles().len(), 3));
        // Then drivers for Rome only: both go there, each to a new truck; Lyon stays as it was.
        cx.update(|cx| assert_eq!(session.read(cx).fill_garages_count(Some(&rome)), 2));
        let added = session.update(cx, |session, cx| session.fill_garages(Some(&rome), cx));
        assert_eq!(added, 2);
        cx.update(|cx| {
            let session = session.read(cx);
            let drivers = session.drivers();
            assert!(drivers.iter().all(|driver| driver.hometown == "rome"));
            assert!(drivers.iter().all(|driver| driver.truck.is_some()));
            assert_eq!(session.hire_targets(), ["garage.lyon"]);
        });
        session.update(cx, |session, cx| session.undo(cx));
        session.update(cx, |session, cx| session.undo(cx));
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.vehicles().len(), 1);
            assert_eq!(session.change_count(), 0);
        });
    }

    #[gpui_kit::test]
    fn buys_a_trailer_as_one_undoable_change(cx: &mut TestAppContext) {
        let session = session_of(FLEET, cx);
        let units = sii::parse_text(
            "SiiNunit\r\n{\r\ntrailer : .t {\r\n trailer_definition: trailer_def.scs.box.single\r\n}\r\n\r\n}\r\n",
        )
        .expect("parses")
        .units()
        .to_vec();
        let definitions = sii::parse_text(
            "SiiNunit\r\n{\r\ntrailer_def : trailer_def.scs.box.single {\r\n axles: 2\r\n}\r\n\r\n}\r\n",
        )
        .expect("parses")
        .units()
        .to_vec();
        cx.update(|cx| assert_eq!(session.read(cx).trailer_targets(), ["garage.lyon"]));
        session.update(cx, |session, cx| {
            session.buy_trailer(
                BoughtTrailer {
                    model: "scs.box".into(),
                    body_type: "dryvan".into(),
                    units,
                    definitions,
                    garage: "garage.lyon".into(),
                    plates: Vec::new(),
                },
                cx,
            )
        });
        let trailers = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| {
                session
                    .read(cx)
                    .vehicles()
                    .iter()
                    .filter(|vehicle| vehicle.kind == save::VehicleKind::Trailer)
                    .count()
            })
        };
        assert_eq!(trailers(&session, cx), 1);
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 1));
        // A copy of the trailer just bought, before saving: added after it, so it finds it.
        let bought = cx.update(|cx| {
            session
                .read(cx)
                .vehicles()
                .into_iter()
                .find(|vehicle| vehicle.kind == save::VehicleKind::Trailer)
                .map(|vehicle| vehicle.id)
                .expect("the bought trailer")
        });
        session.update(cx, |session, cx| {
            session.copy_vehicle(&bought, "garage.lyon", Vec::new(), cx)
        });
        assert_eq!(trailers(&session, cx), 2);
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 2);
            // The copy's line names the trailer, not its id.
            let changes = session.changes(cx);
            assert!(
                changes
                    .iter()
                    .all(|change| !change.subject.contains("_nameless"))
            );
        });
        session.update(cx, |session, cx| session.undo(cx));
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(trailers(&session, cx), 0);
    }

    #[gpui_kit::test]
    fn adds_and_copies_a_coach_as_undoable_changes(cx: &mut TestAppContext) {
        let text = FLEET.replace(
            " trailers: 0\r\n}",
            " trailers: 0\r\n buses: 1\r\n buses[0]: _nameless.40\r\n}\r\n\r\nvehicle : _nameless.40 {\r\n license_plate: \"AB 123|france\"\r\n license_plate_type: bus\r\n accessories: 0\r\n}",
        );
        let session = session_of(&text, cx);
        let coaches = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| {
                session
                    .read(cx)
                    .vehicles()
                    .iter()
                    .filter(|vehicle| vehicle.kind == save::VehicleKind::Coach)
                    .count()
            })
        };
        assert_eq!(coaches(&session, cx), 1);
        let parts = sii::parse_text(
            "SiiNunit\r\n{\r\nvehicle_accessory : .c.data {\r\n data_path: \"/def/vehicle/bus/x/data.sii\"\r\n refund: 0\r\n}\r\n\r\n}\r\n",
        )
        .expect("parses")
        .units()
        .to_vec();
        session.update(cx, |session, cx| {
            session.buy_coach(
                BoughtTruck {
                    model: "x".into(),
                    accessories: Arc::new(parts),
                    garage: String::new(),
                    plates: Vec::new(),
                },
                cx,
            )
        });
        session.update(cx, |session, cx| {
            session.copy_coach("_nameless.40", Vec::new(), cx)
        });
        assert_eq!(coaches(&session, cx), 3);
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 2));
        session.update(cx, |session, cx| session.undo(cx));
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(coaches(&session, cx), 1);
    }

    /// Two cities, Berlin visited (4 times) and Lyon not; Berlin's dealer unlocked.
    const CITIES: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n garages: 2\r\n garages[0]: garage.berlin\r\n garages[1]: garage.lyon\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n unlocked_dealers: 1\r\n unlocked_dealers[0]: berlin\r\n unlocked_recruitments: 0\r\n visited_cities: 1\r\n visited_cities[0]: berlin\r\n visited_cities_count: 1\r\n visited_cities_count[0]: 4\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: berlin\r\n}\r\n\r\ngarage : garage.berlin {\r\n status: 0\r\n}\r\n\r\ngarage : garage.lyon {\r\n status: 0\r\n}\r\n\r\n}\r\n";

    #[gpui_kit::test]
    fn visits_and_unlocks_one_city_as_one_step_each(cx: &mut TestAppContext) {
        let session = session_of(CITIES, cx);
        let lyon_visits = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| {
                session
                    .read(cx)
                    .cities()
                    .into_iter()
                    .find(|city| city.token == "lyon")
                    .map(|city| city.visits)
            })
        };
        assert_eq!(lyon_visits(&session, cx), Some(0));

        session.update(cx, |session, cx| session.visit_city("lyon", cx));
        session.update(cx, |session, cx| session.unlock(Place::Dealer, "lyon", cx));
        assert_eq!(lyon_visits(&session, cx), Some(1));
        cx.update(|cx| {
            let session = session.read(cx);
            assert!(session.unlocked(Place::Dealer).contains("lyon"));
            assert!(session.unlocked(Place::Recruitment).is_empty());
            // The cities visited and the dealers: a line each.
            assert_eq!(session.change_count(), 2);
        });

        // Visiting a city already visited changes nothing.
        session.update(cx, |session, cx| session.visit_city("berlin", cx));
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 2));

        session.update(cx, |session, cx| session.undo(cx));
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(lyon_visits(&session, cx), Some(0));
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 0));
    }

    fn visits(session: &Entity<Session>, token: &str, cx: &mut TestAppContext) -> u32 {
        cx.update(|cx| {
            session
                .read(cx)
                .cities()
                .into_iter()
                .find(|city| city.token == token)
                .map(|city| city.visits)
                .unwrap_or_default()
        })
    }

    #[gpui_kit::test]
    fn unvisits_and_locks_one_city_and_takes_it_back(cx: &mut TestAppContext) {
        let session = session_of(CITIES, cx);
        let count = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).change_count())
        };

        // Unvisited, then visited again: back to its count, and no change left.
        session.update(cx, |session, cx| session.unvisit_city("berlin", cx));
        assert_eq!(visits(&session, "berlin", cx), 0);
        assert_eq!(count(&session, cx), 1);
        session.update(cx, |session, cx| session.visit_city("berlin", cx));
        assert_eq!(visits(&session, "berlin", cx), 4);
        assert_eq!(count(&session, cx), 0);

        // Visit every city, then one taken back out.
        session.update(cx, |session, cx| session.visit_all_cities(cx));
        session.update(cx, |session, cx| session.unvisit_city("lyon", cx));
        assert_eq!(visits(&session, "lyon", cx), 0);
        assert_eq!(visits(&session, "berlin", cx), 4);
        // Visit every city again wins over it.
        session.update(cx, |session, cx| session.visit_all_cities(cx));
        assert_eq!(visits(&session, "lyon", cx), 1);

        // Locked, then unlocked again: no change left for the dealers.
        let dealers = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).unlocked(Place::Dealer))
        };
        let before = count(&session, cx);
        session.update(cx, |session, cx| session.lock(Place::Dealer, "berlin", cx));
        assert!(dealers(&session, cx).is_empty());
        assert_eq!(count(&session, cx), before + 1);
        session.update(cx, |session, cx| {
            session.unlock(Place::Dealer, "berlin", cx)
        });
        assert!(dealers(&session, cx).contains("berlin"));
        assert_eq!(count(&session, cx), before);

        // Unlocked here, then locked: nothing to write.
        session.update(cx, |session, cx| session.unlock(Place::Dealer, "lyon", cx));
        session.update(cx, |session, cx| session.lock(Place::Dealer, "lyon", cx));
        assert_eq!(count(&session, cx), before);
    }

    #[gpui_kit::test]
    fn changes_several_cities_as_one_step(cx: &mut TestAppContext) {
        let session = session_of(CITIES, cx);
        let both = ["berlin".to_string(), "lyon".to_string()];
        let dealers = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).unlocked(Place::Dealer))
        };

        // Visiting both: only Lyon is new, and it's one step.
        let new = session.update(cx, |session, cx| session.visit_cities_many(&both, cx));
        assert_eq!(new, 1);
        assert_eq!(visits(&session, "lyon", cx), 1);
        assert_eq!(visits(&session, "berlin", cx), 4);
        // Again changes nothing, and leaves no step.
        let new = session.update(cx, |session, cx| session.visit_cities_many(&both, cx));
        assert_eq!(new, 0);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(visits(&session, "lyon", cx), 0);
        cx.update(|cx| assert!(!session.read(cx).can_undo()));

        // Unvisiting both: only Berlin was visited; one Undo brings its count back.
        let gone = session.update(cx, |session, cx| session.unvisit_cities_many(&both, cx));
        assert_eq!(gone, 1);
        assert_eq!(visits(&session, "berlin", cx), 0);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(visits(&session, "berlin", cx), 4);

        // Unlocking both dealers: Lyon's is new. Locking both takes both, in one step.
        let new = session.update(cx, |session, cx| {
            session.unlock_many(Place::Dealer, &both, cx)
        });
        assert_eq!(new, 1);
        assert_eq!(dealers(&session, cx).len(), 2);
        let locked = session.update(cx, |session, cx| {
            session.lock_many(Place::Dealer, &both, cx)
        });
        assert_eq!(locked, 2);
        assert!(dealers(&session, cx).is_empty());
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(dealers(&session, cx).len(), 2);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(dealers(&session, cx).len(), 1);
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 0));
    }

    /// A truck with its engine half worn and three wheels.
    const TRUCK: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: lyon\r\n trucks: 1\r\n trucks[0]: _nameless.4\r\n}\r\n\r\nvehicle : _nameless.4 {\r\n engine_wear: &3f000000\r\n wheels_wear: 3\r\n wheels_wear[0]: 0.25\r\n wheels_wear[1]: 0.5\r\n wheels_wear[2]: 0\r\n}\r\n\r\n}\r\n";

    /// Two trucks of one made-up model, one with a sun visor, and a job in progress.
    const TRUCKS: &str = r#"SiiNunit
{
economy : _nameless.1 {
 bank: _nameless.2
 player: _nameless.3
 experience_points: 0
 adr: 0
 long_dist: 0
 heavy: 0
 fragile: 0
 urgent: 0
 mechanical: 0
 companies: 2
 companies[0]: company.volatile.fishco.lyon
 companies[1]: company.volatile.market.oslo
}

company : company.volatile.fishco.lyon {
 job_offer: 0
}

company : company.volatile.market.oslo {
 job_offer: 0
}

bank : _nameless.2 {
 money_account: 1000
 loans: 0
}

player : _nameless.3 {
 hq_city: lyon
 trucks: 2
 trucks[0]: _nameless.a
 trucks[1]: _nameless.b
 current_job: _nameless.job
}

vehicle : _nameless.a {
 accessories: 2
 accessories[0]: _nameless.a1
 accessories[1]: _nameless.a2
}

vehicle_accessory : _nameless.a1 {
 data_path: "/def/vehicle/truck/acme.a1/data.sii"
 refund: 0
}

vehicle_addon_accessory : _nameless.a2 {
 slot_name: 0
 slot_hookup: 0
 paint_color: (1, 1, 1)
 data_path: "/def/vehicle/truck/acme.a1/accessory/sunshld/plain.sii"
 refund: 5
}

vehicle : _nameless.b {
 accessories: 1
 accessories[0]: _nameless.b1
}

vehicle_accessory : _nameless.b1 {
 data_path: "/def/vehicle/truck/acme.a1/data.sii"
 refund: 0
}

player_job : _nameless.job {
 company_truck: null
 company_trailer: null
 time_upper_limit: 1500
 cargo: cargo.apples
 source_company: company.volatile.fishco.lyon
 target_company: company.volatile.market.oslo
 special: null
}

}
"#;

    fn visor(vehicle: &str, file: Option<&str>) -> save::VehicleEdit {
        save::VehicleEdit::Accessory {
            vehicle: vehicle.into(),
            slot: "sunshld".into(),
            part: file.map(|file| save::NewAccessory {
                data_path: format!("/def/vehicle/truck/acme.a1/accessory/sunshld/{file}.sii"),
                price: 10,
                mounts: Vec::new(),
            }),
        }
    }

    /// The file of a truck's sun visor as it'll be saved.
    fn worn_visor(session: &Entity<Session>, truck: &str, cx: &mut TestAppContext) -> String {
        let path = cx.update(|cx| {
            save::slot_part(&session.read(cx).preview(), truck, "sunshld").unwrap_or_default()
        });
        path.rsplit('/').next().unwrap_or_default().to_string()
    }

    #[gpui_kit::test]
    fn a_changed_part_is_one_change_and_put_back_is_none(cx: &mut TestAppContext) {
        let session = session_of(TRUCKS, cx);
        let change = |edit: save::VehicleEdit, cx: &mut TestAppContext| {
            session.update(cx, |session, cx| session.edit_accessories(vec![edit], cx));
            cx.update(|cx| session.read(cx).change_count())
        };
        assert_eq!(change(visor("_nameless.a", Some("chrome")), cx), 1);
        assert_eq!(worn_visor(&session, "_nameless.a", cx), "chrome.sii");
        // Another choice for the same slot replaces it; none takes it off.
        assert_eq!(change(visor("_nameless.a", None), cx), 1);
        assert_eq!(worn_visor(&session, "_nameless.a", cx), "");
        cx.update(|cx| assert_eq!(session.read(cx).changes(cx).len(), 1));
        // Two parts with one name still show as a change.
        cx.update(|cx| {
            let named = ["plain", "chrome"].map(|file| {
                let path = format!("/def/vehicle/truck/acme.a1/accessory/sunshld/{file}.sii");
                (path, "Visor".to_string())
            });
            crate::game_data::remember_accessories(cx, named.into_iter());
        });
        change(visor("_nameless.a", Some("chrome")), cx);
        cx.update(|cx| {
            let changes = session.read(cx).changes(cx);
            let (before, after) = (changes[0].before.as_ref(), changes[0].after.as_ref());
            assert_eq!((before, after), ("Visor (plain)", "Visor (chrome)"));
        });
        change(visor("_nameless.a", None), cx);
        // The one it has on disk is no change, nor is nothing where there was nothing.
        assert_eq!(change(visor("_nameless.a", Some("plain")), cx), 0);
        assert_eq!(change(visor("_nameless.b", None), cx), 0);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(worn_visor(&session, "_nameless.a", cx), "");
    }

    #[gpui_kit::test]
    fn copied_parts_go_on_as_one_step_and_can_be_changed_after(cx: &mut TestAppContext) {
        let session = session_of(TRUCKS, cx);
        let outfit = cx.update(|cx| {
            save::outfit(&session.read(cx).preview(), "_nameless.a").expect("has parts")
        });
        let outfit = Arc::new(outfit);
        session.update(cx, |session, cx| {
            session.edit_accessories(vec![visor("_nameless.b", Some("chrome"))], cx)
        });
        let trucks = ["_nameless.b".to_string(), "_nameless.gone".to_string()];
        let count = session.update(cx, |session, cx| session.wear_outfit(&trucks, &outfit, cx));
        assert_eq!(count, 1, "only the truck there is");
        // What was chosen before gave way to it.
        assert_eq!(worn_visor(&session, "_nameless.b", cx), "plain.sii");
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 1));

        // Taking the visor off again is a change to the copied parts, though on disk there's none.
        session.update(cx, |session, cx| {
            session.edit_accessories(vec![visor("_nameless.b", None)], cx)
        });
        assert_eq!(worn_visor(&session, "_nameless.b", cx), "");
        for expected in ["plain.sii", "chrome.sii", ""] {
            session.update(cx, |session, cx| session.undo(cx));
            assert_eq!(worn_visor(&session, "_nameless.b", cx), expected);
        }
    }

    #[gpui_kit::test]
    fn a_redirected_job_is_one_change_and_sent_back_is_none(cx: &mut TestAppContext) {
        cx.update(crate::i18n::init);
        let session = session_of(TRUCKS, cx);
        let goes_to = |cx: &mut TestAppContext| {
            cx.update(|cx| {
                let job = save::current_job(&session.read(cx).preview()).expect("a job");
                format!("{} {}", job.to_company, job.to_city)
            })
        };
        let redirect = |company: &str, city: &str, cx: &mut TestAppContext| {
            session.update(cx, |session, cx| session.redirect_job(company, city, cx));
            cx.update(|cx| session.read(cx).change_count())
        };
        assert_eq!(redirect("fishco", "lyon", cx), 1);
        assert_eq!(goes_to(cx), "fishco lyon");
        cx.update(|cx| assert_eq!(session.read(cx).changes(cx).len(), 1));
        assert_eq!(redirect("market", "oslo", cx), 0);
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(goes_to(cx), "fishco lyon");
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(goes_to(cx), "market oslo");
    }

    #[gpui_kit::test]
    fn sets_a_parts_wear_as_one_step(cx: &mut TestAppContext) {
        let session = session_of(TRUCK, cx);
        let items = |session: &Entity<Session>, field: &str, cx: &mut TestAppContext| {
            cx.update(|cx| {
                session
                    .read(cx)
                    .unit("_nameless.4")
                    .map(|unit| {
                        unit.items(field)
                            .iter()
                            .filter_map(|item| sii::value::parse_f32(item))
                            .collect::<Vec<f32>>()
                    })
                    .unwrap_or_default()
            })
        };

        // Every wheel at once, one step: one Undo puts them all back.
        session.update(cx, |session, cx| {
            session.set_wear("_nameless.4", "wheels_wear", 0.8, cx)
        });
        assert_eq!(items(&session, "wheels_wear", cx), [0.8, 0.8, 0.8]);
        // Three wheels, one change, as the save dialog lists it.
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 1));
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(items(&session, "wheels_wear", cx), [0.25, 0.5, 0.0]);
        cx.update(|cx| assert!(!session.read(cx).can_undo()));

        // Back to the save's own value, written another way: no change left.
        session.update(cx, |session, cx| {
            session.set_wear("_nameless.4", "engine_wear", 0.2, cx)
        });
        session.update(cx, |session, cx| {
            session.set_wear("_nameless.4", "engine_wear", 0.5, cx)
        });
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 0));
    }

    /// A coach career: two logged services (30 and 10 passengers, half and fully satisfied), two
    /// bus stops (one found), 450 km by coach.
    const COACHES: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n bus_job_log: log\r\n bus_stops: 2\r\n bus_stops[0]: stop.a\r\n bus_stops[1]: stop.b\r\n total_distances_by_mode: 3\r\n total_distances_by_mode[0]: 9000\r\n total_distances_by_mode[1]: 450\r\n total_distances_by_mode[2]: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: lyon\r\n}\r\n\r\nbus_job_log : log {\r\n entries: 2\r\n entries[0]: job.1\r\n entries[1]: job.2\r\n}\r\n\r\nbus_job_log_entry : job.1 {\r\n total_passengers: 30\r\n satisfaction: 0.5\r\n}\r\n\r\nbus_job_log_entry : job.2 {\r\n total_passengers: 10\r\n satisfaction: 1\r\n}\r\n\r\nbus_stop : stop.a {\r\n discovered: true\r\n}\r\n\r\nbus_stop : stop.b {\r\n discovered: false\r\n}\r\n\r\n}\r\n";

    #[gpui_kit::test]
    fn coach_changes_are_a_line_each_and_undo(cx: &mut TestAppContext) {
        let session = session_of(COACHES, cx);
        let stats = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).coach_stats().expect("a coach career"))
        };
        let count = |session: &Entity<Session>, cx: &mut TestAppContext| {
            cx.update(|cx| session.read(cx).change_count())
        };

        session.update(cx, |session, cx| session.perfect_coach_satisfaction(cx));
        session.update(cx, |session, cx| session.discover_bus_stops(cx));
        session.update(cx, |session, cx| session.set_coach_passengers(100, cx));
        session.update(cx, |session, cx| session.set_coach_distance(2000, cx));
        let after = stats(&session, cx);
        assert_eq!(after.average_satisfaction, Some(1.0));
        assert_eq!((after.stops_found, after.stops_total), (2, 2));
        assert_eq!((after.passengers, after.distance_km), (100, 2000));
        assert_eq!(count(&session, cx), 4);

        // Nothing left to do: no new step.
        session.update(cx, |session, cx| session.perfect_coach_satisfaction(cx));
        session.update(cx, |session, cx| session.discover_bus_stops(cx));
        assert_eq!(count(&session, cx), 4);

        // Back to the save's own distance: that line goes.
        session.update(cx, |session, cx| session.set_coach_distance(450, cx));
        assert_eq!(count(&session, cx), 3);

        for _ in 0..5 {
            session.update(cx, |session, cx| session.undo(cx));
        }
        assert_eq!(stats(&session, cx).passengers, 40);
        assert_eq!(count(&session, cx), 0);
    }

    #[gpui_kit::test]
    fn saved_colours_are_one_change_and_set_back_are_none(cx: &mut TestAppContext) {
        let session = session(cx);
        let mut colours = cx.update(|cx| session.read(cx).saved_colours());
        assert_eq!(colours.len(), save::SAVED_COLOURS);
        let original = colours.clone();

        colours[0][0] = Some([0x12, 0x34, 0x56]);
        colours[5] = [Some([0xff, 0x00, 0x80]), None, Some([0, 0, 0]), None];
        session.update(cx, |session, cx| {
            session.set_saved_colours(colours.clone(), cx)
        });
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.saved_colours(), colours);
            assert_eq!(session.change_count(), 1);
        });

        session.update(cx, |session, cx| session.set_saved_colours(original, cx));
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 0));
    }

    #[gpui_kit::test]
    fn offers_only_dlcs_the_save_was_made_with(cx: &mut TestAppContext) {
        let session = session(cx);
        let info = "SiiNunit\r\n{\r\nsave_container : _nameless.1 {\r\n dependencies: 2\r\n dependencies[0]: \"dlc|eut2_coaches|DLC - Coaches\"\r\n dependencies[1]: \"rdlc|eut2_christmas|DLC - Christmas Paint Jobs Pack\"\r\n}\r\n\r\n}\r\n";
        session.update(cx, |session, _| {
            session.loaded.info = Some(sii::parse_text(info).expect("parses"));
        });
        cx.update(|cx| {
            let session = session.read(cx);
            // The base game's, a DLC and a paint pack the save has; not one it doesn't.
            assert!(session.has_dlc(None));
            assert!(session.has_dlc(Some("eut2_coaches")));
            assert!(session.has_dlc(Some("eut2_christmas")));
            assert!(!session.has_dlc(Some("eut2_sstrip")));
        });
    }

    #[gpui_kit::test]
    fn discard_can_be_undone(cx: &mut TestAppContext) {
        let session = session(cx);
        set_money(&session, 2000, cx);
        session.update(cx, |session, cx| session.visit_all_cities(cx));
        session.update(cx, |session, cx| session.discard(cx));
        assert_eq!(money(&session, cx), 1000);
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 0));

        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(money(&session, cx), 2000);
        cx.update(|cx| assert_eq!(session.read(cx).change_count(), 2));
    }

    #[gpui_kit::test]
    fn saving_starts_a_new_history(cx: &mut TestAppContext) {
        let session = session(cx);
        set_money(&session, 2000, cx);
        session.update(cx, |session, cx| {
            let written = session.prepared().expect("prepares");
            session.mark_saved(written, true, cx);
        });
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 0);
            assert!(!session.can_undo());
            assert_eq!(session.career().money, 2000);
        });
    }

    #[gpui_kit::test]
    fn unlocks_only_whats_not_unlocked_yet(cx: &mut TestAppContext) {
        let session = session(cx);
        let cities: BTreeSet<String> = ["lyon", "berlin"].map(String::from).into();
        session.update(cx, |session, cx| {
            session.unlock_all(Place::Dealer, &cities, cx)
        });
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.unlocked(Place::Dealer), cities);
            assert_eq!(session.change_count(), 1);
            let prepared = session.prepared().expect("prepares");
            assert_eq!(
                save::unlocked(&prepared.game, Place::Dealer),
                ["berlin", "lyon"]
            );
        });
    }

    #[gpui_kit::test]
    fn quick_start_is_one_step(cx: &mut TestAppContext) {
        let session = session(cx);
        let plan = QuickStartPlan {
            money: Some(10_000_000),
            truck_skills: true,
            adr: true,
            visit_cities: true,
            ..QuickStartPlan::default()
        };
        session.update(cx, |session, cx| session.apply_quick_start(plan, cx));
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.career().money, 10_000_000);
            assert_eq!(session.career().skills, save::Skills::maxed());
        });
        session.update(cx, |session, cx| session.undo(cx));
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 0);
            assert!(!session.can_undo());
        });
    }

    #[gpui_kit::test]
    fn quick_start_opens_buying_online_for_a_career_without_trucks(cx: &mut TestAppContext) {
        // No truck, one dealer found, the dealer map, buying online and the used trucks shut.
        let text = SAVE.replace(
            " mechanical: 0\r\n",
            " mechanical: 0\r\n unlocked_dealers: 1\r\n unlocked_dealers[0]: lyon\r\n screen_access_list: 4\r\n screen_access_list[0]: \"truck.dealer_map\"\r\n screen_access_list[1]: \"truck.eshop\"\r\n screen_access_list[2]: \"truck.eshop.used_trucks\"\r\n screen_access_list[3]: \"screen.bank\"\r\n",
        );
        let session = session_of(&text, cx);
        cx.update(|cx| {
            let session = session.read(cx);
            assert!(session.is_online_dealer_locked());
            assert!(session.has_dealer());
        });
        let plan = QuickStartPlan {
            online_dealer: true,
            ..QuickStartPlan::default()
        };
        session.update(cx, |session, cx| session.apply_quick_start(plan, cx));
        cx.update(|cx| {
            let session = session.read(cx);
            assert!(!session.is_online_dealer_locked());
            assert_eq!(save::locked_screens(&session.preview()), ["screen.bank"]);
            assert_eq!(session.change_count(), 1);
            assert_eq!(session.changes(cx).len(), 1);
        });
        session.update(cx, |session, cx| session.undo(cx));
        cx.update(|cx| assert!(session.read(cx).is_online_dealer_locked()));
    }

    #[gpui_kit::test]
    fn all_data_edits_to_career_fields_are_career_changes(cx: &mut TestAppContext) {
        let session = session(cx);
        let money = FieldPath {
            unit: "_nameless.2".into(),
            field: "money_account".into(),
            index: None,
        };
        session.update(cx, |session, cx| {
            session.set_raw_value(money.clone(), "4321".into(), cx)
        });
        assert_eq!(money_of(&session, cx), 4321);
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.change_count(), 1);
            assert_eq!(session.raw_value(&money).as_deref(), Some("4321"));
            assert!(session.is_edited(&money));
        });
        session.update(cx, |session, cx| session.undo(cx));
        assert_eq!(money_of(&session, cx), 1000);
    }

    #[gpui_kit::test]
    fn typed_changes_show_in_all_data(cx: &mut TestAppContext) {
        let session = session(cx);
        set_money(&session, 2000, cx);
        let money = FieldPath {
            unit: "_nameless.2".into(),
            field: "money_account".into(),
            index: None,
        };
        cx.update(|cx| {
            let session = session.read(cx);
            assert_eq!(session.raw_value(&money).as_deref(), Some("2000"));
            assert!(session.is_edited(&money));
        });
    }

    fn money_of(session: &Entity<Session>, cx: &mut TestAppContext) -> i64 {
        cx.update(|cx| session.read(cx).career().money)
    }
}
