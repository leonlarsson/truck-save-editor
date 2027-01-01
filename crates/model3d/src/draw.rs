//! Draws a scene to pixels, on the processor: no graphics library, and nothing that could differ
//! between graphics cards. The picture is cut into bands, shared out between threads. Each finds the
//! nearest triangle at every pixel, works out the colour of just those, then draws the glass over
//! them.

use std::sync::{Arc, Mutex, PoisonError};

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
}

impl Camera {
    fn new(scene: &Scene, view: &View) -> Self {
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
        Self {
            eye: add(middle, scale(away, distance)),
            forward,
            right,
            up,
            sun: normal(add(
                add(scale(away, 0.5), scale(right, -0.55)),
                [0.0, 0.9, 0.0],
            )),
        }
    }

    /// Where a point is across and up, and 1 / its distance (0 or less: behind the camera).
    fn project(&self, point: Vec3) -> Vec3 {
        let point = sub(point, self.eye);
        let near = 1.0 / dot(point, self.forward);
        [
            dot(point, self.right) * near,
            -dot(point, self.up) * near,
            near,
        ]
    }

    /// Where every corner is in the picture, as `project`, in pixels: as near as it can be with
    /// all of it in the picture, a little room around it, and in the middle. By what's seen of it,
    /// not its box, which a low chassis leaves half empty.
    fn project_all(&self, vertices: &[Vertex], zoom: f32, size: [f32; 2]) -> Vec<Vec3> {
        let mut projected = vec![[0.0; 3]; vertices.len()];
        let share = vertices.len().div_ceil(threads()).max(1);
        std::thread::scope(|scope| {
            for (points, vertices) in projected.chunks_mut(share).zip(vertices.chunks(share)) {
                scope.spawn(move || {
                    for (point, vertex) in points.iter_mut().zip(vertices) {
                        *point = self.project(vertex.position);
                    }
                });
            }
        });
        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        for point in &projected {
            for axis in 0..2 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        const FILLED: f32 = 0.92;
        let room = |axis: usize| size[axis] * FILLED / (high[axis] - low[axis]).max(0.001);
        let focus = room(0).min(room(1)) * zoom.clamp(0.5, 4.0);
        for point in &mut projected {
            for axis in 0..2 {
                let middle = (low[axis] + high[axis]) * 0.5;
                point[axis] = size[axis] * 0.5 + (point[axis] - middle) * focus;
            }
        }
        projected
    }
}

/// How many bands to draw at once: all the processor has but one, so the window stays quick.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |count| count.get().saturating_sub(1).max(1))
}

/// One band of the picture, as light.
struct Band<'a> {
    top: usize,
    width: usize,
    height: usize,
    colours: &'a mut [Vec3],
    /// 1 / the distance of the nearest solid surface (0: none).
    nearest: Vec<f32>,
    /// That surface's triangle. Its colour is only worked out once it's known to be seen.
    seen: Vec<u32>,
}

/// A triangle in the picture: its corners there, and over which pixels.
struct Outline {
    corners: [Vec3; 3],
    area: f32,
    left: usize,
    right: usize,
    top: usize,
    bottom: usize,
}

impl Outline {
    /// Its part in the rows from `first` on, `width` by `height`; `None` when none of it is there.
    fn new(corners: [Vec3; 3], first: usize, [width, height]: [usize; 2]) -> Option<Self> {
        let [a, b, c] = corners;
        if a[2] <= 0.0 || b[2] <= 0.0 || c[2] <= 0.0 {
            return None;
        }
        let low = |axis: usize| a[axis].min(b[axis]).min(c[axis]).ceil();
        let high = |axis: usize| a[axis].max(b[axis]).max(c[axis]).floor();
        let top = low(1).max(first as f32);
        let bottom = high(1).min((first + height) as f32 - 1.0);
        if top > bottom {
            return None;
        }
        let (left, right) = (low(0).max(0.0), high(0).min(width as f32 - 1.0));
        if left > right {
            return None;
        }
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        (area.abs() >= 1e-6).then_some(Self {
            corners,
            area,
            left: left as usize,
            right: right as usize,
            top: top as usize,
            bottom: bottom as usize,
        })
    }

    /// Each corner's part in a pixel; one is below 0 outside the triangle.
    fn parts_at(&self, x: usize, y: usize) -> [f32; 3] {
        let [a, b, c] = self.corners;
        let (px, py) = (x as f32, y as f32);
        let first = ((b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py)) / self.area;
        let second = ((c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py)) / self.area;
        [first, second, 1.0 - first - second]
    }

    /// 1 / the distance there.
    fn near(&self, parts: [f32; 3]) -> f32 {
        let [a, b, c] = self.corners;
        parts[0] * a[2] + parts[1] * b[2] + parts[2] * c[2]
    }

    /// Each corner's share of what's there, allowing for its distance.
    fn shares(&self, parts: [f32; 3], near: f32) -> [f32; 3] {
        std::array::from_fn(|corner| parts[corner] * self.corners[corner][2] / near)
    }
}

/// Less solid than this, and a cut-out's picture has a hole there.
const SOLID: f32 = 0.4;

/// Everything a pixel's colour is worked out from.
struct Studio<'a> {
    scene: &'a Scene,
    /// Each vehicle's, in the row's order.
    paints: &'a [Paint],
    camera: Camera,
    projected: Vec<Vec3>,
}

impl Scene {
    /// Draws the truck on a background (red, green, blue), `width` by `height` pixels: blue,
    /// green, red and alpha bytes, row by row, as the screen takes them. `is_smooth` draws it
    /// larger and brings it down, for still pictures.
    pub fn draw(
        &self,
        paints: &[Paint],
        view: &View,
        width: usize,
        height: usize,
        background: [u8; 3],
        is_smooth: bool,
    ) -> Vec<u8> {
        self.draw_while(
            paints,
            view,
            [width, height],
            background,
            is_smooth,
            &|| true,
        )
        .unwrap_or_default()
    }

    /// As `draw`, for as long as `is_wanted` says so: `None` once it doesn't (the truck was turned
    /// again before the picture was done).
    pub fn draw_while(
        &self,
        paints: &[Paint],
        view: &View,
        [width, height]: [usize; 2],
        background: [u8; 3],
        is_smooth: bool,
        is_wanted: &(dyn Fn() -> bool + Sync),
    ) -> Option<Vec<u8>> {
        // Small pictures have more to a pixel (a whole grille), and are quick to draw.
        const SMALL: usize = 250_000;
        let detail = match is_smooth {
            true if width * height < SMALL => 3,
            true => 2,
            false => 1,
        };
        if width == 0 || height == 0 {
            return Some(Vec::new());
        }
        let wide = width * detail;
        let back = background.map(|part| levelled_back(f32::from(part) / 255.0));
        let camera = Camera::new(self, view);
        let size = [wide as f32, (height * detail) as f32];
        let studio = Studio {
            scene: self,
            paints,
            projected: camera.project_all(&self.vertices, view.zoom, size),
            camera,
        };
        let shades = Shades::new();
        let mut pixels = vec![0; width * height * 4];
        // More bands than threads, each thread taking the next one: the truck's middle takes far
        // longer than the background above it.
        let rows = height.div_ceil(threads() * 3);
        let lists = studio.by_band([wide, height * detail], rows * detail);
        let bands = Mutex::new(pixels.chunks_mut(width * 4 * rows).enumerate());
        std::thread::scope(|scope| {
            for _ in 0..threads() {
                scope.spawn(|| {
                    loop {
                        // Held only while taking a band, which can't panic.
                        let next = bands.lock().unwrap_or_else(PoisonError::into_inner).next();
                        let Some((index, pixels)) = next.filter(|_| is_wanted()) else {
                            return;
                        };
                        let high = pixels.len() / (width * 4) * detail;
                        let mut colours = vec![back; wide * high];
                        let mut band = Band {
                            top: index * rows * detail,
                            width: wide,
                            height: high,
                            nearest: vec![0.0; colours.len()],
                            seen: vec![0; colours.len()],
                            colours: &mut colours,
                        };
                        // In the scene's own order, whichever thread listed them.
                        let triangles = lists.iter().filter_map(|lists| lists.get(index));
                        studio.draw(&mut band, triangles.flatten().copied());
                        bring_down(&colours, wide, detail, &shades, pixels);
                    }
                });
            }
        });
        is_wanted().then_some(pixels)
    }
}

/// The screen's 256 shades by the light they show, worked out once: working it out for every pixel
/// took longer than drawing them.
struct Shades(Vec<u8>);

impl Shades {
    /// Fine enough that the darkest shades, which are the closest together, come out right.
    const STEPS: usize = 1 << 14;

    fn new() -> Self {
        let shade = |step: usize| {
            // By its root, which is spread much like the shades are.
            let root = step as f32 / Self::STEPS as f32;
            ((root * root).powf(1.0 / 2.2) * 255.0).round() as u8
        };
        Self((0..=Self::STEPS).map(shade).collect())
    }

    fn of(&self, light: f32) -> u8 {
        let step = (level(light).sqrt() * Self::STEPS as f32).round() as usize;
        self.0.get(step).copied().unwrap_or(255)
    }
}

/// Brings a band drawn `detail` times as large down to the screen's pixels.
fn bring_down(colours: &[Vec3], wide: usize, detail: usize, shades: &Shades, pixels: &mut [u8]) {
    let share = 1.0 / (detail * detail) as f32;
    let width = wide / detail;
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (index % width, index / width);
        let mut sum = [0.0; 3];
        for row in 0..detail {
            let start = (y * detail + row) * wide + x * detail;
            for colour in colours.get(start..start + detail).unwrap_or_default() {
                sum = add(sum, *colour);
            }
        }
        let [red, green, blue] = sum.map(|part| shades.of(part * share));
        *pixel = [blue, green, red, 255];
    }
}

impl Studio<'_> {
    /// The triangles that reach each band of `rows` rows: a list of bands from each thread, for its
    /// share of the scene. Most of a truck's triangles are too small or too far to one side to
    /// reach any pixel's middle, and are in none.
    fn by_band(&self, [width, height]: [usize; 2], rows: usize) -> Vec<Vec<Vec<u32>>> {
        let triangles = &self.scene.triangles;
        let share = triangles.len().div_ceil(threads()).max(1);
        let mut lists = vec![vec![Vec::new(); height.div_ceil(rows)]; threads()];
        std::thread::scope(|scope| {
            for (part, lists) in lists.iter_mut().enumerate() {
                scope.spawn(move || {
                    let first = part * share;
                    for (index, triangle) in triangles.iter().enumerate().skip(first).take(share) {
                        let Some(outline) = self.outline(triangle, 0, [width, height]) else {
                            continue;
                        };
                        let bands = outline.top / rows..=outline.bottom / rows;
                        for list in lists.get_mut(bands).unwrap_or_default() {
                            list.push(index as u32);
                        }
                    }
                });
            }
        });
        lists
    }

    /// Draws the solid surfaces that are seen, and the glass in front of them.
    fn draw(&self, band: &mut Band, triangles: impl Iterator<Item = u32>) {
        let (top, size) = (band.top, [band.width, band.height]);
        let mut glass = Vec::new();
        for index in triangles {
            let triangle = &self.scene.triangles[index as usize];
            let Some(outline) = self.outline(triangle, top, size) else {
                continue;
            };
            let Some(material) = self.scene.materials.get(triangle.material as usize) else {
                continue;
            };
            if material.surface == Surface::Glass {
                glass.push((triangle, material, outline));
            } else {
                self.find_nearest(band, index, triangle, material, &outline);
            }
        }
        for at in 0..band.colours.len() {
            if band.nearest[at] <= 0.0 {
                continue;
            }
            let triangle = &self.scene.triangles[band.seen[at] as usize];
            let Some(outline) = self.outline(triangle, top, size) else {
                continue;
            };
            let parts = outline.parts_at(at % band.width, band.top + at / band.width);
            let point = self.point(triangle, outline.shares(parts, outline.near(parts)));
            let material = &self.scene.materials[triangle.material as usize];
            if let Some(colour) = self.colour(&point, material, band.colours[at]) {
                band.colours[at] = colour;
            }
        }
        for (triangle, material, outline) in glass {
            for y in outline.top..=outline.bottom {
                for x in outline.left..=outline.right {
                    let parts = outline.parts_at(x, y);
                    if parts.iter().any(|part| *part < 0.0) {
                        continue;
                    }
                    let near = outline.near(parts);
                    let at = (y - band.top) * band.width + x;
                    if near <= band.nearest[at] {
                        continue;
                    }
                    let point = self.point(triangle, outline.shares(parts, near));
                    if let Some(colour) = self.colour(&point, material, band.colours[at]) {
                        band.colours[at] = colour;
                    }
                }
            }
        }
    }

    fn outline(&self, triangle: &Triangle, top: usize, size: [usize; 2]) -> Option<Outline> {
        let [a, b, c] = triangle.corners;
        let corner = |index: u32| self.projected.get(index as usize).copied();
        Outline::new([corner(a)?, corner(b)?, corner(c)?], top, size)
    }

    /// What's at a place in a triangle. Only for one with an outline, whose corners are there.
    fn point(&self, triangle: &Triangle, shares: [f32; 3]) -> Vertex {
        let corners = triangle
            .corners
            .map(|index| &self.scene.vertices[index as usize]);
        blend(corners, shares)
    }

    /// Notes where a solid triangle is the nearest so far, but in its picture's holes.
    fn find_nearest(
        &self,
        band: &mut Band,
        index: u32,
        triangle: &Triangle,
        material: &Material,
        outline: &Outline,
    ) {
        let holes = material
            .picture
            .as_ref()
            .filter(|_| material.surface == Surface::CutOut);
        for y in outline.top..=outline.bottom {
            for x in outline.left..=outline.right {
                let parts = outline.parts_at(x, y);
                if parts.iter().any(|part| *part < 0.0) {
                    continue;
                }
                let near = outline.near(parts);
                let at = (y - band.top) * band.width + x;
                if near <= band.nearest[at] {
                    continue;
                }
                if let Some(picture) = holes {
                    let point = self.point(triangle, outline.shares(parts, near));
                    if picture.sample(point.uv)[3] < SOLID {
                        continue;
                    }
                }
                band.nearest[at] = near;
                band.seen[at] = index;
            }
        }
    }

    /// A point's colour; `None` where its surface has a hole.
    fn colour(&self, point: &Vertex, material: &Material, behind: Vec3) -> Option<Vec3> {
        let texel = material
            .picture
            .as_ref()
            .map_or([0.7, 0.7, 0.7, 1.0], |picture| picture.sample(point.uv));
        if material.surface == Surface::CutOut && texel[3] < SOLID {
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
            let paint = self.paints.get(material.painted_as).or(self.paints.first());
            scale(
                paint.map_or([0.5; 3], |paint| paint.at(point.paint_uv)),
                shade,
            )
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
            let pixels = Scene::default().draw(&[paint], &View::default(), 2, 1, background, true);
            let [red, green, blue] = background;
            assert_eq!(pixels, [blue, green, red, 255].repeat(2));
        }
    }

    #[test]
    fn a_picture_no_longer_wanted_is_given_up() {
        let paint = Paint {
            base: [0.5; 3],
            picture: None,
            colours: [[1.0; 3]; 3],
            is_airbrush: false,
        };
        let draw = |is_wanted: bool| {
            let scene = Scene::default();
            scene.draw_while(
                std::slice::from_ref(&paint),
                &View::default(),
                [4, 4],
                [9; 3],
                false,
                &|| is_wanted,
            )
        };
        assert_eq!(draw(true).map(|pixels| pixels.len()), Some(64));
        assert_eq!(draw(false), None);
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
