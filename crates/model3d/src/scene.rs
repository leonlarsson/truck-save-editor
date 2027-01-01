//! A truck, coach or trailer put together from its parts. The chassis and the cabin
//! stand where they are; every other
//! part goes on the mounting point named after its slot (`…/accessory/f_bumper/…` on `f_bumper`),
//! which the chassis, the cabin or another part has. Wheels go on `wheel_f_0`, `wheel_f_1` …

use std::collections::HashMap;
use std::sync::Arc;

use save::VehicleAccessory;

use crate::library::Library;
use crate::material::{Material, Surface};
use crate::maths::{Quat, Vec3, add, combine, rotate, scale};
use crate::model::{Model, Vertex};

/// Where a model stands.
#[derive(Clone, Copy, Debug)]
struct Place {
    position: Vec3,
    turn: Quat,
    scale: f32,
}

impl Place {
    const ORIGIN: Place = Place {
        position: [0.0; 3],
        turn: [1.0, 0.0, 0.0, 0.0],
        scale: 1.0,
    };

    fn point(&self, point: Vec3) -> Vec3 {
        add(rotate(self.turn, scale(point, self.scale)), self.position)
    }

    /// A point on a model that stands here, as a place of its own.
    fn then(&self, position: Vec3, turn: Quat, size: f32) -> Place {
        Place {
            position: self.point(position),
            turn: combine(self.turn, turn),
            scale: self.scale * size,
        }
    }
}

/// How a model looks where it's put.
#[derive(Clone, Copy)]
struct Style<'a> {
    look: &'a str,
    variant: &'a str,
    /// The part's own colour, for materials that take one.
    colour: Option<Vec3>,
}

impl<'a> Style<'a> {
    fn of(definition: &'a gamedata::PartDefinition, colour: Option<Vec3>) -> Self {
        Self {
            look: &definition.look,
            variant: &definition.variant,
            colour,
        }
    }
}

pub(crate) struct Triangle {
    pub corners: [u32; 3],
    pub material: u32,
}

/// A whole truck, ready to draw.
#[derive(Default)]
pub struct Scene {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) triangles: Vec<Triangle>,
    pub(crate) materials: Vec<Arc<Material>>,
    /// The box it fills.
    pub(crate) low: Vec3,
    pub(crate) high: Vec3,
    /// Mounting points by name, as parts were put on.
    points: HashMap<String, Vec<Place>>,
    /// The slots its model has parts for.
    slots: Arc<Vec<String>>,
    /// Parts the game's files don't have: a mod's, or an uninstalled DLC's.
    pub missing: Vec<String>,
    /// Parts with nowhere to go on the outside, by their definitions.
    pub unplaced: Vec<String>,
}

/// No part reaches further than this from where it's put, in metres. A model of the game's (the
/// Wielton container chassis's tubes) has a few stray corners hundreds of metres away, which the
/// game never shows: counted, they'd make the trailer a dot.
const FARTHEST: f32 = 40.0;

fn is_stray(vertex: &Vertex) -> bool {
    !vertex.position.iter().all(|part| part.abs() < FARTHEST)
}

/// What a part's path says about it.
#[derive(Debug, PartialEq)]
enum Kind<'a> {
    /// The chassis or cabin: where the rest is mounted.
    Frame,
    /// A part on the mounting point of this name.
    Mounted(&'a str),
    /// Part of a wheel on a front (`f`) or rear (`r`) axle, or a coach's (`a`, `b`).
    Wheel(&'a str),
    /// Nothing to see from outside (the engine, the seats), or not drawn as a part (the paint).
    Unseen,
}

fn kind_of(path: &str) -> Kind<'_> {
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    match segments.as_slice() {
        ["def", "vehicle", "truck" | "bus", _model, folder, .., _file] => match *folder {
            "chassis" | "cabin" => Kind::Frame,
            "accessory" => match segments.get(5) {
                Some(slot) if segments.len() > 6 => Kind::Mounted(slot),
                _ => Kind::Unseen,
            },
            "badge" | "head_light" => Kind::Mounted(folder),
            _ => Kind::Unseen,
        },
        ["def", "vehicle", "trailer_owned", _model, folder, .., _file] => match *folder {
            "chassis" => Kind::Frame,
            // The chassis has a point for it, at the height of its floor.
            "body" => Kind::Mounted(folder),
            "accessory" => match segments.get(5) {
                Some(slot) if segments.len() > 6 => Kind::Mounted(slot),
                _ => Kind::Unseen,
            },
            _ => Kind::Unseen,
        },
        // A truck's or coach's wheels (`r_tire/…`), and a trailer's (`trailer_wheel/r_tire/…`).
        ["def", "vehicle", wheel, _file] | ["def", "vehicle", "trailer_wheel", wheel, _file] => {
            match wheel.split_once('_') {
                Some((axle, _)) if axle.len() == 1 => Kind::Wheel(axle),
                _ => Kind::Unseen,
            }
        }
        _ => Kind::Unseen,
    }
}

/// Whether a mounting point is for a slot. Its name is the slot's, often with something after it
/// that tells chassis and cabins apart (`sunshld_b`, `mirror_s`, `exhaust2`); one that starts like
/// two slots is the longer one's (`f_light_top` isn't `f_light`'s).
pub(crate) fn is_point_of(point: &str, slot: &str, slots: &[String]) -> bool {
    point.starts_with(slot)
        && !slots
            .iter()
            .any(|other| other.len() > slot.len() && point.starts_with(other.as_str()))
}

/// The model's own folder, from the path of one of its parts
/// (`/def/vehicle/truck/scania.s_2016`).
pub(crate) fn model_folder(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/def/vehicle/")?;
    let kind = ["truck/", "bus/", "trailer_owned/"]
        .iter()
        .find_map(|kind| rest.strip_prefix(kind))?;
    let end = path.len() - kind.len() + kind.find('/')?;
    path.get(..end)
}

impl Scene {
    /// Puts a vehicle together. The library reads what it hasn't read yet.
    pub fn assemble(library: &mut Library, parts: &[VehicleAccessory]) -> Self {
        let mut scene = Scene {
            low: [f32::MAX; 3],
            high: [f32::MIN; 3],
            ..Scene::default()
        };
        if let Some(folder) = parts.iter().find_map(|part| model_folder(&part.data_path)) {
            scene.slots = library.slots(folder);
        }
        let mut mounted: Vec<(&VehicleAccessory, &str)> = Vec::new();
        for part in parts {
            match kind_of(&part.data_path) {
                Kind::Frame => match model_of(library, &part.data_path) {
                    Some((model, definition)) => {
                        let style = Style::of(&definition, part.colour);
                        scene.put(library, &model, style, Place::ORIGIN);
                        for path in &definition.more_models {
                            if let Some(model) = library.model(path) {
                                scene.put(library, &model, style, Place::ORIGIN);
                            }
                        }
                    }
                    None => scene.missing.push(part.data_path.clone()),
                },
                Kind::Mounted(slot) => mounted.push((part, slot)),
                Kind::Wheel(_) | Kind::Unseen => {}
            }
        }
        // Parts hang on other parts' mounting points too, so those left over are tried again for
        // as long as a round puts something on.
        while !mounted.is_empty() {
            let before = mounted.len();
            mounted.retain(|(part, slot)| !scene.mount(library, part, slot));
            if mounted.len() == before {
                break;
            }
        }
        for (part, _) in mounted {
            let is_known = library.definition(&part.data_path).is_some();
            let list = if is_known {
                &mut scene.unplaced
            } else {
                &mut scene.missing
            };
            list.push(part.data_path.clone());
        }
        scene.put_wheels(library, parts);
        scene
    }

    /// Puts a row of trailers together, each with its own parts: a double, a B-double, or a trailer
    /// with a dolly between it and the next. One vehicle is a row of one.
    pub fn assemble_row(library: &mut Library, row: &[Vec<VehicleAccessory>]) -> Self {
        let mut vehicles = row.iter().map(|parts| Self::assemble(library, parts));
        let mut scene = vehicles.next().unwrap_or_default();
        // The end of the row: where the next one goes, and how far back it reaches.
        let (mut coupling, mut end) = (scene.coupling(), scene.high[2]);
        for (index, next) in vehicles.enumerate() {
            if next.is_empty() {
                scene.missing.extend(next.missing);
                continue;
            }
            // Its own hook (a kingpin, a drawbar's eye) goes on the one before's. Without them,
            // behind it.
            let along = match (coupling, next.point("hook")) {
                (Some(coupling), Some(hook)) => crate::maths::sub(coupling, hook),
                _ => [0.0, 0.0, end - next.low[2]],
            };
            coupling = next.coupling().map(|place| add(place, along));
            end = next.high[2] + along[2];
            scene.append(next, along, index + 1);
        }
        scene
    }

    fn point(&self, name: &str) -> Option<Vec3> {
        let places = self.points.get(name)?;
        places.first().map(|place| place.position)
    }

    /// Where the next trailer's hook goes: `s_hook`, `s_hook2` …
    fn coupling(&self) -> Option<Vec3> {
        let name = self.points.keys().filter(|name| name.starts_with("s_hook"));
        self.point(name.min()?)
    }

    /// Adds another vehicle, moved along, in the paint of its place in the row.
    fn append(&mut self, other: Scene, along: Vec3, place: usize) {
        let first = self.vertices.len() as u32;
        let first_material = self.materials.len() as u32;
        self.vertices
            .extend(other.vertices.into_iter().map(|vertex| Vertex {
                position: add(vertex.position, along),
                ..vertex
            }));
        self.triangles
            .extend(other.triangles.into_iter().map(|triangle| Triangle {
                corners: triangle.corners.map(|corner| corner + first),
                material: triangle.material + first_material,
            }));
        self.materials
            .extend(other.materials.into_iter().map(|material| {
                if material.surface != Surface::Paint {
                    return material;
                }
                let mut own = Material::clone(&material);
                own.painted_as = place;
                Arc::new(own)
            }));
        for axis in 0..3 {
            self.low[axis] = self.low[axis].min(other.low[axis] + along[axis]);
            self.high[axis] = self.high[axis].max(other.high[axis] + along[axis]);
        }
        self.missing.extend(other.missing);
        self.unplaced.extend(other.unplaced);
    }

    /// Whether the vehicle has somewhere to put a part of this slot.
    pub fn has_slot(&self, slot: &str) -> bool {
        self.points
            .keys()
            .any(|point| is_point_of(point, slot, &self.slots))
    }

    /// The names of every mounting point, for looking into a vehicle.
    pub fn points(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.points.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    /// Where a slot's parts go. The exterior and interior models name the same point, at the same
    /// place: each place counts once.
    fn places_of(&self, slot: &str) -> Vec<Place> {
        let mut places: Vec<Place> = Vec::new();
        for (_, found) in self
            .points
            .iter()
            .filter(|(point, _)| is_point_of(point, slot, &self.slots))
        {
            for place in found {
                let is_known = places.iter().any(|known| {
                    let apart = crate::maths::sub(known.position, place.position);
                    crate::maths::length(apart) < 0.001
                });
                if !is_known {
                    places.push(*place);
                }
            }
        }
        places
    }

    /// Puts a part on its mounting points, with what's mounted on it. False when there's nowhere
    /// to put it (yet).
    fn mount(&mut self, library: &mut Library, part: &VehicleAccessory, slot: &str) -> bool {
        let Some(definition) = library.definition(&part.data_path) else {
            return false;
        };
        let Some(path) = &definition.model else {
            // Only seen from inside.
            return true;
        };
        let places = self.places_of(slot);
        let Some(model) = library.model(path) else {
            return false;
        };
        if places.is_empty() {
            return false;
        }
        for place in places {
            let style = Style::of(&definition, part.colour);
            let own = self.put(library, &model, style, place);
            for path in &definition.more_models {
                if let Some(model) = library.model(path) {
                    self.put(library, &model, style, place);
                }
            }
            for (point, name) in &part.mounted {
                let small = library.hookup(name).and_then(|hookup| {
                    let model = library.model(hookup.model.as_deref()?)?;
                    Some((model, hookup))
                });
                if let (Some(place), Some((model, hookup))) = (own.get(point), small) {
                    self.put(library, &model, Style::of(&hookup, None), *place);
                }
            }
        }
        true
    }

    /// Where a wheel goes: `wheel_r_2`, or the first of those numbered on from it
    /// (`wheel_r_2_0`, `wheel_r_2_1`).
    fn wheel_place(&self, axle: &str, wheel: usize) -> Option<Place> {
        let name = format!("wheel_{axle}_{wheel}");
        let numbered = format!("{name}_");
        self.points
            .iter()
            .filter(|(point, _)| **point == name || point.starts_with(&numbered))
            .min_by_key(|(point, _)| point.as_str())
            .and_then(|(_, places)| places.first().copied())
    }

    /// The wheels: each part of them (tyre, rim, hub, nuts) from its first wheel up to where the
    /// next of its kind starts.
    fn put_wheels(&mut self, library: &mut Library, parts: &[VehicleAccessory]) {
        let folder = |part: &VehicleAccessory| {
            part.data_path
                .rsplit_once('/')
                .map_or(String::new(), |(folder, _)| folder.to_string())
        };
        for part in parts {
            let Kind::Wheel(axle) = kind_of(&part.data_path) else {
                continue;
            };
            let Some((model, definition)) = model_of(library, &part.data_path) else {
                continue;
            };
            let end = parts
                .iter()
                .filter(|other| other.offset > part.offset && folder(other) == folder(part))
                .map(|other| other.offset)
                .min()
                .unwrap_or(usize::MAX);
            let wheels: Vec<(usize, Place)> = (part.offset..end.min(part.offset + 16))
                .filter_map(|wheel| Some((wheel, self.wheel_place(axle, wheel)?)))
                .collect();
            for (wheel, place) in wheels {
                // Odd wheels are the other side's: the same wheel, turned around.
                let turn = if wheel % 2 == 1 {
                    [0.0, 0.0, 1.0, 0.0]
                } else {
                    Place::ORIGIN.turn
                };
                let place = Place {
                    position: place.position,
                    turn,
                    scale: 1.0,
                };
                self.put(library, &model, Style::of(&definition, part.colour), place);
            }
        }
    }

    /// Adds a model standing at a place. Returns its own mounting points.
    fn put(
        &mut self,
        library: &mut Library,
        model: &Model,
        style: Style,
        place: Place,
    ) -> HashMap<String, Place> {
        let first_material = self.materials.len() as u32;
        for path in model.materials(style.look) {
            let material = library.material(path);
            self.materials.push(match style.colour {
                Some(colour) if material.takes_part_colour => {
                    let mut painted = Material::clone(&material);
                    painted.colour =
                        std::array::from_fn(|part| painted.colour[part] * colour[part]);
                    Arc::new(painted)
                }
                _ => material,
            });
        }
        for piece in model.pieces(style.variant) {
            let material = first_material + piece.material as u32;
            let is_seen = self
                .materials
                .get(material as usize)
                .is_some_and(|material| material.surface != Surface::Hidden);
            if !is_seen {
                continue;
            }
            let first = self.vertices.len() as u32;
            for vertex in &piece.vertices {
                // A stray corner stands where the part is: no triangle uses it, and the picture
                // is fitted around every corner.
                let position = if is_stray(vertex) {
                    place.position
                } else {
                    place.point(vertex.position)
                };
                for axis in 0..3 {
                    self.low[axis] = self.low[axis].min(position[axis]);
                    self.high[axis] = self.high[axis].max(position[axis]);
                }
                self.vertices.push(Vertex {
                    position,
                    normal: rotate(place.turn, vertex.normal),
                    ..*vertex
                });
            }
            let is_whole = |corners: &&[u16; 3]| {
                corners.iter().all(|corner| {
                    let vertex = piece.vertices.get(usize::from(*corner));
                    vertex.is_some_and(|vertex| !is_stray(vertex))
                })
            };
            let whole = piece.triangles.iter().filter(is_whole);
            self.triangles.extend(whole.map(|corners| Triangle {
                corners: corners.map(|corner| first + u32::from(corner)),
                material,
            }));
        }
        let mut own = HashMap::new();
        for locator in model.locators(style.variant) {
            let point = place.then(locator.position, locator.turn, locator.scale);
            own.insert(locator.name.clone(), point);
            self.points
                .entry(locator.name.clone())
                .or_default()
                .push(point);
        }
        own
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// Whether there's anything to draw.
    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }
}

fn model_of(
    library: &mut Library,
    path: &str,
) -> Option<(Arc<Model>, Arc<gamedata::PartDefinition>)> {
    let definition = library.definition(path)?;
    let model = library.model(definition.model.as_deref()?)?;
    Some((model, definition))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_part_by_its_path() {
        let truck = |rest: &str| format!("/def/vehicle/truck/acme.a1/{rest}");
        assert_eq!(kind_of(&truck("chassis/4x2.sii")), Kind::Frame);
        assert_eq!(
            kind_of(&truck("accessory/tank/a.sii")),
            Kind::Mounted("tank")
        );
        assert_eq!(kind_of(&truck("badge/a.sii")), Kind::Mounted("badge"));
        assert_eq!(kind_of(&truck("engine/a.sii")), Kind::Unseen);
        assert_eq!(kind_of(&truck("data.sii")), Kind::Unseen);
        assert_eq!(kind_of("/def/vehicle/r_tire/1.sii"), Kind::Wheel("r"));
        assert_eq!(kind_of("/def/vehicle/a_hub/1.sii"), Kind::Wheel("a"));
        assert_eq!(kind_of("nonsense"), Kind::Unseen);
        let trailer = |rest: &str| format!("/def/vehicle/trailer_owned/acme.box/{rest}");
        assert_eq!(kind_of(&trailer("chassis/3a.sii")), Kind::Frame);
        assert_eq!(kind_of(&trailer("body/van.sii")), Kind::Mounted("body"));
        assert_eq!(
            kind_of(&trailer("accessory/r_bumper/a.sii")),
            Kind::Mounted("r_bumper")
        );
        assert_eq!(kind_of(&trailer("paint_job/a.sii")), Kind::Unseen);
        assert_eq!(
            kind_of("/def/vehicle/trailer_wheel/r_tire/1.sii"),
            Kind::Wheel("r")
        );
        assert_eq!(
            model_folder(&trailer("data.sii")),
            Some("/def/vehicle/trailer_owned/acme.box")
        );
    }

    #[test]
    fn the_next_trailer_goes_behind_in_its_own_paint() {
        let trailer = || Scene {
            vertices: vec![
                Vertex {
                    position: [0.0, 1.0, 2.0],
                    normal: [0.0, 1.0, 0.0],
                    uv: [0.0; 2],
                    paint_uv: [0.0; 2],
                };
                3
            ],
            triangles: vec![Triangle {
                corners: [0, 1, 2],
                material: 0,
            }],
            materials: vec![Arc::new(Material {
                surface: Surface::Paint,
                ..Material::default()
            })],
            low: [0.0, 1.0, -5.0],
            high: [0.0, 1.0, 2.0],
            ..Scene::default()
        };
        let mut row = trailer();
        row.append(trailer(), [0.0, 0.0, 8.0], 1);
        assert_eq!(row.triangles[1].corners, [3, 4, 5]);
        assert_eq!(row.vertices[3].position, [0.0, 1.0, 10.0]);
        let painted: Vec<usize> = row.materials.iter().map(|m| m.painted_as).collect();
        assert_eq!(painted, [0, 1]);
        assert_eq!((row.low[2], row.high[2]), (-5.0, 10.0));
    }

    #[test]
    fn corners_far_from_the_part_are_stray() {
        let at = |position: Vec3| Vertex {
            position,
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            paint_uv: [0.0; 2],
        };
        assert!(!is_stray(&at([1.3, 4.0, -13.6])));
        assert!(is_stray(&at([0.0, 700.0, 0.0])));
        assert!(is_stray(&at([f32::NAN, 0.0, 0.0])));
    }

    #[test]
    fn a_point_is_for_the_longest_slot_it_starts_with() {
        let slots = ["f_light", "f_light_top", "mirror"].map(str::to_string);
        let is_for = |point: &str, slot: &str| is_point_of(point, slot, &slots);
        assert!(is_for("f_light", "f_light") && is_for("f_light_b", "f_light"));
        assert!(is_for("mirror_s", "mirror") && is_for("mirror2", "mirror"));
        assert!(!is_for("f_light_top", "f_light") && is_for("f_light_top", "f_light_top"));
        assert!(!is_for("mirror", "f_light"));
    }

    #[test]
    fn finds_a_parts_model() {
        let part = "/def/vehicle/truck/acme.a1/accessory/tank/a.sii";
        assert_eq!(model_folder(part), Some("/def/vehicle/truck/acme.a1"));
        assert_eq!(model_folder("/def/vehicle/f_tire/1.sii"), None);
    }
}
