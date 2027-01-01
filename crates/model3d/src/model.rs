//! The game's model files. A model is two of them: the `.pmd` says what it looks like (the
//! material for each of its looks, the parts each variant shows), the `.pmg` is its shape (pieces
//! of triangles, and locators: named points other parts are mounted on).
//!
//! Worked out from the files themselves (PMD version 4, PMG version 0x15, game 1.62). Every read
//! is checked: a file that isn't as expected gives `None`, never a crash.

use crate::maths::{Quat, Vec3};

/// Little-endian numbers at any place in a file.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn array<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.0.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn u16(&self, at: usize) -> Option<u16> {
        self.array(at).map(u16::from_le_bytes)
    }

    fn u32(&self, at: usize) -> Option<u32> {
        self.array(at).map(u32::from_le_bytes)
    }

    /// A 32-bit number used as a count or an offset.
    fn size(&self, at: usize) -> Option<usize> {
        usize::try_from(self.u32(at)?).ok()
    }

    /// An offset, `None` for -1 (the piece has no such data).
    fn offset(&self, at: usize) -> Option<usize> {
        usize::try_from(self.u32(at)? as i32).ok()
    }

    fn f32(&self, at: usize) -> Option<f32> {
        let number = self.array(at).map(f32::from_le_bytes)?;
        number.is_finite().then_some(number)
    }

    fn vec3(&self, at: usize) -> Option<Vec3> {
        Some([self.f32(at)?, self.f32(at + 4)?, self.f32(at + 8)?])
    }

    fn vec2(&self, at: usize) -> Option<[f32; 2]> {
        Some([self.f32(at)?, self.f32(at + 4)?])
    }

    /// A name: the game packs up to 12 characters into 64 bits, in base 38.
    fn token(&self, at: usize) -> Option<String> {
        let mut packed = self.array(at).map(u64::from_le_bytes)?;
        const LETTERS: &[u8; 38] = b"\x000123456789abcdefghijklmnopqrstuvwxyz_";
        let mut name = String::new();
        while packed > 0 {
            name.push(char::from(*LETTERS.get((packed % 38) as usize)?));
            packed /= 38;
        }
        Some(name)
    }

    /// A text that ends at a zero byte.
    fn text(&self, at: usize) -> Option<String> {
        let rest = self.0.get(at..)?;
        let end = rest.iter().position(|byte| *byte == 0)?;
        Some(String::from_utf8_lossy(rest.get(..end)?).into_owned())
    }
}

/// A named point on a model, where another part (or a wheel) goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Locator {
    pub name: String,
    pub position: Vec3,
    pub scale: f32,
    pub turn: Quat,
    /// The model part it belongs to (an index into `Model::parts`): it's only there when that is.
    part: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
    /// The second texture place: where a paint job's picture goes. The first when there's only one.
    pub paint_uv: [f32; 2],
}

/// Triangles in one material.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u16; 3]>,
    /// An index into the look's materials.
    pub material: usize,
    part: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Look {
    name: String,
    /// Paths of `.mat` files, as the game writes them.
    materials: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Variant {
    name: String,
    /// Whether it shows each of the model's parts.
    shows: Vec<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pieces: Vec<Piece>,
    locators: Vec<Locator>,
    looks: Vec<Look>,
    variants: Vec<Variant>,
}

/// The most of anything a model may say it has: a damaged count is refused, not allocated.
const LIMIT: usize = 1 << 20;

fn checked(count: usize) -> Option<usize> {
    (count <= LIMIT).then_some(count)
}

impl Model {
    pub fn read(pmd: &[u8], pmg: &[u8]) -> Option<Self> {
        let (looks, variants) = read_description(&Bytes(pmd))?;
        let (pieces, locators) = read_shape(&Bytes(pmg))?;
        Some(Self {
            pieces,
            locators,
            looks,
            variants,
        })
    }

    /// Which of the model's parts a variant shows (the first variant when there's none by that
    /// name, as the game does).
    fn shows(&self, variant: &str, part: usize) -> bool {
        self.variants
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(variant))
            .or(self.variants.first())
            .and_then(|v| v.shows.get(part).copied())
            .unwrap_or(true)
    }

    /// The pieces a variant shows.
    pub fn pieces<'a>(&'a self, variant: &'a str) -> impl Iterator<Item = &'a Piece> {
        self.pieces
            .iter()
            .filter(move |piece| self.shows(variant, piece.part))
    }

    /// The mounting points a variant has.
    pub fn locators<'a>(&'a self, variant: &'a str) -> impl Iterator<Item = &'a Locator> {
        self.locators
            .iter()
            .filter(move |locator| self.shows(variant, locator.part))
    }

    /// A look's materials (the first look's when there's none by that name).
    pub fn materials(&self, look: &str) -> &[String] {
        self.looks
            .iter()
            .find(|l| l.name.eq_ignore_ascii_case(look))
            .or(self.looks.first())
            .map(|look| look.materials.as_slice())
            .unwrap_or_default()
    }
}

/// The `.pmd`: looks and their materials, variants and the parts they show.
fn read_description(file: &Bytes) -> Option<(Vec<Look>, Vec<Variant>)> {
    if file.u32(0)? != 4 {
        return None;
    }
    let material_count = checked(file.size(4)?)?;
    let look_count = checked(file.size(8)?)?;
    let variant_count = checked(file.size(16)?)?;
    let part_count = checked(file.size(20)?)?;
    // Each variant has a block of attribute values this long.
    let variant_size = file.size(28)?;
    let looks_at = file.size(0x24)?;
    let variants_at = file.size(0x28)?;
    let parts_at = file.size(0x2c)?;
    let values_at = file.size(0x30)?;
    let attributes_at = file.size(0x34)?;
    let materials_at = file.size(0x38)?;

    let looks = (0..look_count)
        .map(|look| {
            let materials = (0..material_count)
                .map(|material| {
                    let at = file.size(materials_at + 4 * (look * material_count + material))?;
                    file.text(at)
                })
                .collect::<Option<Vec<String>>>()?;
            Some(Look {
                name: file.token(looks_at + 8 * look)?,
                materials,
            })
        })
        .collect::<Option<Vec<Look>>>()?;
    let variants = (0..variant_count)
        .map(|variant| {
            let values = values_at.checked_add(variant.checked_mul(variant_size)?)?;
            let shows = (0..part_count)
                .map(|part| {
                    let first = file.size(parts_at + 8 * part)?;
                    let last = file.size(parts_at + 8 * part + 4)?;
                    for attribute in first..last.min(first.checked_add(LIMIT)?) {
                        let at = attributes_at.checked_add(attribute.checked_mul(16)?)?;
                        if file.token(at)? == "visible"
                            && file.u32(values.checked_add(file.size(at + 12)?)?)? == 0
                        {
                            return Some(false);
                        }
                    }
                    Some(true)
                })
                .collect::<Option<Vec<bool>>>()?;
            Some(Variant {
                name: file.token(variants_at + 8 * variant)?,
                shows,
            })
        })
        .collect::<Option<Vec<Variant>>>()?;
    Some((looks, variants))
}

/// The `.pmg`: pieces and locators, and the model part each belongs to.
fn read_shape(file: &Bytes) -> Option<(Vec<Piece>, Vec<Locator>)> {
    // The version, then "gmP" (the letters are stored backwards).
    if file.array::<4>(0)? != [0x15, b'g', b'm', b'P'] {
        return None;
    }
    let piece_count = checked(file.size(4)?)?;
    let part_count = checked(file.size(8)?)?;
    let locator_count = checked(file.size(0x14)?)?;
    let parts_at = file.size(0x4c)?;
    let locators_at = file.size(0x50)?;
    let pieces_at = file.size(0x54)?;

    let mut piece_parts = vec![0; piece_count];
    let mut locator_parts = vec![0; locator_count];
    for part in 0..part_count {
        let at = parts_at + 24 * part;
        for (owners, field) in [(&mut piece_parts, 8), (&mut locator_parts, 16)] {
            let count = file.size(at + field)?;
            let first = file.size(at + field + 4)?;
            if let Some(owned) = owners.get_mut(first..first.checked_add(count)?) {
                owned.fill(part);
            }
        }
    }

    let locators = locator_parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let at = locators_at + 44 * index;
            Some(Locator {
                name: file.token(at)?,
                position: file.vec3(at + 8)?,
                scale: file.f32(at + 20)?,
                turn: [
                    file.f32(at + 24)?,
                    file.f32(at + 28)?,
                    file.f32(at + 32)?,
                    file.f32(at + 36)?,
                ],
                part: *part,
            })
        })
        .collect::<Option<Vec<Locator>>>()?;
    let pieces = piece_parts
        .iter()
        .enumerate()
        .map(|(index, part)| read_piece(file, pieces_at + 100 * index, *part))
        .collect::<Option<Vec<Piece>>>()?;
    Some((pieces, locators))
}

fn read_piece(file: &Bytes, at: usize, part: usize) -> Option<Piece> {
    let index_count = checked(file.size(at)?)?;
    let vertex_count = checked(file.size(at + 4)?)?;
    let uv_count = file.size(at + 12)?;
    let material = file.size(at + 16)?;
    let stride = file.size(at + 60)?;
    let positions = file.offset(at + 64)?;
    let normals = file.offset(at + 68);
    let uvs = file.offset(at + 72);
    let indices = file.offset(at + 96)?;

    let vertices = (0..vertex_count)
        .map(|vertex| {
            let step = vertex.checked_mul(stride)?;
            let uv = match uvs {
                Some(uvs) => file.vec2(uvs + step)?,
                None => [0.0; 2],
            };
            Some(Vertex {
                position: file.vec3(positions + step)?,
                normal: match normals {
                    Some(normals) => file.vec3(normals + step)?,
                    None => [0.0, 1.0, 0.0],
                },
                uv,
                paint_uv: match uvs {
                    Some(uvs) if uv_count > 1 => file.vec2(uvs + step + 8)?,
                    _ => uv,
                },
            })
        })
        .collect::<Option<Vec<Vertex>>>()?;
    let triangles = (0..index_count / 3)
        .map(|triangle| {
            let at = indices + 6 * triangle;
            let corners = [file.u16(at)?, file.u16(at + 2)?, file.u16(at + 4)?];
            corners
                .iter()
                .all(|corner| usize::from(*corner) < vertex_count)
                .then_some(corners)
        })
        .collect::<Option<Vec<[u16; 3]>>>()?;
    Some(Piece {
        vertices,
        triangles,
        material,
        part,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn token(name: &str) -> u64 {
        let letters = "\x000123456789abcdefghijklmnopqrstuvwxyz_";
        name.chars().rev().fold(0, |packed, letter| {
            packed * 38 + letters.find(letter).expect("a token's letter") as u64
        })
    }

    fn put(file: &mut Vec<u8>, at: usize, bytes: &[u8]) {
        if file.len() < at + bytes.len() {
            file.resize(at + bytes.len(), 0);
        }
        file[at..at + bytes.len()].copy_from_slice(bytes);
    }

    fn put_u32(file: &mut Vec<u8>, at: usize, value: u32) {
        put(file, at, &value.to_le_bytes());
    }

    /// One triangle in one part, with one locator, in two variants: `default` shows the part and
    /// `bare` doesn't.
    pub(crate) fn sample(locator: &str) -> (Vec<u8>, Vec<u8>) {
        let mut pmd = Vec::new();
        for (at, value) in [
            (0, 4),
            (4, 1),
            (8, 1),
            (16, 2),
            (20, 1),
            (28, 4),
            (0x24, 0x40),
            (0x28, 0x50),
            (0x2c, 0x60),
            (0x30, 0x70),
            (0x34, 0x80),
            (0x38, 0x90),
        ] {
            put_u32(&mut pmd, at, value);
        }
        put(&mut pmd, 0x40, &token("default").to_le_bytes());
        put(&mut pmd, 0x50, &token("default").to_le_bytes());
        put(&mut pmd, 0x58, &token("bare").to_le_bytes());
        put_u32(&mut pmd, 0x64, 1);
        put_u32(&mut pmd, 0x70, 1);
        put_u32(&mut pmd, 0x74, 0);
        put(&mut pmd, 0x80, &token("visible").to_le_bytes());
        put_u32(&mut pmd, 0x8c, 0);
        put_u32(&mut pmd, 0x90, 0x94);
        put(&mut pmd, 0x94, b"/a.mat\0");

        let mut pmg = Vec::new();
        put(&mut pmg, 0, &[0x15, b'g', b'm', b'P']);
        for (at, value) in [
            (4, 1),
            (8, 1),
            (0x14, 1),
            (0x4c, 0x60),
            (0x50, 0x80),
            (0x54, 0xb0),
        ] {
            put_u32(&mut pmg, at, value);
        }
        put_u32(&mut pmg, 0x68, 1);
        put_u32(&mut pmg, 0x70, 1);
        put(&mut pmg, 0x80, &token(locator).to_le_bytes());
        for (at, value) in [
            (0x88, 1.0f32),
            (0x8c, 2.0),
            (0x90, 3.0),
            (0x94, 1.0),
            (0x98, 1.0),
        ] {
            put(&mut pmg, at, &value.to_le_bytes());
        }
        put(&mut pmg, 0xa8, &[0; 4]);
        let piece = 0xb0;
        for (field, value) in [
            (0, 3),
            (4, 3),
            (12, 1),
            (60, 12),
            (64, 0x120),
            (68, u32::MAX),
            (72, u32::MAX),
            (96, 0x150),
        ] {
            put_u32(&mut pmg, piece + field, value);
        }
        for (index, value) in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .iter()
            .enumerate()
        {
            put(&mut pmg, 0x120 + 4 * index, &value.to_le_bytes());
        }
        for (index, value) in [0u16, 1, 2].iter().enumerate() {
            put(&mut pmg, 0x150 + 2 * index, &value.to_le_bytes());
        }
        (pmd, pmg)
    }

    #[test]
    fn reads_a_shape_its_material_and_its_mounting_point() {
        let (pmd, pmg) = sample("f_bumper");
        let model = Model::read(&pmd, &pmg).expect("reads");
        assert_eq!(model.materials("default"), ["/a.mat"]);
        let pieces: Vec<&Piece> = model.pieces("default").collect();
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].triangles, [[0, 1, 2]]);
        assert_eq!(pieces[0].vertices[1].position, [1.0, 0.0, 0.0]);
        let locators: Vec<&Locator> = model.locators("default").collect();
        assert_eq!(locators[0].name, "f_bumper");
        assert_eq!(locators[0].position, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn a_variant_hides_parts_and_their_mounting_points() {
        let (pmd, pmg) = sample("f_bumper");
        let model = Model::read(&pmd, &pmg).expect("reads");
        assert_eq!(model.pieces("bare").count(), 0);
        assert_eq!(model.locators("bare").count(), 0);
        // One the model doesn't have is the first.
        assert_eq!(model.pieces("nothing").count(), 1);
    }

    #[test]
    fn damaged_files_are_refused() {
        let (pmd, pmg) = sample("tank");
        for cut in 0..pmg.len() {
            // Never a panic; whether a cut in the padding still reads doesn't matter.
            let _ = Model::read(&pmd, &pmg[..cut]);
        }
        for cut in 0..pmd.len() {
            let _ = Model::read(&pmd[..cut], &pmg);
        }
        let mut huge = pmg.clone();
        put_u32(&mut huge, 4, u32::MAX);
        assert_eq!(Model::read(&pmd, &huge), None);
        let mut outside = pmg;
        put(&mut outside, 0x150, &9u16.to_le_bytes());
        assert_eq!(Model::read(&pmd, &outside), None);
    }
}
