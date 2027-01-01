//! The installed game's files as the models need them: definitions, models, materials and
//! textures, each read once and kept, so changing one part only reads that part.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gamedata::PartDefinition;

use crate::material::Material;
use crate::model::Model;

/// A picture's pixels (red, green, blue, alpha), no larger than `LARGEST` a side.
#[derive(Debug)]
pub struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

/// Textures come up to 4096 pixels a side; a truck on screen shows far fewer.
const LARGEST: usize = 1024;

impl Picture {
    pub(crate) fn new(width: usize, height: usize, pixels: Vec<[u8; 4]>) -> Option<Self> {
        (width > 0 && height > 0 && pixels.len() == width * height).then_some(Self {
            width,
            height,
            pixels,
        })
    }

    /// Half as wide and high, each pixel the average of four.
    fn halved(&self) -> Self {
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let pixels = (0..width * height)
            .map(|index| {
                let (x, y) = (index % width * 2, index / width * 2);
                let mut sum = [0u16; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let pixel = self.pixel(x + dx, y + dy);
                    for (total, part) in sum.iter_mut().zip(pixel) {
                        *total += u16::from(part);
                    }
                }
                sum.map(|total| (total / 4) as u8)
            })
            .collect();
        Self {
            width,
            height,
            pixels,
        }
    }

    /// A pixel; outside the picture, the one at its edge.
    fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let at = y.min(self.height - 1) * self.width + x.min(self.width - 1);
        self.pixels.get(at).copied().unwrap_or_default()
    }

    /// The colour at a place from 0 to 1, repeating outside it, blended between pixels.
    pub(crate) fn sample(&self, [u, v]: [f32; 2]) -> [f32; 4] {
        let x = (u - u.floor()) * self.width as f32 - 0.5;
        let y = (v - v.floor()) * self.height as f32 - 0.5;
        let (left, top) = (x.floor(), y.floor());
        let (across, down) = (x - left, y - top);
        let wrap = |value: f32, size: usize| (value as isize).rem_euclid(size as isize) as usize;
        let (x0, x1) = (wrap(left, self.width), wrap(left + 1.0, self.width));
        let (y0, y1) = (wrap(top, self.height), wrap(top + 1.0, self.height));
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| self.pixel(x, y));
        std::array::from_fn(|part| {
            let [a, b, c, d] = corners.map(|corner| f32::from(corner[part]));
            let upper = a + (b - a) * across;
            let lower = c + (d - c) * across;
            (upper + (lower - upper) * down) / 255.0
        })
    }
}

/// One of the parts a model can have.
#[derive(Clone, Debug)]
pub struct ModelPart {
    /// Its definition's path (`/def/vehicle/truck/scania.s_2016/accessory/f_bumper/low_p.sii`).
    pub path: String,
    /// The slot it goes in (`f_bumper`).
    pub slot: String,
    /// The DLC it comes with; `None` for the base game's.
    pub dlc: Option<String>,
    pub definition: Arc<PartDefinition>,
}

/// The game's archives and what's been read from them.
pub struct Library {
    archives: Vec<hashfs::Archive>,
    definitions: HashMap<String, Option<Arc<PartDefinition>>>,
    /// The small parts on other parts' mounting points, by name; read when first asked for.
    hookups: Option<HashMap<String, Arc<PartDefinition>>>,
    models: HashMap<String, Option<Arc<Model>>>,
    materials: HashMap<String, Arc<Material>>,
    pictures: HashMap<String, Option<Arc<Picture>>>,
    slots: HashMap<String, Arc<Vec<String>>>,
    /// Each archive's DLC, in the archives' order; read when first asked for.
    dlcs: Option<Vec<Option<String>>>,
    paths: Vec<PathBuf>,
}

/// Archives with nothing a vehicle is made of: the map, sounds and the game's text.
fn is_needed(name: &str) -> bool {
    name.ends_with(".scs")
        && !["base_map", "base_cfg", "effect", "locale", "version"]
            .iter()
            .any(|other| name.starts_with(other))
}

impl Library {
    /// Opens the game's archives (a few tenths of a second). One that can't be opened is skipped.
    pub fn open(install_dir: &Path) -> Self {
        let mut paths: Vec<_> = std::fs::read_dir(install_dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(is_needed)
            })
            .collect();
        // The base game's first (`base…`, `def`): most files are there.
        paths.sort_by_key(|path| {
            let is_dlc = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("dlc_"));
            (is_dlc, path.clone())
        });
        let (paths, archives) = paths
            .into_iter()
            .filter_map(|path| {
                let archive = hashfs::Archive::open(&path).ok()?;
                Some((path, archive))
            })
            .unzip();
        Self {
            archives,
            paths,
            dlcs: None,
            definitions: HashMap::new(),
            hookups: None,
            models: HashMap::new(),
            materials: HashMap::new(),
            pictures: HashMap::new(),
            slots: HashMap::new(),
        }
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.archives
            .iter_mut()
            .find(|archive| archive.contains(path))?
            .read(path)
            .ok()?
    }

    /// A part's definition (`None` for a mod's, or one from a DLC that isn't installed).
    pub fn definition(&mut self, path: &str) -> Option<Arc<PartDefinition>> {
        if let Some(known) = self.definitions.get(path) {
            return known.clone();
        }
        let found = self
            .archives
            .iter_mut()
            .find_map(|archive| gamedata::part_definition(archive, path))
            .map(Arc::new);
        self.definitions.insert(path.to_string(), found.clone());
        found
    }

    /// The slots a model has parts for: the folders of its `accessory` folder (`f_bumper`), given
    /// as the model's own folder (`/def/vehicle/truck/scania.s_2016`).
    pub fn slots(&mut self, model: &str) -> Arc<Vec<String>> {
        if let Some(known) = self.slots.get(model) {
            return known.clone();
        }
        let folder = format!("{model}/accessory");
        let mut slots: Vec<String> = self
            .archives
            .iter_mut()
            .filter_map(|archive| archive.list(&folder).ok()?)
            .flat_map(|listing| listing.directories)
            .map(|slot| slot.trim_end_matches('/').to_string())
            .collect();
        slots.extend(["badge", "head_light"].map(str::to_string));
        slots.sort_unstable();
        slots.dedup();
        let slots = Arc::new(slots);
        self.slots.insert(model.to_string(), slots.clone());
        slots
    }

    /// Each archive's DLC, in the archives' order.
    fn archive_dlcs(&mut self) -> Vec<Option<String>> {
        let (paths, archives) = (&self.paths, &mut self.archives);
        self.dlcs
            .get_or_insert_with(|| {
                archives
                    .iter_mut()
                    .zip(paths)
                    .map(|(archive, path)| gamedata::archive_dlc(archive, path))
                    .collect()
            })
            .clone()
    }

    /// Every part in these folders (`/def/vehicle/truck/scania.s_2016/accessory/f_bumper`), each
    /// folder's cheapest first, from the base game and every DLC.
    pub(crate) fn parts_in(&mut self, folders: &[String]) -> Vec<ModelPart> {
        let dlcs = self.archive_dlcs();
        let mut parts: Vec<ModelPart> = Vec::new();
        for folder in folders {
            let slot = folder.rsplit('/').next().unwrap_or_default();
            let mut found: Vec<(String, Option<String>)> = Vec::new();
            for (archive, dlc) in self.archives.iter_mut().zip(&dlcs) {
                let Ok(Some(listing)) = archive.list(folder) else {
                    continue;
                };
                for file in listing.files.iter().filter(|file| file.ends_with(".sii")) {
                    let path = format!("{folder}/{file}");
                    // An earlier archive's is the one that's read.
                    if !found.iter().any(|(known, _)| *known == path) {
                        found.push((path, dlc.clone()));
                    }
                }
            }
            let first = parts.len();
            for (path, dlc) in found {
                if let Some(definition) = self.definition(&path) {
                    parts.push(ModelPart {
                        path,
                        slot: slot.to_string(),
                        dlc,
                        definition,
                    });
                }
            }
            if let Some(slot) = parts.get_mut(first..) {
                slot.sort_by(|a, b| {
                    (a.definition.price, &a.path).cmp(&(b.definition.price, &b.path))
                });
            }
        }
        parts
    }

    /// A part's picture in the game's shop, by its definition's `icon`.
    pub fn part_icon(&mut self, icon: &str) -> Option<gamedata::GameIcon> {
        // Its texture is beside it, so its own folder is the one to read from.
        let (folder, name) = icon.rsplit_once('/').unwrap_or(("", icon));
        let folder = format!("/material/ui/accessory/{folder}");
        let folder = folder.trim_end_matches('/');
        let material = format!("{folder}/{name}.mat");
        let archive = self
            .archives
            .iter_mut()
            .find(|archive| archive.contains(&material))?;
        // Shown small: sharp at 2x.
        const PIXELS: u32 = 192;
        gamedata::GameIcon::load(archive, folder, name).map(|icon| icon.cropped().shrunk(PIXELS))
    }

    /// Every DLC's name by its id, as the game lists them.
    pub fn dlc_names(&mut self) -> HashMap<String, String> {
        self.archives
            .iter_mut()
            .zip(&self.paths)
            .filter_map(|(archive, path)| gamedata::archive_dlc_name(archive, path))
            .collect()
    }

    /// The DLCs these parts come with, each once.
    pub fn dlcs_of(&mut self, paths: &[String]) -> Vec<String> {
        let dlcs = self.archive_dlcs();
        let mut found: Vec<String> = Vec::new();
        for path in paths {
            let archive = self
                .archives
                .iter()
                .position(|archive| archive.contains(path));
            let dlc = archive.and_then(|at| dlcs.get(at)).and_then(Option::as_ref);
            if let Some(dlc) = dlc
                && !found.contains(dlc)
            {
                found.push(dlc.clone());
            }
        }
        found
    }

    /// The slots that can't be empty on a model (`require[]` in its `data.sii`).
    pub(crate) fn required_slots(&mut self, model: &str) -> Vec<String> {
        let path = format!("{model}/data.sii");
        let Some(bytes) = self.read(&path) else {
            return Vec::new();
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        // What it includes says nothing about slots.
        let expanded = sii::expand_includes(&text, &path, &mut |_| Some(String::new()));
        let document = expanded.and_then(|text| sii::parse_text(&text));
        document
            .iter()
            .flat_map(|document| document.units())
            .flat_map(|unit| unit.items("require"))
            .map(|slot| sii::value::parse_string(slot).into_owned())
            .collect()
    }

    /// The mounting points a part has, outside and in.
    pub fn mounts(&mut self, definition: &PartDefinition) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for path in [&definition.model, &definition.interior_model]
            .into_iter()
            .flatten()
        {
            if let Some(model) = self.model(path) {
                let points = model.locators(&definition.variant);
                names.extend(points.map(|point| point.name.clone()));
            }
        }
        names
    }

    pub(crate) fn hookup(&mut self, name: &str) -> Option<Arc<PartDefinition>> {
        let archives = &mut self.archives;
        self.hookups
            .get_or_insert_with(|| {
                archives
                    .iter_mut()
                    .flat_map(gamedata::hookup_definitions)
                    .map(|part| (part.id.clone(), Arc::new(part)))
                    .collect()
            })
            .get(name)
            .cloned()
    }

    pub(crate) fn model(&mut self, path: &str) -> Option<Arc<Model>> {
        if let Some(known) = self.models.get(path) {
            return known.clone();
        }
        let found = path.strip_suffix(".pmd").and_then(|stem| {
            let description = self.read(path)?;
            let shape = self.read(&format!("{stem}.pmg"))?;
            Model::read(&description, &shape).map(Arc::new)
        });
        self.models.insert(path.to_string(), found.clone());
        found
    }

    pub(crate) fn material(&mut self, path: &str) -> Arc<Material> {
        if let Some(known) = self.materials.get(path) {
            return known.clone();
        }
        let text = self.read(path).unwrap_or_default();
        let (mut material, picture) = Material::parse(&String::from_utf8_lossy(&text));
        material.picture = picture.and_then(|picture| {
            // Beside the material when it's only a name.
            let path = if picture.starts_with('/') {
                picture
            } else {
                let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
                format!("{folder}/{picture}")
            };
            self.picture(&path)
        });
        let material = Arc::new(material);
        self.materials.insert(path.to_string(), material.clone());
        material
    }

    /// A part's materials as the game wrote them, for looking into how a part is drawn.
    pub fn materials_of(&mut self, part: &str) -> Vec<(String, String)> {
        let Some(definition) = self.definition(part) else {
            return Vec::new();
        };
        let model = definition
            .model
            .as_deref()
            .and_then(|path| self.model(path));
        let paths = model.map_or(Vec::new(), |model| {
            model.materials(&definition.look).to_vec()
        });
        paths
            .into_iter()
            .map(|path| {
                let text = self.read(&path).unwrap_or_default();
                let text = String::from_utf8_lossy(&text).into_owned();
                (path, text)
            })
            .collect()
    }

    pub(crate) fn picture(&mut self, path: &str) -> Option<Arc<Picture>> {
        if let Some(known) = self.pictures.get(path) {
            return known.clone();
        }
        let found = self.read_picture(path).map(Arc::new);
        self.pictures.insert(path.to_string(), found.clone());
        found
    }

    fn read_picture(&mut self, path: &str) -> Option<Picture> {
        let texture = self
            .archives
            .iter_mut()
            .find(|archive| archive.contains(path))?
            .read_texture(path)
            .ok()??;
        let pixels = gamedata::decode_rgba(&texture)?;
        let mut picture = Picture::new(
            usize::try_from(texture.width).ok()?,
            usize::try_from(texture.height).ok()?,
            pixels.as_chunks::<4>().0.to_vec(),
        )?;
        while picture.width.max(picture.height) > LARGEST {
            picture = picture.halved();
        }
        Some(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_blend_repeat_and_halve() {
        let black = [0, 0, 0, 255];
        let white = [255, 255, 255, 255];
        let picture = Picture::new(2, 1, vec![black, white]).expect("a picture");
        assert_eq!(picture.sample([0.25, 0.5])[0], 0.0);
        assert!((picture.sample([0.5, 0.5])[0] - 0.5).abs() < 0.01);
        assert_eq!(picture.sample([0.25, 0.5]), picture.sample([-1.75, 3.5]));
        let half = picture.halved();
        assert_eq!((half.width, half.height), (1, 1));
        assert_eq!(half.pixel(0, 0)[0], 127);
        assert!(Picture::new(2, 2, vec![black]).is_none());
    }

    #[test]
    fn opens_only_what_vehicles_are_made_of() {
        assert!(
            is_needed("base_vehicle.scs") && is_needed("dlc_krone.scs") && is_needed("def.scs")
        );
        assert!(!is_needed("base_map.scs") && !is_needed("locale.scs") && !is_needed("readme.txt"));
    }
}
