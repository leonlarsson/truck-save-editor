//! What a vehicle's parts can be changed to: every part the game has for its model and wheels,
//! and, slot by slot, those that fit with the rest of it.

use std::collections::BTreeSet;

use gamedata::MountedPart;
use save::VehicleAccessory;

use crate::library::{Library, ModelPart};
use crate::scene::{Scene, is_point_of, model_folder};

/// The name plates in the windscreen: a unit of their own kind, with the text on them.
const NAME_PLATES: [&str; 2] = ["drv_plate", "codrv_plate"];

pub struct Workshop {
    /// Every part the game has for the vehicle's slots.
    parts: Vec<ModelPart>,
    /// The slots it has a place for, and those that can't be empty.
    slots: Vec<String>,
    required: Vec<String>,
}

/// A part that fits a slot, and the others that change with it.
pub struct Choice<'a> {
    pub part: &'a ModelPart,
    pub also: Vec<MountedPart>,
}

impl Workshop {
    /// Reads the parts there are for a vehicle put together as `scene` (a second or less).
    pub fn read(library: &mut Library, parts: &[VehicleAccessory], scene: &Scene) -> Self {
        let Some(model) = parts.iter().find_map(|part| model_folder(&part.data_path)) else {
            return Self {
                parts: Vec::new(),
                slots: Vec::new(),
                required: Vec::new(),
            };
        };
        let known = library.slots(model);
        let inside = points_inside(library, parts);
        let used: BTreeSet<&str> = parts
            .iter()
            .filter_map(|part| save::accessory_slot(&part.data_path))
            .collect();
        let has_place = |slot: &str| {
            used.contains(slot)
                || scene.has_slot(slot)
                || inside.iter().any(|point| is_point_of(point, slot, &known))
        };
        let mut folders: Vec<String> = known
            .iter()
            .filter(|slot| !NAME_PLATES.contains(&slot.as_str()) && has_place(slot))
            .map(|slot| format!("{model}/accessory/{slot}"))
            .collect();
        // Wheel parts, shared by every model: only the kinds it has.
        let wheels = used
            .iter()
            .filter(|slot| slot.as_bytes().get(1) == Some(&b'_'));
        let wheels: Vec<String> = wheels
            .map(|slot| format!("/def/vehicle/{slot}"))
            .filter(|folder| {
                parts
                    .iter()
                    .any(|part| part.data_path.starts_with(&format!("{folder}/")))
            })
            .collect();
        let mut required = library.required_slots(model);
        required.extend(
            wheels
                .iter()
                .filter_map(|folder| folder.rsplit('/').next())
                .filter(|slot| !slot.ends_with("_cover"))
                .map(str::to_string),
        );
        folders.extend(wheels);
        // What the cab or chassis comes with is never missing on the trucks of real saves, whether
        // or not the game says it's required: swapped, not taken off.
        for part in parts {
            if part.data_path.contains("/chassis/") || part.data_path.contains("/cabin/") {
                let definition = library.definition(&part.data_path);
                let brought = definition.iter().flat_map(|frame| &frame.defaults);
                required.extend(
                    brought
                        .filter_map(|path| save::accessory_slot(path))
                        .map(str::to_string),
                );
            }
        }
        let parts = library.parts_in(&folders);
        let slots = folders
            .iter()
            .filter_map(|folder| folder.rsplit('/').next())
            // A slot of parts without names follows another (see `PartDefinition::overrides`).
            .filter(|slot| {
                parts
                    .iter()
                    .any(|part| part.slot == *slot && !part.definition.name.is_empty())
            })
            .map(str::to_string)
            .collect();
        Self {
            parts,
            slots,
            required,
        }
    }

    /// The slots that take a part, in the game's order of names.
    pub fn slots(&self) -> &[String] {
        &self.slots
    }

    /// Every part there is for its slots, fitting or not.
    pub fn parts(&self) -> &[ModelPart] {
        &self.parts
    }

    /// A part that goes in a slot, to show what an empty one is for.
    pub fn example(&self, slot: &str) -> Option<&ModelPart> {
        self.parts
            .iter()
            .find(|part| part.slot == slot && !part.definition.name.is_empty())
    }

    pub fn part(&self, path: &str) -> Option<&ModelPart> {
        self.parts.iter().find(|part| part.path == path)
    }

    /// The parts of a slot that fit with the vehicle's others (`worn`), cheapest first.
    /// `is_allowed` says which DLCs' parts may be used; what it has now always may.
    pub fn choices(
        &self,
        worn: &[MountedPart],
        slot: &str,
        is_allowed: &dyn Fn(Option<&str>) -> bool,
    ) -> Vec<Choice<'_>> {
        let is_worn = |path: &str| worn.iter().any(|part| part.path == path);
        let mut find = |path: &str| {
            self.part(path)
                .filter(|part| is_allowed(part.dlc.as_deref()))
                .map(|part| part.definition.clone())
        };
        // What could take the place of a part made for the one that goes.
        let others = |slot: &str| -> Vec<MountedPart> {
            self.parts
                .iter()
                .filter(|part| {
                    part.slot == slot
                        && !part.definition.name.is_empty()
                        && part.definition.overrides.is_empty()
                        && is_allowed(part.dlc.as_deref())
                })
                .map(|part| MountedPart {
                    slot: slot.to_string(),
                    path: part.path.clone(),
                    definition: part.definition.clone(),
                })
                .collect()
        };
        self.parts
            .iter()
            .filter(|part| part.slot == slot)
            .filter_map(|part| {
                if is_worn(&part.path) {
                    return Some(Choice {
                        part,
                        also: Vec::new(),
                    });
                }
                if part.definition.name.is_empty() || !is_allowed(part.dlc.as_deref()) {
                    return None;
                }
                let new = MountedPart {
                    slot: slot.to_string(),
                    path: part.path.clone(),
                    definition: part.definition.clone(),
                };
                let also = gamedata::swap_part(worn, slot, Some(&new), &mut find, &others)?;
                Some(Choice { part, also })
            })
            .collect()
    }

    /// Whether a slot can be left empty with the vehicle's other parts.
    pub fn can_be_empty(&self, worn: &[MountedPart], slot: &str) -> bool {
        let brings_others = worn
            .iter()
            .any(|part| part.slot == slot && !part.definition.overrides.is_empty());
        !brings_others
            && !self.required.iter().any(|required| required == slot)
            && gamedata::swap_part(worn, slot, None, &mut |_| None, &|_| Vec::new()).is_some()
    }
}

/// A vehicle's parts with their definitions, for the rules about what fits with what. Parts the
/// game's files don't have (a mod's) are left out: nothing is known of them.
pub fn worn_parts(library: &mut Library, parts: &[VehicleAccessory]) -> Vec<MountedPart> {
    parts
        .iter()
        .filter_map(|part| {
            let definition = library.definition(&part.data_path)?;
            let slot = save::accessory_slot(&part.data_path)
                // The chassis, cabin and the like: no slot of theirs is changed here.
                .unwrap_or(&part.data_path)
                .to_string();
            Some(MountedPart {
                slot,
                path: part.data_path.clone(),
                definition,
            })
        })
        .collect()
}

/// The mounting points inside the cab: the interior's own, and those of what's in it.
fn points_inside(library: &mut Library, parts: &[VehicleAccessory]) -> BTreeSet<String> {
    let mut points = BTreeSet::new();
    for part in parts {
        let is_interior = part.data_path.contains("/interior/");
        let Some(definition) = library.definition(&part.data_path) else {
            continue;
        };
        if is_interior || definition.interior_model.is_some() {
            points.extend(library.mounts(&definition));
        }
    }
    points
}
