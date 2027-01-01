//! Draws a scene to pixels, on the processor: no graphics library, and nothing that could differ
//! between graphics cards. The picture is cut into bands, one per thread; each draws every triangle
//! that reaches it, keeping the nearest at each pixel, then the glass over that.

use std::sync::Arc;

use crate::library::{Library, Picture};
use crate::material::{Material, Surface};
use crate::maths::{Vec3, add, cross, dot, length, normal, scale, sub};
use crate::model::Vertex;
use crate::scene::{Scene, Triangle};

/// The truck's paint.
#[derive(Clone, Debug)]
pub struct Paint {
    base: Vec3,
    /// Its picture, and the colours the picture's red, green and blue stand for.
    picture: Option<Arc<Picture>>,
    colours: [Vec3; 3],
    /// Whether the picture holds its own colours.
    is_airbrush: bool,
}

impl Paint {
    /// A vehicle's paint (plain grey without one).
    pub fn new(library: &mut Library, paint: Option<&save::Paint>) -> Self {
        let definition = paint.and_then(|paint| library.definition(&paint.data_path));
        Self {
            base: paint.and_then(|paint| paint.base).unwrap_or([0.5; 3]),
            picture: definition
                .as_ref()
                .and_then(|definition| library.picture(definition.paint_mask.as_deref()?)),
            colours: paint.map_or([[1.0; 3]; 3], |paint| {
                paint.masks.map(|colour| colour.unwrap_or([1.0; 3]))
            }),
            is_airbrush: definition.is_some_and(|definition| definition.is_airbrush),
        }
    }

    fn at(&self, uv: [f32; 2]) -> Vec3 {
        let Some(picture) = &self.picture else {
            return self.base;
        };
        let [red, green, blue, alpha] = picture.sample(uv);
        if self.is_airbrush {
            return mix(self.base, [red, green, blue].map(to_light), alpha);
        }
        [red, green, blue]
            .into_iter()
            .zip(self.colours)
            .fold(self.base, |colour, (share, other)| {
                mix(colour, other, share)
            })
    }
}

/// From where the truck is looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Around it, in radians: 0 is from straight ahead.
    pub yaw: f32,
    /// From above, in radians.
    pub pitch: f32,
    /// 1 fits the whole truck in the picture; 2 is twice as near.
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            yaw: 0.65,
            pitch: 0.2,
            zoom: 1.0,
        }
    }
}

fn mix(a: Vec3, b: Vec3, share: f32) -> Vec3 {
    std::array::from_fn(|part| a[part] + (b[part] - a[part]) * share)
}

/// A picture's colour (made for the screen) as light.
fn to_light(part: f32) -> f32 {
    part * part
}

/// The light that `level` shows as this part of a screen colour, so the background comes out
/// exactly as asked for.
fn levelled_back(part: f32) -> f32 {
    let shown = part.powf(2.2);
    // `shown = x (1 + x / 6.25) / (1 + x)`, solved for x.
    let middle = 1.0 - shown;
    ((middle * middle + 4.0 * shown / BRIGHTEST).sqrt() - middle) * 0.5 * BRIGHTEST
}

/// Bright light levels off instead of all turning white; this much is white.
fn level(light: f32) -> f32 {
    (light * (1.0 + light / BRIGHTEST) / (1.0 + light)).clamp(0.0, 1.0)
}

const BRIGHTEST: f32 = 6.25;

/// What's reflected from a direction: a bright sky, a dark ground.
fn surroundings(direction: Vec3) -> f32 {
    let up = direction[1];
    if up > 0.0 {
        0.35 + 0.9 * up.powf(0.6)
    } else {
        0.10 + 0.1 * (1.0 + up)
    }
}

struct Camera {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    /// Towards the sun, which comes along with the camera so no side is ever in the dark.
    sun: Vec3,
    /// Pixels for a metre at one metre.
    focus: f32,
    centre: [f32; 2],
}

impl Camera {
    fn new(scene: &Scene, view: &View, width: usize, height: usize) -> Self {
        const NARROWNESS: f32 = 4.0;
        let middle = scale(add(scene.low, scene.high), 0.5);
        let pitch = view.pitch.clamp(-0.1, 1.4);
        let away = [
            view.yaw.sin() * pitch.cos(),
            pitch.sin(),
            -view.yaw.cos() * pitch.cos(),
        ];
        let forward = scale(away, -1.0);
        let right = normal(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let radius = (length(sub(scene.high, scene.low)) * 0.5).max(0.1);
        let distance = radius * NARROWNESS;
        let mut camera = Self {
            eye: add(middle, scale(away, distance)),
            forward,
            right,
            up,
            sun: normal(add(
                add(scale(away, 0.5), scale(right, -0.55)),
                [0.0, 0.9, 0.0],
            )),
            focus: 1.0,
            centre: [0.0; 2],
        };
        // As near as it can be with all of it in the picture, a little room around it, and in
        // the middle: by what's seen of it, not its box, which a low chassis leaves half empty.
        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        for vertex in &scene.vertices {
            let point = camera.project(vertex.position);
            for axis in 0..2 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        const FILLED: f32 = 0.92;
        let size = [width as f32, height as f32];
        let room = |axis: usize| size[axis] * FILLED / (high[axis] - low[axis]).max(0.001);
        camera.focus = room(0).min(room(1)) * view.zoom.clamp(0.5, 4.0);
        camera.centre = std::array::from_fn(|axis| {
            size[axis] * 0.5 - (low[axis] + high[axis]) * 0.5 * camera.focus
        });
        camera
    }

    /// Where a point is in the picture, and 1 / its distance (0 or less: behind the camera).
    fn project(&self, point: Vec3) -> Vec3 {
        let point = sub(point, self.eye);
        let near = 1.0 / dot(point, self.forward);
        let size = self.focus * near;
        [
            self.centre[0] + dot(point, self.right) * size,
            self.centre[1] - dot(point, self.up) * size,
            near,
        ]
    }
}

/// One band of the picture, as light.
struct Band<'a> {
    top: usize,
    width: usize,
    colours: &'a mut [Vec3],
    nearest: Vec<f32>,
}

/// Everything a pixel's colour is worked out from.
struct Studio<'a> {
    scene: &'a Scene,
    paint: &'a Paint,
    camera: Camera,
    projected: Vec<Vec3>,
}

impl Scene {
    /// Draws the truck on a background (red, green, blue), `width` by `height` pixels: blue,
    /// green, red and alpha bytes, row by row, as the screen takes them. `is_smooth` draws it
    /// larger and brings it down, for still pictures.
    pub fn draw(
        &self,
        paint: &Paint,
        view: &View,
        width: usize,
        height: usize,
        background: [u8; 3],
        is_smooth: bool,
    ) -> Vec<u8> {
        // Small pictures have more to a pixel (a whole grille), and are quick to draw.
        const SMALL: usize = 250_000;
        let detail = match is_smooth {
            true if width * height < SMALL => 3,
            true => 2,
            false => 1,
        };
        let (wide, high) = (width * detail, height * detail);
        let back = background.map(|part| levelled_back(f32::from(part) / 255.0));
        let mut light = vec![back; wide * high];
        if !self.is_empty() && wide > 0 && high > 0 {
            let camera = Camera::new(self, view, wide, high);
            let studio = Studio {
                scene: self,
                paint,
                projected: self
                    .vertices
                    .iter()
                    .map(|vertex| camera.project(vertex.position))
                    .collect(),
                camera,
            };
            let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
            let rows = high.div_ceil(threads);
            std::thread::scope(|scope| {
                for (index, colours) in light.chunks_mut(wide * rows).enumerate() {
                    let studio = &studio;
                    scope.spawn(move || {
                        let mut band = Band {
                            top: index * rows,
                            width: wide,
                            nearest: vec![0.0; colours.len()],
                            colours,
                        };
                        for is_glass in [false, true] {
                            studio.draw(&mut band, is_glass);
                        }
                    });
                }
            });
        }
        let mut pixels = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0.0; 3];
                for row in 0..detail {
                    for column in 0..detail {
                        let at = (y * detail + row) * wide + x * detail + column;
                        sum = add(sum, light.get(at).copied().unwrap_or_default());
                    }
                }
                let shown = sum.map(|part| {
                    (level(part / (detail * detail) as f32).powf(1.0 / 2.2) * 255.0).round() as u8
                });
                pixels.extend([shown[2], shown[1], shown[0], 255]);
            }
        }
        pixels
    }
}

impl Studio<'_> {
    /// Draws every solid surface, or (after them) all the glass.
    fn draw(&self, band: &mut Band, is_glass: bool) {
        for triangle in &self.scene.triangles {
            let Some(material) = self.scene.materials.get(triangle.material as usize) else {
                continue;
            };
            if (material.surface == Surface::Glass) == is_glass {
                self.draw_triangle(band, triangle, material);
            }
        }
    }

    fn draw_triangle(&self, band: &mut Band, triangle: &Triangle, material: &Material) {
        let corner = |index: usize| {
            let at = triangle.corners[index] as usize;
            Some((self.projected.get(at)?, self.scene.vertices.get(at)?))
        };
        let (Some((a, first)), Some((b, second)), Some((c, third))) =
            (corner(0), corner(1), corner(2))
        else {
            return;
        };
        if a[2] <= 0.0 || b[2] <= 0.0 || c[2] <= 0.0 {
            return;
        }
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-6 {
            return;
        }
        let rows = band.colours.len() / band.width;
        let low = |axis: usize| a[axis].min(b[axis]).min(c[axis]).ceil();
        let high = |axis: usize| a[axis].max(b[axis]).max(c[axis]).floor();
        let (top, bottom) = (
            low(1).max(band.top as f32),
            high(1).min((band.top + rows) as f32 - 1.0),
        );
        let (left, right) = (low(0).max(0.0), high(0).min(band.width as f32 - 1.0));
        if top > bottom || left > right {
            return;
        }
        for y in top as usize..=bottom as usize {
            for x in left as usize..=right as usize {
                let (px, py) = (x as f32, y as f32);
                let wa = ((b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py)) / area;
                let wb = ((c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py)) / area;
                let wc = 1.0 - wa - wb;
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let near = wa * a[2] + wb * b[2] + wc * c[2];
                let at = (y - band.top) * band.width + x;
                if band.nearest.get(at).is_none_or(|nearest| near <= *nearest) {
                    continue;
                }
                // Each corner's share, allowing for its distance.
                let shares = [wa * a[2] / near, wb * b[2] / near, wc * c[2] / near];
                let point = blend([first, second, third], shares);
                let behind = band.colours[at];
                if let Some(colour) = self.colour(&point, material, behind) {
                    band.colours[at] = colour;
                    if material.surface != Surface::Glass {
                        band.nearest[at] = near;
                    }
                }
            }
        }
    }

    /// A point's colour; `None` where its surface has a hole.
    fn colour(&self, point: &Vertex, material: &Material, behind: Vec3) -> Option<Vec3> {
        let texel = material
            .picture
            .as_ref()
            .map_or([0.7, 0.7, 0.7, 1.0], |picture| picture.sample(point.uv));
        if material.surface == Surface::CutOut && texel[3] < 0.4 {
            return None;
        }
        let to_eye = normal(sub(self.camera.eye, point.position));
        let mut facing = normal(point.normal);
        let is_inside = dot(facing, to_eye) < -0.05;
        if dot(facing, to_eye) < 0.0 {
            facing = scale(facing, -1.0);
        }

        let is_paint = material.surface == Surface::Paint;
        let own: Vec3 = if is_paint && is_inside {
            [0.02; 3]
        } else if is_paint {
            // The material's own picture is the shade in its corners and seams.
            let shade = match material.picture {
                Some(_) => to_light(texel[0]).clamp(0.25, 1.0).sqrt(),
                None => 1.0,
            };
            scale(self.paint.at(point.paint_uv), shade)
        } else {
            std::array::from_fn(|part| to_light(texel[part]) * material.colour[part])
        };
        let (gloss, shine) = if is_paint {
            (0.9, 1.0)
        } else {
            ((material.mirror * 0.5).min(0.9), material.shine)
        };

        let sun = self.camera.sun;
        let daylight = 0.35 + 0.45 * (facing[1] * 0.5 + 0.5);
        let sunlight = dot(facing, sun).max(0.0) * 1.5;
        let halfway = normal(add(to_eye, sun));
        let straight = dot(facing, to_eye);
        // Any surface mirrors more at a glance than straight on.
        let glance = 0.04 + 0.96 * (1.0 - straight).clamp(0.0, 1.0).powi(5);
        let mirrored = sub(scale(facing, 2.0 * straight), to_eye);
        let highlight = dot(facing, halfway)
            .max(0.0)
            .powf(material.sharpness.clamp(4.0, 250.0))
            * shine
            * sunlight;
        if material.surface == Surface::Glass {
            const TINT: f32 = 0.55;
            let glass = 0.012 + surroundings(mirrored) * (0.06 + glance) + highlight * 0.5;
            return Some(mix(behind, [glass; 3], TINT));
        }
        let chrome = if !is_paint && material.mirror > 0.6 {
            0.35 * material.mirror.min(1.5)
        } else {
            0.0
        };
        let reflected = surroundings(mirrored) * (glance + chrome) * gloss;
        Some(own.map(|part| part * (daylight + sunlight) + highlight + reflected))
    }
}

fn blend(corners: [&Vertex; 3], shares: [f32; 3]) -> Vertex {
    fn mixed<const N: usize>(parts: [[f32; N]; 3], shares: [f32; 3]) -> [f32; N] {
        std::array::from_fn(|index| {
            parts[0][index] * shares[0] + parts[1][index] * shares[1] + parts[2][index] * shares[2]
        })
    }
    Vertex {
        position: mixed(corners.map(|corner| corner.position), shares),
        normal: mixed(corners.map(|corner| corner.normal), shares),
        uv: mixed(corners.map(|corner| corner.uv), shares),
        paint_uv: mixed(corners.map(|corner| corner.paint_uv), shares),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_background_comes_out_as_asked_for() {
        for background in [[0, 0, 0], [24, 25, 30], [250, 250, 250], [255, 255, 255]] {
            let paint = Paint {
                base: [0.5; 3],
                picture: None,
                colours: [[1.0; 3]; 3],
                is_airbrush: false,
            };
            let pixels = Scene::default().draw(&paint, &View::default(), 2, 1, background, true);
            let [red, green, blue] = background;
            assert_eq!(pixels, [blue, green, red, 255].repeat(2));
        }
    }

    #[test]
    fn paint_goes_by_its_picture() {
        let red_mask = Picture::new(1, 1, vec![[255, 0, 0, 255]]).expect("a picture");
        let mut paint = Paint {
            base: [0.1; 3],
            picture: Some(Arc::new(red_mask)),
            colours: [[0.0, 0.5, 0.0], [1.0; 3], [1.0; 3]],
            is_airbrush: false,
        };
        // Where the picture is red, the first colour.
        assert_eq!(paint.at([0.5, 0.5]), [0.0, 0.5, 0.0]);
        // A picture with its own colours is shown as it is.
        paint.is_airbrush = true;
        assert_eq!(paint.at([0.5, 0.5]), [1.0, 0.0, 0.0]);
    }
}
