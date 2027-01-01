//! A vehicle part as the game defines it (`accessory_…_data`): the model it's drawn with, what it
//! costs, and what it fits. One definition is one file under `/def/vehicle/truck/<model>/`.
//!
//! A part goes by its unit's name (`hgh_40mm_p.scania.s_2016.f_bumper`), which is what other
//! parts' `suitable_for[]` and `conflict_with[]` name. It's often the file's name too, but not
//! always (`doorstep/shape1.sii` is `volvo1.volvo.fh16.doorstep`).

use std::collections::BTreeSet;
use std::sync::Arc;

use sii::{Document, Unit, value};

/// A part's definition (texts still as the game's keys).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartDefinition {
    /// Its unit's name (`shape2.scania.s_2016.f_grill`).
    pub id: String,
    /// Its name, as a text key or plain text (`@@f_grill_sting@@`).
    pub name: String,
    pub price: i64,
    /// The level it unlocks at.
    pub unlock: i64,
    /// Its picture, under `/material/ui/accessory/`.
    pub icon: String,
    /// The `.pmd` it's drawn with from outside, when it shows there (seats don't).
    pub model: Option<String>,
    /// The `.pmd` seen from the driver's seat, when it's another (or the only one).
    pub interior_model: Option<String>,
    /// Models drawn along with it: a cabin's side windows, a coach's doors.
    pub more_models: Vec<String>,
    /// The model's variant and look.
    pub variant: String,
    pub look: String,
    /// The parts it needs one of (any of them will do); empty when it fits every vehicle of its
    /// model.
    pub suitable_for: Vec<String>,
    /// The parts it can't be on a vehicle with.
    pub conflict_with: Vec<String>,
    /// Definitions of the parts the game puts on with it, where they're needed.
    pub defaults: Vec<String>,
    /// Definitions of the parts that always go on with it, whatever was there: the half of a grille
    /// that's on the chassis, for the half on the cab. They have no name of their own, and the
    /// game doesn't sell them.
    pub overrides: Vec<String>,
    /// A paint job's picture, and whether the picture holds its own colours (`airbrush`) rather
    /// than where each of the paint job's three colours goes.
    pub paint_mask: Option<String>,
    pub is_airbrush: bool,
}

fn text(unit: &Unit, field: &str) -> Option<String> {
    unit.single(field)
        .map(|text| value::parse_string(text).to_string())
        .filter(|text| !text.is_empty())
}

fn list(unit: &Unit, field: &str) -> Vec<String> {
    unit.items(field)
        .iter()
        .map(|text| value::parse_string(text).to_string())
        .collect()
}

impl PartDefinition {
    /// Reads the first part a definition file defines.
    pub fn from_document(document: &Document) -> Option<Self> {
        let unit = document
            .units()
            .iter()
            .find(|unit| unit.kind.starts_with("accessory_"))?;
        let mut part = Self::from_unit(unit);
        part.more_models = text(unit, "windows_model")
            .into_iter()
            .chain(
                // What moves (doors, blinds), each in a unit of its own in the same file.
                document
                    .units_of_kind("vehicle_animation_data")
                    .filter_map(|moving| text(moving, "model")),
            )
            .collect();
        Some(part)
    }

    pub(crate) fn from_unit(unit: &Unit) -> Self {
        let number = |field: &str| unit.single(field).and_then(value::parse_i64).unwrap_or(0);
        // The chassis and cabin: `detail_model` is the player's, `model` a plainer one (or the
        // only one). Add-ons have a model for outside and one for inside.
        let model = ["exterior_model", "detail_model", "model"]
            .into_iter()
            .find_map(|field| text(unit, field));
        Self {
            id: unit.id.clone(),
            name: text(unit, "name").unwrap_or_default(),
            price: number("price"),
            unlock: number("unlock"),
            icon: text(unit, "icon").unwrap_or_default(),
            model,
            interior_model: text(unit, "interior_model"),
            more_models: Vec::new(),
            variant: text(unit, "variant").unwrap_or_else(|| "default".to_string()),
            look: text(unit, "look").unwrap_or_else(|| "default".to_string()),
            suitable_for: list(unit, "suitable_for"),
            conflict_with: list(unit, "conflict_with"),
            defaults: list(unit, "defaults"),
            overrides: list(unit, "overrides"),
            paint_mask: text(unit, "paint_job_mask"),
            is_airbrush: unit.single("airbrush") == Some("true"),
        }
    }
}

/// A part on a vehicle, or one that could be.
#[derive(Clone, Debug)]
pub struct MountedPart {
    /// The slot it's in (`f_bumper`).
    pub slot: String,
    /// Its definition's path.
    pub path: String,
    pub definition: Arc<PartDefinition>,
}

/// What kind of part an id is: its last word (`f_bumper` of `low_p.scania.s_2016.f_bumper`).
fn kind_of(id: &str) -> &str {
    id.rsplit('.').next().unwrap_or(id)
}

/// The parts that can't be on a vehicle with these others, by id: one of what it needs isn't
/// there, or one it clashes with is.
///
/// What a part needs can name parts of several kinds (a chassis, an exhaust). One of them has to
/// be there, and of every kind it names that the vehicle has, one it names: of some 42,000 parts
/// on real trucks (2027-01-01), all but a few hundred old ones keep to this.
fn misfits<'a>(parts: &[&'a PartDefinition]) -> BTreeSet<&'a str> {
    let ids: BTreeSet<&str> = parts.iter().map(|part| part.id.as_str()).collect();
    let kinds: BTreeSet<&str> = ids.iter().map(|id| kind_of(id)).collect();
    parts
        .iter()
        .filter(|part| {
            let needs = &part.suitable_for;
            let met: BTreeSet<&str> = needs
                .iter()
                .filter(|need| ids.contains(need.as_str()))
                .map(|need| kind_of(need))
                .collect();
            let is_short = !needs.is_empty()
                && (met.is_empty()
                    || needs
                        .iter()
                        .any(|need| kinds.contains(kind_of(need)) && !met.contains(kind_of(need))));
            let clashes = part
                .conflict_with
                .iter()
                .any(|other| *other != part.id && ids.contains(other.as_str()));
            is_short || clashes
        })
        .map(|part| part.id.as_str())
        .collect()
}

/// The slot of an add-on's definition (`f_bumper`), as the parts a part brings are named.
fn addon_slot(path: &str) -> Option<&str> {
    let (_, rest) = path.split_once("/accessory/")?;
    rest.split_once('/').map(|(slot, _)| slot)
}

/// Whether a slot can hold `new` (or nothing) with the vehicle's other parts, and what else has to
/// change with it: the parts that always come with the new one (`overrides`), and, where another
/// part wouldn't fit any more, one the new part brings that does (`defaults`), both read with
/// `find`. Failing that, one of `others` (a slot's parts, the first choice first): the grille a
/// chrome bumper brought fits no other bumper, and those don't say which grille they go with.
/// `None` when it can't. A vehicle whose parts already break the rules isn't held to
/// those.
pub fn swap_part(
    parts: &[MountedPart],
    slot: &str,
    new: Option<&MountedPart>,
    find: &mut dyn FnMut(&str) -> Option<Arc<PartDefinition>>,
    others: &dyn Fn(&str) -> Vec<MountedPart>,
) -> Option<Vec<MountedPart>> {
    let definitions = |parts: &[MountedPart]| -> Vec<Arc<PartDefinition>> {
        parts.iter().map(|part| part.definition.clone()).collect()
    };
    let broken = |parts: &[MountedPart]| -> BTreeSet<String> {
        let parts = definitions(parts);
        let parts: Vec<&PartDefinition> = parts.iter().map(Arc::as_ref).collect();
        misfits(&parts).into_iter().map(str::to_string).collect()
    };
    let before = broken(parts);
    let mut after: Vec<MountedPart> = parts
        .iter()
        .filter(|part| part.slot != slot)
        .cloned()
        .chain(new.cloned())
        .collect();
    let mut also: Vec<MountedPart> = Vec::new();
    for path in new.iter().flat_map(|new| &new.definition.overrides) {
        let Some(other) = addon_slot(path).filter(|other| *other != slot) else {
            continue;
        };
        if after.iter().any(|part| part.path == *path) {
            continue;
        }
        let part = MountedPart {
            slot: other.to_string(),
            path: path.clone(),
            definition: find(path)?,
        };
        after.retain(|part| part.slot != other);
        after.push(part.clone());
        also.push(part);
    }
    let mut problems: BTreeSet<String> = broken(&after).difference(&before).cloned().collect();
    let Some(new) = new else {
        return problems.is_empty().then_some(also);
    };
    if problems.is_empty() {
        return Some(also);
    }
    for path in &new.definition.defaults {
        let Some(other) = addon_slot(path) else {
            continue;
        };
        let current = after.iter().position(|part| part.slot == other);
        let is_needed = match current.and_then(|at| after.get(at)) {
            Some(part) => {
                problems.contains(&part.definition.id)
                    || new.definition.conflict_with.contains(&part.definition.id)
            }
            None => problems.contains(&new.definition.id),
        };
        if other == slot || !is_needed {
            continue;
        }
        let Some(definition) = find(path) else {
            continue;
        };
        let part = MountedPart {
            slot: other.to_string(),
            path: path.clone(),
            definition,
        };
        match current.and_then(|at| after.get_mut(at)) {
            Some(place) => *place = part.clone(),
            None => after.push(part.clone()),
        }
        also.push(part);
        problems = broken(&after).difference(&before).cloned().collect();
    }
    // Each round leaves fewer problems, so this ends.
    while !problems.is_empty() {
        let (at, part, left) = after.iter().enumerate().find_map(|(at, old)| {
            if old.slot == slot || !problems.contains(&old.definition.id) {
                return None;
            }
            let mut candidates = others(&old.slot);
            // One that goes by the same name first: the same part, made for the new one.
            candidates.sort_by_key(|part| part.definition.name != old.definition.name);
            candidates.into_iter().find_map(|part| {
                let mut with = after.clone();
                *with.get_mut(at)? = part.clone();
                let left: BTreeSet<String> = broken(&with).difference(&before).cloned().collect();
                (left.len() < problems.len()).then_some((at, part, left))
            })
        })?;
        also.retain(|other| other.slot != part.slot);
        also.push(part.clone());
        *after.get_mut(at)? = part;
        problems = left;
    }
    Some(also)
}

/// Reads a part's definition from an archive; `None` when the archive doesn't have it, or it's
/// not one.
pub fn part_definition(archive: &mut hashfs::Archive, path: &str) -> Option<PartDefinition> {
    if !archive.contains(path) {
        return None;
    }
    let bytes = sii::decrypt(&archive.read(path).ok()??).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // A DLC's definition may include a file of the base game's (the trailer cables' physics):
    // nothing a part is known by, so it's left out.
    let mut read = |include: &str| {
        let bytes = archive.read(include).ok().flatten().unwrap_or_default();
        Some(String::from_utf8_lossy(&bytes).into_owned())
    };
    let expanded = sii::expand_includes(&text, path, &mut read).ok()?;
    PartDefinition::from_document(&sii::parse_text(&expanded).ok()?)
}

/// The small parts that go on other parts' own mounting points (lights on a light bar, horns on a
/// roof, things on a dashboard): every one an archive defines, by name (`light1.addon_hookup`).
/// They're many to a file, in pieces the game includes into one list.
pub fn hookup_definitions(archive: &mut hashfs::Archive) -> Vec<PartDefinition> {
    const FOLDER: &str = "/def/vehicle";
    let Ok(Some(listing)) = archive.list(FOLDER) else {
        return Vec::new();
    };
    listing
        .files
        .iter()
        .filter(|file| file.starts_with("addon_hookup_storage.") && file.ends_with(".sii"))
        .filter_map(|file| crate::read_document(archive, &format!("{FOLDER}/{file}")).ok())
        .flat_map(|document| {
            document
                .units()
                .iter()
                .filter(|unit| unit.kind == "accessory_hookup_data")
                .map(PartDefinition::from_unit)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_part() {
        let text = "SiiNunit\r\n{\r\naccessory_addon_data : low_p.acme.a1.f_bumper {\r\n name: \"@@bumper_low@@\"\r\n price: 900\r\n unlock: 4\r\n exterior_model: \"/vehicle/low.pmd\"\r\n interior_model: \"/vehicle/in.pmd\"\r\n look: painted\r\n suitable_for: 1\r\n suitable_for[0]: \"tall.acme.a1.cabin\"\r\n defaults: 1\r\n defaults[0]: \"/def/vehicle/truck/acme.a1/accessory/f_fender/low.sii\"\r\n}\r\n\r\n}\r\n";
        let document = sii::parse_text(text).expect("parses");
        let part = PartDefinition::from_document(&document).expect("a part");
        assert_eq!(part.id, "low_p.acme.a1.f_bumper");
        assert_eq!((part.price, part.unlock), (900, 4));
        assert_eq!(part.model.as_deref(), Some("/vehicle/low.pmd"));
        assert_eq!(
            (part.look.as_str(), part.variant.as_str()),
            ("painted", "default")
        );
        assert_eq!(part.suitable_for, ["tall.acme.a1.cabin"]);
        assert_eq!(part.defaults.len(), 1);
        assert!(!part.is_airbrush);
    }

    fn on(slot: &str, name: &str, needs: &[&str], clashes: &[&str]) -> MountedPart {
        let list = |items: &[&str]| items.iter().map(|item| item.to_string()).collect();
        MountedPart {
            slot: slot.to_string(),
            path: format!("/def/vehicle/truck/acme.a1/accessory/{slot}/{name}.sii"),
            definition: Arc::new(PartDefinition {
                id: format!("{name}.{slot}"),
                suitable_for: list(needs),
                conflict_with: list(clashes),
                ..PartDefinition::default()
            }),
        }
    }

    fn nothing(_: &str) -> Option<Arc<PartDefinition>> {
        None
    }

    fn none(_: &str) -> Vec<MountedPart> {
        Vec::new()
    }

    #[test]
    fn a_part_needs_one_of_each_kind_it_names() {
        let truck = [
            on("chassis", "long", &[], &[]),
            on("exhaust", "low", &[], &[]),
        ];
        let fits = |part: &MountedPart| swap_part(&truck, "cover", Some(part), &mut nothing, &none);
        assert!(fits(&on("cover", "a", &["long.chassis"], &[])).is_some());
        assert!(fits(&on("cover", "b", &["short.chassis"], &[])).is_none());
        // The right chassis, but made for another exhaust.
        let both = on("cover", "c", &["long.chassis", "high.exhaust"], &[]);
        assert!(fits(&both).is_none());
        // A kind the truck has none of doesn't matter.
        let other = on("cover", "d", &["long.chassis", "x.sunshade"], &[]);
        assert!(fits(&other).is_some());
        assert!(fits(&on("cover", "e", &[], &["low.exhaust"])).is_none());
    }

    #[test]
    fn a_new_part_brings_what_the_others_need() {
        let truck = [
            on("bumper", "high", &[], &[]),
            on("fender", "tall", &["high.bumper"], &[]),
        ];
        let low = on("bumper", "low", &[], &[]);
        // The fender wouldn't fit any more, and the bumper brings nothing.
        assert!(swap_part(&truck, "bumper", Some(&low), &mut nothing, &none).is_none());
        assert!(swap_part(&truck, "bumper", None, &mut nothing, &none).is_none());
        let short = on("fender", "short", &["low.bumper"], &[]);
        let mut definition = PartDefinition::clone(&low.definition);
        definition.defaults = vec![short.path.clone()];
        let low = MountedPart {
            definition: Arc::new(definition),
            ..low
        };
        let mut find = |path: &str| (path == short.path).then(|| short.definition.clone());
        let also = swap_part(&truck, "bumper", Some(&low), &mut find, &none).expect("fits");
        assert_eq!(also.len(), 1);
        assert_eq!((&also[0].slot[..], &also[0].path), ("fender", &short.path));
    }

    #[test]
    fn a_part_made_for_the_old_one_is_swapped_back() {
        // The chrome bumper brought its own grille; the plain one names none.
        let truck = [
            on("bumper", "chrome", &[], &[]),
            on("grille", "cut", &["chrome.bumper"], &[]),
        ];
        let plain = on("bumper", "plain", &[], &[]);
        let named = |name: &str, part: MountedPart| {
            let mut definition = PartDefinition::clone(&part.definition);
            definition.name = name.to_string();
            MountedPart {
                definition: Arc::new(definition),
                ..part
            }
        };
        let truck = truck.map(|part| named("Black", part));
        let grilles = [
            named("Cheap", on("grille", "other", &["chrome.bumper"], &[])),
            named("Chrome", on("grille", "shiny", &[], &["chrome.bumper"])),
            named("Black", on("grille", "whole", &[], &["chrome.bumper"])),
        ];
        let others = |slot: &str| match slot {
            "grille" => grilles.to_vec(),
            _ => Vec::new(),
        };
        let also = swap_part(&truck, "bumper", Some(&plain), &mut nothing, &others).expect("fits");
        // The one with the same name, before a cheaper one.
        let paths: Vec<&str> = also.iter().map(|part| part.path.as_str()).collect();
        assert_eq!(paths, [grilles[2].path.as_str()]);
        // Taking a part off never changes others.
        assert!(swap_part(&truck, "bumper", None, &mut nothing, &others).is_none());
    }

    #[test]
    fn a_part_takes_its_other_half_along() {
        let truck = [
            on("grille_cab", "grey", &[], &[]),
            on("grille_chassis", "grey", &[], &[]),
        ];
        let half = on("grille_chassis", "black", &[], &[]);
        let mut definition = PartDefinition::clone(&on("grille_cab", "black", &[], &[]).definition);
        definition.overrides = vec![half.path.clone()];
        let black = MountedPart {
            definition: Arc::new(definition),
            ..on("grille_cab", "black", &[], &[])
        };
        let mut find = |path: &str| (path == half.path).then(|| half.definition.clone());
        let also = swap_part(&truck, "grille_cab", Some(&black), &mut find, &none).expect("fits");
        assert_eq!(also.len(), 1);
        assert_eq!(also[0].path, half.path);
        // Half of it that can't be had: not offered.
        assert!(swap_part(&truck, "grille_cab", Some(&black), &mut nothing, &none).is_none());
    }

    #[test]
    fn what_was_already_wrong_isnt_held_against_a_part() {
        let truck = [on("mirror", "odd", &["gone.cabin"], &[])];
        let visor = on("visor", "a", &[], &[]);
        assert!(swap_part(&truck, "visor", Some(&visor), &mut nothing, &none).is_some());
    }
}
