//! A vehicle's parts: one slot's part swapped, added or taken off, and everything a truck is made
//! of and painted in (its outfit) put on another of the same model.
//!
//! Each part is a unit of its own in the vehicle's `accessories[]`, known by the definition its
//! `data_path` names; its slot is that definition's folder (`…/accessory/f_bumper/…`). The small
//! things on a part's own mounting points (lights on a bar) are two lists in step on the part's
//! unit: `slot_name[]` and `slot_hookup[]`.
//!
//! `wheels_wear[]` and `wheels_wear_unfixable[]` have an item for each pair of wheels, or none at
//! all on a truck that's never been driven. An outfit with another number of axles leaves them
//! empty, as on a new truck.

use std::collections::HashMap;

use sii::{Document, Unit, Value, value};

/// A part to put in a slot.
#[derive(Clone, Debug, PartialEq)]
pub struct NewAccessory {
    /// Its definition (`/def/vehicle/truck/scania.s_2016/accessory/f_bumper/low_p.sii`).
    pub data_path: String,
    /// What it costs: what the game pays back for it.
    pub price: i64,
    /// The mounting points it has: what's on the part before it stays on those.
    pub mounts: Vec<String>,
}

/// The slot a part goes in, from its definition's path: an add-on's (`f_bumper` of
/// `…/accessory/f_bumper/low_p.sii`), or a wheel part's (`f_tire` of `/def/vehicle/f_tire/1.sii`),
/// which every axle of its kind has.
pub fn accessory_slot(data_path: &str) -> Option<&str> {
    let rest = match data_path.split_once("/accessory/") {
        Some((_, rest)) => rest,
        None => data_path.strip_prefix("/def/vehicle/")?,
    };
    let (slot, file) = rest.split_once('/')?;
    (!file.contains('/')).then_some(slot)
}

fn path_of(unit: &Unit) -> String {
    unit.single("data_path")
        .map(|path| value::parse_string(path).into_owned())
        .unwrap_or_default()
}

/// The accessories in a vehicle's slot, by id: one, or a wheel part's for each axle.
fn in_slot(document: &Document, vehicle: &str, slot: &str) -> Vec<String> {
    document
        .unit(vehicle)
        .map(|unit| unit.items("accessories"))
        .unwrap_or_default()
        .iter()
        .filter(|id| {
            document
                .unit(id)
                .is_some_and(|unit| accessory_slot(&path_of(unit)) == Some(slot))
        })
        .cloned()
        .collect()
}

/// The definition of the part in a vehicle's slot, if there's one (a wheel part's: its first
/// axle's).
pub fn slot_part(document: &Document, vehicle: &str, slot: &str) -> Option<String> {
    let id = in_slot(document, vehicle, slot).into_iter().next()?;
    document.unit(&id).map(path_of)
}

fn quoted(text: &str) -> String {
    let clean: String = text.chars().filter(|c| *c != '"').collect();
    format!("\"{clean}\"")
}

fn set_if_present(unit: &mut Unit, field: &str, value: Value) {
    if let Some(field) = unit.fields.iter_mut().find(|known| known.name == field) {
        field.value = value;
    }
}

/// Makes an accessory's unit the new part, keeping what's mounted where the new part has the same
/// mounting point.
fn become_part(unit: &mut Unit, part: &NewAccessory) {
    let (names, things): (Vec<String>, Vec<String>) = unit
        .items("slot_name")
        .iter()
        .cloned()
        .zip(unit.items("slot_hookup").iter().cloned())
        .filter(|(name, _)| {
            part.mounts
                .iter()
                .any(|mount| *mount == value::parse_string(name))
        })
        .unzip();
    set_if_present(unit, "slot_name", Value::Array(names));
    set_if_present(unit, "slot_hookup", Value::Array(things));
    set_if_present(unit, "data_path", Value::single(quoted(&part.data_path)));
    set_if_present(unit, "refund", Value::single(part.price.max(0).to_string()));
    // Older saves keep each part's wear on it: a new part has none.
    set_if_present(unit, "wear", Value::single("0"));
}

/// Puts a part in a vehicle's slot, or empties it. `false` when there's nothing to change, or no
/// add-on in the save to make a new one like.
pub(crate) fn set_accessory(
    document: &mut Document,
    vehicle: &str,
    slot: &str,
    part: Option<&NewAccessory>,
) -> bool {
    let current = in_slot(document, vehicle, slot);
    match (current.is_empty(), part) {
        (false, Some(part)) => {
            for id in current {
                let Some(mut unit) = document.unit(&id).cloned() else {
                    continue;
                };
                become_part(&mut unit, part);
                if let Some(mut target) = document.unit_mut(&id) {
                    for field in unit.fields {
                        target.set(&field.name, field.value);
                    }
                }
            }
            true
        }
        (false, None) => {
            let Some(mut unit) = document.unit_mut(vehicle) else {
                return false;
            };
            let kept: Vec<String> = unit
                .get("accessories")
                .map(|value| value.items().to_vec())
                .unwrap_or_default()
                .into_iter()
                .filter(|other| !current.contains(other))
                .collect();
            unit.set("accessories", Value::Array(kept));
            crate::drop_unreachable(document);
            true
        }
        (true, Some(part)) => {
            // Made like one this save already has, so it has the fields this version writes.
            let like = document
                .units_of_kind("vehicle_addon_accessory")
                .next()
                .cloned();
            let (Some(like), Some(owner)) = (like, document.unit(vehicle).cloned()) else {
                return false;
            };
            let Some(id) = document.unused_nameless_ids(1).pop() else {
                return false;
            };
            let mut unit = Unit::new(like.kind.clone(), id.clone());
            unit.fields = like.fields;
            set_if_present(&mut unit, "slot_name", Value::Array(Vec::new()));
            set_if_present(&mut unit, "slot_hookup", Value::Array(Vec::new()));
            set_if_present(&mut unit, "paint_color", Value::single("(1, 1, 1)"));
            become_part(&mut unit, part);
            document.push(unit);
            if let Some(mut vehicle) = document.unit_mut(vehicle) {
                vehicle.set(
                    "accessories",
                    crate::copies::push_item(&owner, "accessories", &id),
                );
            }
            true
        }
        (true, None) => false,
    }
}

/// Everything a truck or coach is made of and painted in, to put on another of its model.
#[derive(Clone, Debug, PartialEq)]
pub struct Outfit {
    /// The model it's for (`scania.s_2016`).
    pub model: String,
    /// Its accessories, in the vehicle's order.
    units: Vec<Unit>,
}

impl Outfit {
    /// The definitions its parts are.
    pub fn paths(&self) -> Vec<String> {
        self.units.iter().map(path_of).collect()
    }

    fn axles(&self) -> usize {
        axles(self.units.iter())
    }
}

/// Why an outfit can't go on a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutfitProblem {
    /// The vehicle is another model (or not one this knows).
    OtherModel,
    /// It's from a save another version of the game made, which keeps parts differently.
    OtherFormat,
}

/// The pairs of wheels: one tyre part for each.
fn axles<'a>(units: impl Iterator<Item = &'a Unit>) -> usize {
    units
        .filter(|unit| path_of(unit).contains("_tire/"))
        .count()
}

fn accessories<'a>(document: &'a Document, vehicle: &str) -> Vec<&'a Unit> {
    document
        .unit(vehicle)
        .map(|unit| unit.items("accessories"))
        .unwrap_or_default()
        .iter()
        .filter_map(|id| document.unit(id))
        .collect()
}

fn model_of<'a>(units: impl IntoIterator<Item = &'a Unit>) -> Option<String> {
    units.into_iter().find_map(|unit| {
        let path = path_of(unit);
        let (_, model) = path.strip_suffix("/data.sii")?.rsplit_once('/')?;
        Some(model.to_string())
    })
}

/// A truck's or coach's outfit.
pub fn outfit(document: &Document, vehicle: &str) -> Option<Outfit> {
    let units = accessories(document, vehicle);
    Some(Outfit {
        model: model_of(units.iter().copied())?,
        units: units.into_iter().cloned().collect(),
    })
}

fn field_names(unit: &Unit) -> Vec<&str> {
    unit.fields
        .iter()
        .map(|field| field.name.as_str())
        .collect()
}

/// Whether an outfit can go on a vehicle.
pub fn can_wear(document: &Document, vehicle: &str, outfit: &Outfit) -> Result<(), OutfitProblem> {
    let current = accessories(document, vehicle);
    if model_of(current.iter().copied()).as_ref() != Some(&outfit.model) {
        return Err(OutfitProblem::OtherModel);
    }
    let is_like_ours = outfit.units.iter().all(|unit| {
        document
            .units_of_kind(&unit.kind)
            .next()
            .is_none_or(|ours| field_names(ours) == field_names(unit))
    });
    // A kind this save has none of can't be compared; the ones it has say which version it is.
    if is_like_ours {
        Ok(())
    } else {
        Err(OutfitProblem::OtherFormat)
    }
}

/// Puts an outfit on a vehicle, in place of everything it was made of.
pub(crate) fn wear_outfit(document: &mut Document, vehicle: &str, outfit: &Outfit) -> bool {
    if can_wear(document, vehicle, outfit).is_err() {
        return false;
    }
    let had = axles(accessories(document, vehicle).into_iter());
    let new_ids = document.unused_nameless_ids(outfit.units.len());
    let no_references = HashMap::new();
    for (unit, id) in outfit.units.iter().zip(&new_ids) {
        document.push(crate::copies::renamed(unit, id, &no_references));
    }
    if let Some(mut unit) = document.unit_mut(vehicle) {
        unit.set("accessories", Value::Array(new_ids));
        if had != outfit.axles() {
            for field in ["wheels_wear", "wheels_wear_unfixable"] {
                if unit.get(field).is_some() {
                    unit.set(field, Value::Array(Vec::new()));
                }
            }
        }
    }
    // The parts it had hang from nothing now.
    crate::drop_unreachable(document);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{VehicleEdit, apply_vehicle_edit, vehicle_accessories};

    const ROOT: &str = "/def/vehicle/truck/acme.a1";

    fn part(id: &str, path: &str, mounts: &[(&str, &str)]) -> String {
        let count = mounts.len();
        let list = |name: &str, items: Vec<&str>| {
            items
                .iter()
                .enumerate()
                .map(|(at, item)| format!(" {name}[{at}]: {item}\n"))
                .collect::<String>()
        };
        format!(
            "vehicle_addon_accessory : {id} {{\n slot_name: {count}\n{} slot_hookup: {count}\n{} paint_color: (1, 1, 1)\n data_path: \"{path}\"\n refund: 5\n}}\n\n",
            list("slot_name", mounts.iter().map(|(name, _)| *name).collect()),
            list(
                "slot_hookup",
                mounts.iter().map(|(_, thing)| *thing).collect()
            ),
        )
    }

    /// Two trucks of one model: the first with a light bar, two lights on it, and two axles.
    fn sample() -> Document {
        let text = format!(
            "SiiNunit\n{{\neconomy : _nameless.1 {{\n player: _nameless.2\n}}\n\nplayer : _nameless.2 {{\n trucks: 2\n trucks[0]: _nameless.a\n trucks[1]: _nameless.b\n}}\n\nvehicle : _nameless.a {{\n accessories: 4\n accessories[0]: _nameless.a1\n accessories[1]: _nameless.a2\n accessories[2]: _nameless.a3\n accessories[3]: _nameless.a4\n wheels_wear: 2\n wheels_wear[0]: 0\n wheels_wear[1]: 0\n}}\n\nvehicle : _nameless.b {{\n accessories: 2\n accessories[0]: _nameless.b1\n accessories[1]: _nameless.b2\n wheels_wear: 1\n wheels_wear[0]: 0\n}}\n\n{}{}{}{}{}{}}}\n",
            part("_nameless.a1", &format!("{ROOT}/data.sii"), &[]),
            part(
                "_nameless.a2",
                &format!("{ROOT}/accessory/r_grill/bar.sii"),
                &[
                    ("slot_0", "light.addon_hookup"),
                    ("slot_5", "horn.addon_hookup")
                ]
            ),
            part("_nameless.a3", "/def/vehicle/f_tire/1.sii", &[]),
            part("_nameless.a4", "/def/vehicle/r_tire/1.sii", &[]),
            part("_nameless.b1", &format!("{ROOT}/data.sii"), &[]),
            part("_nameless.b2", "/def/vehicle/f_tire/1.sii", &[]),
        );
        sii::parse_text(&text).expect("the sample parses")
    }

    fn edit(slot: &str, part: Option<NewAccessory>) -> VehicleEdit {
        VehicleEdit::Accessory {
            vehicle: "_nameless.a".to_string(),
            slot: slot.to_string(),
            part,
        }
    }

    #[test]
    fn a_swapped_part_keeps_what_still_has_a_place() {
        let mut document = sample();
        let path = format!("{ROOT}/accessory/r_grill/other.sii");
        let part = NewAccessory {
            data_path: path.clone(),
            price: 900,
            mounts: vec!["slot_0".to_string(), "slot_1".to_string()],
        };
        assert!(apply_vehicle_edit(
            &mut document,
            &edit("r_grill", Some(part))
        ));
        let parts = vehicle_accessories(&document, "_nameless.a");
        assert_eq!(parts.len(), 4);
        assert_eq!(
            (&parts[1].id[..], &parts[1].data_path),
            ("_nameless.a2", &path)
        );
        let light = ("slot_0".to_string(), "light.addon_hookup".to_string());
        assert_eq!(parts[1].mounted, [light]);
        let unit = document.unit("_nameless.a2").expect("the bar");
        assert_eq!(unit.single("refund"), Some("900"));
    }

    #[test]
    fn a_part_is_added_and_taken_off() {
        let mut document = sample();
        let part = NewAccessory {
            data_path: format!("{ROOT}/accessory/sunshld/a.sii"),
            price: 10,
            mounts: Vec::new(),
        };
        assert!(apply_vehicle_edit(
            &mut document,
            &edit("sunshld", Some(part.clone()))
        ));
        let parts = vehicle_accessories(&document, "_nameless.a");
        assert_eq!(
            parts.last().map(|added| &added.data_path),
            Some(&part.data_path)
        );
        assert!(parts.last().is_some_and(|added| added.mounted.is_empty()));
        let added = parts
            .last()
            .map(|added| added.id.clone())
            .unwrap_or_default();

        assert!(apply_vehicle_edit(&mut document, &edit("sunshld", None)));
        assert_eq!(vehicle_accessories(&document, "_nameless.a").len(), 4);
        assert!(document.unit(&added).is_none(), "its unit goes too");
        assert!(!apply_vehicle_edit(&mut document, &edit("sunshld", None)));
    }

    #[test]
    fn a_wheel_part_changes_on_every_axle_of_its_kind() {
        let mut document = sample();
        let path = "/def/vehicle/f_tire/2.sii";
        assert_eq!(accessory_slot(path), Some("f_tire"));
        assert_eq!(accessory_slot(&format!("{ROOT}/data.sii")), None);
        let part = NewAccessory {
            data_path: path.to_string(),
            price: 1,
            mounts: Vec::new(),
        };
        // A second front axle.
        if let Some(mut second) = document.unit_mut("_nameless.a4") {
            second.set("data_path", Value::single("\"/def/vehicle/f_tire/1.sii\""));
        }
        assert!(apply_vehicle_edit(
            &mut document,
            &edit("f_tire", Some(part))
        ));
        let tyres = vehicle_accessories(&document, "_nameless.a")
            .into_iter()
            .filter(|part| part.data_path == path)
            .count();
        assert_eq!(tyres, 2);
    }

    #[test]
    fn an_outfit_goes_on_another_truck_of_its_model() {
        let mut document = sample();
        let worn = outfit(&document, "_nameless.a").expect("an outfit");
        assert_eq!(worn.model, "acme.a1");
        let edit = VehicleEdit::Outfit {
            vehicle: "_nameless.b".to_string(),
            outfit: std::sync::Arc::new(worn.clone()),
        };
        assert!(apply_vehicle_edit(&mut document, &edit));
        // The same parts, as units of its own; the first truck's are untouched.
        let looks = |vehicle: &str| -> Vec<(String, Vec<(String, String)>)> {
            vehicle_accessories(&document, vehicle)
                .into_iter()
                .map(|part| (part.data_path, part.mounted))
                .collect()
        };
        assert_eq!(looks("_nameless.a"), looks("_nameless.b"));
        assert!(document.unit("_nameless.a2").is_some());
        assert!(document.unit("_nameless.b1").is_none());
        // Another number of axles: the wheels' wear starts over.
        let truck = document.unit("_nameless.b").expect("the truck");
        assert!(truck.items("wheels_wear").is_empty());
    }

    #[test]
    fn an_outfit_stays_off_other_models_and_formats() {
        let document = sample();
        let worn = outfit(&document, "_nameless.a").expect("an outfit");
        let other = Outfit {
            model: "acme.b2".to_string(),
            ..worn.clone()
        };
        let problem = can_wear(&document, "_nameless.b", &other);
        assert_eq!(problem, Err(OutfitProblem::OtherModel));
        let mut older = worn;
        for unit in &mut older.units {
            unit.fields.retain(|field| field.name != "paint_color");
        }
        let problem = can_wear(&document, "_nameless.b", &older);
        assert_eq!(problem, Err(OutfitProblem::OtherFormat));
    }
}
