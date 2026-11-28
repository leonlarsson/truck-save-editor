//! The map's roads: every road and junction on the game's map as the line it runs along (read
//! from its files, see `gamedata::lines_of`; a dot for the few without one, or for all of them
//! with the legend's Roads as dots), the ones driven in this save in the accent colour, and where
//! the player's truck is. The mouse wheel zooms around the pointer, dragging moves the map, and
//! buttons do both from the keyboard. A click on a city's name, a garage or the truck opens its
//! panel (the list of cities, Garages and Fleet open the same panels from the keyboard). The
//! viewpoints and photo trophies are marked too, each opening its panel (the Gallery lists them).
//!
//! Drawn the way web maps are: in square tiles at fixed zoom levels, each drawn once in the
//! background and kept. Moving the map reuses the tiles already drawn; zooming shows the nearest
//! level's tiles, scaled, with coarser ones underneath, until sharper ones are ready on top, so
//! nothing goes blank or jumps. The truck is drawn over the tiles on every frame, at one size.
//! Hundreds of thousands of dots are far too many to draw as shapes on every frame.
//!
//! Live's map can tilt while it follows the running game's truck (`Camera`): turned with the
//! truck and seen from behind and above it. Then the roads near the truck are drawn as shapes on
//! every frame instead (a flat picture can't be tilted), and everything else on the map goes
//! through the same projection (`Projection`).

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::{
    ActiveTheme as _, Sizable as _,
    button::{Button, ButtonGroup, ButtonVariants as _},
    h_flex, v_flex,
};
use gpui_kit::{
    App, AppContext as _, BorderStyle, Bounds, Context, Corners, Entity, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, Point, Render,
    RenderImage, Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, Task, Window,
    canvas, div, point, prelude::FluentBuilder as _, px, quad, rems, size,
};

use crate::game_data;
use crate::i18n::t;
use crate::pages::details;
use crate::pages::gallery::{self, GalleryKind};
use crate::session::Session;
use crate::ui::Tip as _;

/// A tile's side, in screen pixels.
const TILE: f32 = 256.0;
/// The deepest zoom level (each level is twice as close as the one before).
const MAX_LEVEL: i32 = 13;
/// How many levels coarser a tile can be to stand in for one not drawn yet.
const BACKING_LEVELS: i32 = 6;
/// How many tiles are kept; the least recently shown go first.
const KEPT_TILES: usize = 160;
/// The side of the cells roads are sorted into, in metres, to find a tile's roads quickly.
const CELL: f32 = 5000.0;
/// A dot's size on screen, in pixels, zoomed out; dots grow as the map is zoomed in.
const DOT: f32 = 2.0;
/// The largest a dot gets, in pixels.
const LARGEST_DOT: f32 = 6.0;
/// How many metres a dot stands for once zoomed in (about a road piece).
const DOT_METRES: f32 = 40.0;
/// How wide a road is drawn: this many metres once zoomed in, between these widths in pixels.
const ROAD_METRES: f32 = 14.0;
const THINNEST_ROAD: f32 = 1.0;
const WIDEST_ROAD: f32 = 6.0;
/// Farther out than this many metres a pixel, driven roads are drawn a pixel wider.
const DRIVEN_WIDER_FROM: f32 = 40.0;
/// The truck's marker's radius on screen, in pixels.
const MARKER: f32 = 6.0;
/// The running game's truck's marker: how far the arrowhead's tip is from its middle, and the
/// radius of the soft disc behind it, in pixels.
const LIVE_ARROW: f32 = 11.0;
const LIVE_HALO: f32 = 18.0;
/// The trail behind the running game's truck: its width in pixels, and how far apart two of its
/// points can be, in metres, and still be joined (farther: the truck was moved, not driven).
const TRAIL_WIDTH: f32 = 3.0;
const TRAIL_GAP: f32 = 500.0;
/// How far apart, in pixels, two points of the trail are drawn: closer ones change nothing.
const TRAIL_DETAIL: f32 = 2.0;
/// The flag on the job's destination: its pole's height and the flag's size, in pixels.
const FLAG_POLE: f32 = 18.0;
const FLAG_WIDTH: f32 = 11.0;
const FLAG_HEIGHT: f32 = 8.0;
/// The closest zoom: metres a screen pixel shows.
const CLOSEST: f32 = 1.5;
/// One button press's zoom.
const STEP: f32 = 1.6;
/// A garage's square on the map, in pixels (the headquarters' a little bigger).
const GARAGE: f32 = 7.0;
/// Room a city's name takes, roughly, per character and in height, in pixels: names that would
/// overlap a bigger city's aren't shown.
const NAME_CHARACTER: f32 = 6.5;
const NAME_HEIGHT: f32 = 16.0;
/// How far the pointer can move between pressing and letting go for it to be a click, not a drag,
/// in pixels.
const CLICK_SLOP: f32 = 4.0;
/// How much bigger than its marker a garage or the truck is to the pointer, in pixels on each
/// side: small marks are hard to hit.
const HIT_MARGIN: f32 = 3.0;
/// How close a found city is shown: metres a screen pixel covers (the city and its roads).
const FOUND_ZOOM: f32 = 25.0;
/// A viewpoint's or photo trophy's marker, in pixels: with its icon once zoomed in closer than
/// `MARKER_ICON_ZOOM` metres a pixel, a small dot farther out (hundreds would cover the map).
const GALLERY_MARKER: f32 = 24.0;
const GALLERY_DOT: f32 = 8.0;
const MARKER_ICON_ZOOM: f32 = 250.0;
/// Live's tilted map (see `Camera`): how far below the horizon the view looks at the most tilt
/// (the Tilt slider's end, 80° back from straight down; straight down is 90), and how tall it is
/// as an angle, in degrees; where the truck sits, as a share of the map's height from its top;
/// how far ahead roads (and names and markers) are drawn, in multiples of the camera's distance
/// from the truck; and from what share of that they fade out (the far edge of the drawn roads
/// isn't a hard line). Steeply tilted, the horizon shows inside the map, with nothing above it:
/// the player's choice.
pub const MOST_TILT_DEGREES: f32 = 10.0;
const TILT_FIELD_DEGREES: f32 = 45.0;
const TILT_TRUCK_AT: f32 = 0.72;
const TILT_FARTHEST_AHEAD: f32 = 6.0;
const TILT_FADE_FROM: f32 = 0.55;
/// The closest a point can be to the tilted map's camera and still be drawn, in multiples of its
/// distance from the truck (closer is about under the camera, or behind it).
const TILT_NEAREST: f32 = 0.15;
/// The farthest out the tilted map zooms: metres a pixel at the truck. Farther out it would draw
/// most of the map's roads as shapes on every frame.
const TILT_FARTHEST_ZOOM: f32 = 12.0;
/// How close the tilted map starts: metres a pixel at the truck, close enough to see the road
/// and the junctions coming up.
const TILT_START_ZOOM: f32 = 0.7;
/// The closest the tilted map zooms: metres a pixel at the truck (a lane is then about twenty
/// pixels wide). Its roads are shapes, so they stay sharp however close.
const TILT_CLOSEST: f32 = 0.15;
/// How wide a road is on the tilted map: this many metres (a road of two lanes and its edges),
/// up to this many pixels at the truck.
const TILT_ROAD_METRES: f32 = 9.0;
const TILT_WIDEST_ROAD: f32 = 60.0;
/// How wide the road driven this session is on the tilted map, as a share of the road's width.
const TILT_TRAIL_SHARE: f32 = 0.35;
/// From what half width, in pixels, the tilted map rounds off the ends of its roads (narrower,
/// a square end is too small to notice).
const ROUNDED_FROM: f32 = 2.0;
/// How much of the accent's saturation the roads driven keep in the dark theme.
const DRIVEN_SATURATION_DARK: f32 = 0.7;
/// How many pixels on screen a piece of a road on the tilted map spans at most (curves are drawn
/// as short straight pieces).
const TILT_PIECE: f32 = 6.0;
/// How many widths a road on the tilted map is drawn in for each doubling of its width, per pixel
/// of its width at the truck, and at least and at most: wide roads need more, or each change of
/// width would show as a step along the road. With these a step is under a pixel or so.
const TILT_BANDS_PER_PIXEL: f32 = 0.7;
const TILT_FEWEST_BANDS: f32 = 6.0;
const TILT_MOST_BANDS: f32 = 48.0;
/// The running game's truck glides from one position the game sends to the next, so it (and a
/// map following it) moves smoothly instead of in steps. Each glide takes as long as the wait for
/// that position did (the game sends about ten a second, not exactly), so the truck keeps moving
/// without stopping between positions; between these bounds.
const SHORTEST_GLIDE: std::time::Duration = std::time::Duration::from_millis(30);
const LONGEST_GLIDE: std::time::Duration = std::time::Duration::from_millis(250);

/// What the map shows: the point in the middle (in the game's metres, `x` east and `z` south)
/// and how many metres one screen pixel covers.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    x: f32,
    z: f32,
    metres_per_pixel: f32,
}

/// The map's extent: every road inside it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct World {
    west: f32,
    east: f32,
    north: f32,
    south: f32,
}

/// The roads, sorted into cells so a tile finds its own without looking at all of them.
struct Index {
    roads: Arc<Vec<gamedata::MapRoad>>,
    world: World,
    /// Metres per pixel at level 0, where one tile holds the whole map.
    base: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
    /// How the roads run, sorted into the same cells (a line into every cell it may cross).
    lines: Arc<Vec<gamedata::MapLine>>,
    line_cells: HashMap<(i32, i32), Vec<u32>>,
    /// The roads and junctions that have a line: the others are drawn as a dot where they are.
    lined: HashSet<u64>,
}

impl Index {
    fn new(roads: Arc<Vec<gamedata::MapRoad>>, lines: Arc<Vec<gamedata::MapLine>>) -> Option<Self> {
        let world = world_of(&roads)?;
        let base = (world.east - world.west).max(world.south - world.north) / TILE;
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, road) in roads.iter().enumerate() {
            cells
                .entry(cell_of(road.x, road.z))
                .or_default()
                .push(index as u32);
        }
        let mut line_cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        let mut lined = HashSet::new();
        for (index, line) in lines.iter().enumerate() {
            lined.insert(line.id);
            // A curve bulges past the straight line between its ends: a quarter of its length
            // covers any the game makes.
            let bulge = line.length() * 0.25;
            let first = cell_of(
                line.from[0].min(line.to[0]) - bulge,
                line.from[1].min(line.to[1]) - bulge,
            );
            let last = cell_of(
                line.from[0].max(line.to[0]) + bulge,
                line.from[1].max(line.to[1]) + bulge,
            );
            for x in first.0..=last.0 {
                for z in first.1..=last.1 {
                    line_cells.entry((x, z)).or_default().push(index as u32);
                }
            }
        }
        Some(Self {
            roads,
            world,
            base,
            cells,
            lines,
            line_cells,
            lined,
        })
    }

    fn metres_per_pixel(&self, level: i32) -> f32 {
        self.base / 2f32.powi(level)
    }

    /// A tile's side, in metres.
    fn tile_metres(&self, level: i32) -> f32 {
        TILE * self.metres_per_pixel(level)
    }

    /// The level whose tiles are at least as sharp as the view.
    fn level_for(&self, view: View) -> i32 {
        ((self.base / view.metres_per_pixel).log2().ceil() as i32).clamp(0, MAX_LEVEL)
    }

    /// A tile's extent, in the game's metres: west, north, east, south.
    fn tile_extent(&self, key: TileKey) -> (f32, f32, f32, f32) {
        let side = self.tile_metres(key.level);
        let west = self.world.west + key.x as f32 * side;
        let north = self.world.north + key.y as f32 * side;
        (west, north, west + side, north + side)
    }

    /// Every road in the cells this extent touches.
    fn roads_in(&self, west: f32, north: f32, east: f32, south: f32) -> Vec<&gamedata::MapRoad> {
        let (first, last) = (cell_of(west, north), cell_of(east, south));
        let mut found = Vec::new();
        for x in first.0..=last.0 {
            for z in first.1..=last.1 {
                if let Some(indices) = self.cells.get(&(x, z)) {
                    found.extend(indices.iter().map(|&index| &self.roads[index as usize]));
                }
            }
        }
        found
    }

    /// Every line in the cells this extent touches, each once.
    fn lines_in(&self, west: f32, north: f32, east: f32, south: f32) -> Vec<&gamedata::MapLine> {
        let (first, last) = (cell_of(west, north), cell_of(east, south));
        let mut indices: Vec<u32> = Vec::new();
        for x in first.0..=last.0 {
            for z in first.1..=last.1 {
                if let Some(found) = self.line_cells.get(&(x, z)) {
                    indices.extend(found);
                }
            }
        }
        // A line that crosses cells is in each of them.
        indices.sort_unstable();
        indices.dedup();
        indices
            .into_iter()
            .map(|index| &self.lines[index as usize])
            .collect()
    }
}

fn cell_of(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}

/// The map's cities and garages, by city: where each city's name goes (the middle of its biggest
/// area) and its size, and where the city's garage is.
struct Places {
    cities: Vec<MapCity>,
    garages: HashMap<String, (f32, f32)>,
}

struct MapCity {
    token: String,
    x: f32,
    z: f32,
    /// Its biggest area, in square metres: bigger cities' names win where names would overlap.
    size: f32,
}

impl Places {
    fn new(places: &[gamedata::MapPlace]) -> Self {
        let mut cities: HashMap<&str, MapCity> = HashMap::new();
        let mut garages = HashMap::new();
        for place in places {
            match place.kind {
                gamedata::MapPlaceKind::CityArea => {
                    let size = place.width * place.depth;
                    let city = cities.entry(&place.city).or_insert(MapCity {
                        token: place.city.clone(),
                        x: place.x,
                        z: place.z,
                        size: 0.0,
                    });
                    if size > city.size {
                        *city = MapCity {
                            token: place.city.clone(),
                            x: place.x,
                            z: place.z,
                            size,
                        };
                    }
                }
                gamedata::MapPlaceKind::Garage => {
                    garages
                        .entry(place.city.clone())
                        .or_insert((place.x, place.z));
                }
            }
        }
        let mut cities: Vec<MapCity> = cities.into_values().collect();
        cities.sort_by(|a, b| b.size.total_cmp(&a.size));
        Self { cities, garages }
    }
}

/// Something on the map that opens a panel when clicked.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// A city, by token.
    City(String),
    /// A garage, by its unit's id, and its city's token.
    Garage { id: String, city: String },
    /// The player's truck, by its unit's id.
    Truck(String),
    /// A viewpoint or photo trophy, by kind and id.
    Gallery(GalleryKind, String),
}

/// A viewpoint or photo trophy on screen.
struct MapGalleryMarker {
    at: Point<Pixels>,
    kind: GalleryKind,
    id: String,
    is_done: bool,
    /// Its icon shows (zoomed in), else it's a dot.
    has_icon: bool,
}

impl MapGalleryMarker {
    /// The game's own map icon for it, as the game's map draws it.
    fn game_icon_name(&self) -> &'static str {
        match (self.kind, self.is_done) {
            (GalleryKind::Viewpoint, true) => "viewpoint",
            (GalleryKind::Viewpoint, false) => "viewpoint_unseen",
            (GalleryKind::Landmark, true) => "photo_sight_captured",
            (GalleryKind::Landmark, false) => "photo_sight_not_captured",
        }
    }

    fn side(&self) -> Pixels {
        px(if self.has_icon {
            GALLERY_MARKER
        } else {
            GALLERY_DOT
        })
    }
}

/// A city's name on screen: the room it takes, and whether the player has been there.
struct MapName {
    room: Bounds<Pixels>,
    name: SharedString,
    token: String,
    is_visited: bool,
    /// The city found last (Find a city, or Show on map): marked, and always named.
    is_found: bool,
}

/// One of the player's garages on screen.
struct MapGarage {
    at: Point<Pixels>,
    is_headquarters: bool,
    id: String,
    city: String,
}

impl MapGarage {
    fn side(&self) -> Pixels {
        if self.is_headquarters {
            px(GARAGE + 3.0)
        } else {
            px(GARAGE)
        }
    }
}

/// A square of `side` around `at`, grown by `margin` on each side.
fn square_around(at: Point<Pixels>, side: Pixels, margin: f32) -> Bounds<Pixels> {
    let half = side / 2.0 + px(margin);
    Bounds::new(
        point(at.x - half, at.y - half),
        size(half * 2.0, half * 2.0),
    )
}

/// One tile: its zoom level and place in that level's grid.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct TileKey {
    level: i32,
    x: i32,
    y: i32,
}

/// What the map shows: each of the legend's items, on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layers {
    driven: bool,
    not_driven: bool,
    truck: bool,
    /// Where the truck is right now, while the game runs (see `crate::live`).
    live: bool,
    garages: bool,
    names: bool,
    viewpoints: bool,
    photo_trophies: bool,
    /// The road driven since the game was first heard, behind the running game's truck, and the
    /// flag on its job's destination (Live's settings turn these off; the legend doesn't list
    /// them).
    trail: bool,
    destination: bool,
}

impl Default for Layers {
    fn default() -> Self {
        Self {
            driven: true,
            not_driven: true,
            truck: true,
            live: true,
            garages: true,
            names: true,
            viewpoints: true,
            photo_trophies: true,
            trail: true,
            destination: true,
        }
    }
}

/// One of the things the map can show or hide: the legend's items, and Live's trail and flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Driven,
    NotDriven,
    /// The player's truck where the save left it.
    Truck,
    Live,
    Garages,
    Names,
    Viewpoints,
    PhotoTrophies,
    Trail,
    Destination,
}

impl Layers {
    /// The switch for a layer.
    fn switch(&mut self, layer: Layer) -> &mut bool {
        match layer {
            Layer::Driven => &mut self.driven,
            Layer::NotDriven => &mut self.not_driven,
            Layer::Truck => &mut self.truck,
            Layer::Live => &mut self.live,
            Layer::Garages => &mut self.garages,
            Layer::Names => &mut self.names,
            Layer::Viewpoints => &mut self.viewpoints,
            Layer::PhotoTrophies => &mut self.photo_trophies,
            Layer::Trail => &mut self.trail,
            Layer::Destination => &mut self.destination,
        }
    }

    fn shows(&self, layer: Layer) -> bool {
        // A copy to ask (`Layers` is `Copy`): `switch` borrows what it's called on mutably.
        let mut copy = *self;
        *copy.switch(layer)
    }

    fn toggle(&mut self, layer: Layer) {
        let shown = self.switch(layer);
        *shown = !*shown;
    }
}

/// What tiles are drawn for: new tiles when any of it changes.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    driven: usize,
    is_dark: bool,
    scale: f32,
    /// Which roads are drawn: driven, not driven.
    roads: (bool, bool),
    /// Roads as dots, not lines (the player's choice, kept in the settings).
    as_dots: bool,
}

/// The colours tiles are drawn in, as blue, green, red, alpha (GPUI's image order).
#[derive(Clone, Copy)]
struct Palette {
    /// `None` for roads not shown.
    road: Option<[u8; 4]>,
    driven: Option<[u8; 4]>,
}

fn bgra(color: Rgba, alpha: f32) -> [u8; 4] {
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    [
        byte(color.b),
        byte(color.g),
        byte(color.r),
        byte(color.a * alpha),
    ]
}

/// A tile drawn: its picture (`None` where it has no roads), and when it was last shown.
struct Tile {
    image: Option<Arc<RenderImage>>,
    shown: u64,
}

pub struct MapView {
    session: Entity<Session>,
    view: Option<View>,
    /// Where the map's area is on screen, as last laid out (set while painting).
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
    index: Option<Arc<Index>>,
    is_indexing: bool,
    /// What the tiles are drawn for, and the roads driven then.
    look: Option<Look>,
    driven: Option<Arc<HashSet<u64>>>,
    tiles: HashMap<TileKey, Tile>,
    /// Tiles being drawn.
    drawing: HashSet<TileKey>,
    /// Counts frames, to keep the tiles shown most recently.
    frame: u64,
    /// Dragging: where the pointer went down, and the view then.
    drag: Option<(Point<Pixels>, View)>,
    places: Option<Arc<Places>>,
    /// What the map shows; the legend turns each on and off.
    layers: Layers,
    /// What a click opens, where it is on screen, topmost first (as last drawn).
    targets: Vec<(Bounds<Pixels>, Target)>,
    /// Where the pointer is over the map (`None` when it's elsewhere).
    pointer: Option<Point<Pixels>>,
    /// What the pointer is over, worked out again on every frame: the map moves under a still
    /// pointer when zoomed.
    hovered: Option<Target>,
    /// The city found last, by token: marked on the map.
    found: Option<String>,
    /// Whether the map still has to move to the found city (it's asked for before the map has
    /// been laid out, or before the game's places are read).
    needs_to_show_found: bool,
    /// Whether the map keeps the running game's truck in the middle (Live's map). Dragging the
    /// map lets go.
    follows_live: bool,
    /// Whether the map still has to move in close on the truck it started following.
    needs_live_zoom: bool,
    /// Only the map, edge to edge, without its legend and frame: for Live, which lays its own
    /// cards and buttons over it (`zoom_in`, `zoom_out`, `fit`).
    is_bare: bool,
    /// The city the running game's job goes to, by token: flagged on the map.
    destination: Option<String>,
    /// How far the map tilts while it follows the running game's vehicle, 0 (flat) to 1 (the
    /// most, `MOST_TILT_DEGREES`): Live's Tilt slider.
    tilt_wanted: f32,
    /// Whether the next change of tilt jumps there rather than moving (the slider being dragged:
    /// the drag itself is the movement).
    snaps_next_tilt: bool,
    /// The tilted map's camera, while the map is tilted (set on every frame).
    camera: Option<Camera>,
    /// The running game's truck gliding to where the game last said it is.
    glide: Option<Glide>,
    /// How tilted the map is drawn: 0 flat, 1 tilted, and between while it turns and tilts into
    /// place (`tilt_change`).
    tilt: f32,
    tilt_change: Option<Change>,
    /// The zoom gliding in, when the map starts following the truck or tilts.
    zoom_change: Option<Change>,
    /// While following, whether the vehicle is in the middle of the map rather than low on it,
    /// and whether north stays up instead of the map turning with the vehicle (Live's settings).
    centres_vehicle: bool,
    keeps_north_up: bool,
    /// How far the map is turned with the vehicle: 0 north up, 1 the way it points, between
    /// while it turns into place (`turn_change`).
    turn: f32,
    turn_change: Option<Change>,
    _work: Vec<Task<()>>,
}

impl MapView {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        // The running game's truck moves: drawn again with each new position.
        crate::live::observe(cx).detach();
        Self {
            session,
            view: None,
            area: Rc::new(Cell::new(None)),
            index: None,
            is_indexing: false,
            look: None,
            driven: None,
            tiles: HashMap::new(),
            drawing: HashSet::new(),
            frame: 0,
            drag: None,
            places: None,
            layers: Layers::default(),
            targets: Vec::new(),
            pointer: None,
            hovered: None,
            found: None,
            needs_to_show_found: false,
            follows_live: false,
            needs_live_zoom: false,
            is_bare: false,
            destination: None,
            tilt_wanted: 0.0,
            snaps_next_tilt: false,
            camera: None,
            glide: None,
            tilt: 0.0,
            tilt_change: None,
            zoom_change: None,
            centres_vehicle: true,
            keeps_north_up: true,
            turn: 0.0,
            turn_change: None,
            _work: Vec::new(),
        }
    }

    /// The view that shows the whole map in an area of this size.
    fn fitted(world: World, width: f32, height: f32) -> View {
        let metres_per_pixel = ((world.east - world.west) / width.max(1.0))
            .max((world.south - world.north) / height.max(1.0))
            * 1.05;
        View {
            x: (world.west + world.east) / 2.0,
            z: (world.north + world.south) / 2.0,
            metres_per_pixel,
        }
    }

    /// The farthest zoom: a little beyond the whole map.
    fn farthest(&self) -> f32 {
        match (&self.index, self.area.get()) {
            (Some(index), Some(area)) => {
                Self::fitted(
                    index.world,
                    f32::from(area.size.width),
                    f32::from(area.size.height),
                )
                .metres_per_pixel
                    * 1.5
            }
            _ => f32::MAX,
        }
    }

    /// Zooms by `factor` (above 1 zooms out) keeping the point under `at` (on screen) in place;
    /// without one, the middle.
    fn zoom(&mut self, factor: f32, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let (Some(view), Some(area)) = (self.view, self.area.get()) else {
            return;
        };
        // The player zooms: any zoom gliding in stops where it is.
        self.zoom_change = None;
        let at = at.unwrap_or(area.center());
        let from_middle = (
            f32::from(at.x - area.center().x),
            f32::from(at.y - area.center().y),
        );
        let under = (
            view.x + from_middle.0 * view.metres_per_pixel,
            view.z + from_middle.1 * view.metres_per_pixel,
        );
        // Tilted or turning with the vehicle (roads drawn as shapes), much closer in (see
        // `TILT_CLOSEST`), and not as far out (see `TILT_FARTHEST_ZOOM`).
        let is_shaped = self.follows_live && self.wants_shapes();
        let farthest = if is_shaped {
            TILT_FARTHEST_ZOOM
        } else {
            self.farthest()
        };
        let closest = if is_shaped { TILT_CLOSEST } else { CLOSEST };
        let metres_per_pixel = (view.metres_per_pixel * factor).clamp(closest, farthest);
        self.view = Some(View {
            x: under.0 - from_middle.0 * metres_per_pixel,
            z: under.1 - from_middle.1 * metres_per_pixel,
            metres_per_pixel,
        });
        cx.notify();
    }

    /// Shows the whole map.
    pub fn fit(&mut self, cx: &mut Context<Self>) {
        // Flat and north up at once: the whole map moving there would draw every road as a shape.
        self.tilt = 0.0;
        self.tilt_change = None;
        self.turn = 0.0;
        self.turn_change = None;
        self.zoom_change = None;
        if let (Some(index), Some(area)) = (&self.index, self.area.get()) {
            self.view = Some(Self::fitted(
                index.world,
                f32::from(area.size.width),
                f32::from(area.size.height),
            ));
            cx.notify();
        }
    }

    /// Gets ready what the next frame needs: the roads sorted, the roads driven, and the tiles
    /// in view (drawn in the background, as many as are missing).
    fn prepare(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(roads) = game_data::map_roads(cx) else {
            return;
        };
        let lines = game_data::map_lines(cx).unwrap_or_default();
        let Some(index) = self.index.clone() else {
            if !self.is_indexing {
                self.is_indexing = true;
                self._work.push(cx.spawn(async move |this, cx| {
                    let index = cx
                        .background_spawn(async move { Index::new(roads, lines).map(Arc::new) })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.index = index;
                        cx.notify();
                    });
                }));
            }
            return;
        };

        if self.places.is_none()
            && let Some(places) = game_data::map_places(cx)
        {
            self.places = Some(Arc::new(Places::new(&places)));
        }

        // A new look (roads driven, light or dark, screen resolution): tiles drawn again.
        let document = self.session.read(cx).preview();
        let look = Look {
            driven: save::discovered_roads(&document),
            is_dark: cx.theme().is_dark(),
            scale: window.scale_factor(),
            roads: (self.layers.driven, self.layers.not_driven),
            as_dots: crate::settings::get(cx).map_roads_as_dots,
        };
        if self.look.as_ref() != Some(&look) {
            self.look = Some(look);
            self.driven = None;
            self.drawing.clear();
            for (_, tile) in self.tiles.drain() {
                if let Some(image) = tile.image {
                    cx.drop_image(image, None);
                }
            }
            self._work.push(cx.spawn(async move |this, cx| {
                let driven = cx
                    .background_spawn(async move {
                        let driven: HashSet<u64> = document
                            .first_of_kind("economy")
                            .map(|economy| {
                                economy
                                    .items("discovered_items")
                                    .iter()
                                    .filter_map(|id| id.parse().ok())
                                    .collect()
                            })
                            .unwrap_or_default();
                        Arc::new(driven)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.driven = Some(driven);
                    cx.notify();
                });
            }));
        }

        let Some(area) = self.area.get() else {
            return;
        };
        self.view.get_or_insert_with(|| {
            Self::fitted(
                index.world,
                f32::from(area.size.width),
                f32::from(area.size.height),
            )
        });
        if self.needs_to_show_found {
            self.show_found();
        }
        let Some(view) = self.view else {
            return;
        };
        let Some(driven) = self.driven.clone() else {
            return;
        };
        // Tilted, the roads are drawn as shapes on every frame, not from tiles.
        if self.camera.is_some() {
            return;
        }
        let level = index.level_for(view);
        let missing: Vec<TileKey> = visible_tiles(&index, view, area, level)
            .into_iter()
            .filter(|key| !self.tiles.contains_key(key) && !self.drawing.contains(key))
            .collect();
        if missing.is_empty() {
            return;
        }
        self.drawing.extend(missing.iter().copied());
        let theme = cx.theme();
        let palette = Palette {
            road: self
                .layers
                .not_driven
                .then(|| bgra(theme.muted_foreground.into(), 0.4)),
            driven: self
                .layers
                .driven
                .then(|| bgra(driven_colour(theme).into(), 1.0)),
        };
        let look = self.look.clone();
        let scale = window.scale_factor();
        let as_dots = crate::settings::get(cx).map_roads_as_dots;
        self._work.retain(|task| !task.is_ready());
        self._work.push(cx.spawn(async move |this, cx| {
            let drawn = cx
                .background_spawn(async move {
                    missing
                        .into_iter()
                        .map(|key| {
                            (
                                key,
                                draw_tile(&index, &driven, key, palette, scale, as_dots),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                // Drawn for a look that's gone: of no use.
                if this.look != look {
                    for (_, image) in drawn {
                        if let Some(image) = image {
                            cx.drop_image(Arc::new(image), None);
                        }
                    }
                    return;
                }
                let frame = this.frame;
                for (key, image) in drawn {
                    this.drawing.remove(&key);
                    this.tiles.insert(
                        key,
                        Tile {
                            image: image.map(Arc::new),
                            shown: frame,
                        },
                    );
                }
                this.forget_old_tiles(cx);
                cx.notify();
            });
        }));
    }

    /// Keeps the tiles shown most recently, up to `KEPT_TILES`.
    fn forget_old_tiles(&mut self, cx: &mut Context<Self>) {
        if self.tiles.len() <= KEPT_TILES {
            return;
        }
        let mut by_age: Vec<(TileKey, u64)> = self
            .tiles
            .iter()
            .map(|(key, tile)| (*key, tile.shown))
            .collect();
        by_age.sort_by_key(|(_, shown)| *shown);
        let extra = self.tiles.len() - KEPT_TILES;
        for (key, _) in by_age.into_iter().take(extra) {
            if let Some(Tile {
                image: Some(image), ..
            }) = self.tiles.remove(&key)
            {
                cx.drop_image(image, None);
            }
        }
    }

    /// The cities' names to show, where, and whether the player has been there: the save's
    /// cities in view, biggest first, each only where it doesn't overlap one already placed.
    fn names(&self, cx: &App) -> Vec<MapName> {
        let (Some(places), Some(projection), Some(area)) =
            (&self.places, self.projection(), self.area.get())
        else {
            return Vec::new();
        };
        if !self.layers.names {
            return Vec::new();
        }
        let visits: HashMap<String, u32> = self
            .session
            .read(cx)
            .cities()
            .into_iter()
            .map(|city| (city.token, city.visits))
            .collect();
        let mut taken: Vec<Bounds<Pixels>> = Vec::new();
        let mut names = Vec::new();
        // The found city first, so it's always named; then the biggest first.
        let found = self.found.as_deref();
        let in_order = places
            .cities
            .iter()
            .filter(|city| Some(city.token.as_str()) == found)
            .chain(
                places
                    .cities
                    .iter()
                    .filter(|city| Some(city.token.as_str()) != found),
            );
        for city in in_order {
            // Only the game's cities (the map holds other areas named like them).
            let Some(&visited) = visits.get(&city.token) else {
                continue;
            };
            let Some(at) = projection.project(city.x, city.z) else {
                continue;
            };
            let name: SharedString = game_data::city_name(cx, &city.token).into();
            let width = name.chars().count() as f32 * NAME_CHARACTER + 8.0;
            let room = Bounds::new(
                point(at.x - px(width / 2.0), at.y - px(NAME_HEIGHT / 2.0)),
                size(px(width), px(NAME_HEIGHT)),
            );
            // Whole names only: one cut off at the edge reads as another word.
            let fits = area.contains(&room.origin) && area.contains(&room.bottom_right());
            if !fits || taken.iter().any(|other| other.intersects(&room)) {
                continue;
            }
            taken.push(room);
            names.push(MapName {
                room,
                name,
                token: city.token.clone(),
                is_visited: visited > 0,
                is_found: Some(city.token.as_str()) == found,
            });
        }
        names
    }

    /// The player's garages on screen, the headquarters marked.
    fn garages(&self, cx: &App) -> Vec<MapGarage> {
        let (Some(places), Some(projection), Some(area)) =
            (&self.places, self.projection(), self.area.get())
        else {
            return Vec::new();
        };
        if !self.layers.garages {
            return Vec::new();
        }
        let session = self.session.read(cx);
        let headquarters = session.career().hq_city.clone();
        session
            .garages()
            .into_iter()
            .filter(|garage| garage.is_owned)
            .filter_map(|garage| {
                let &(x, z) = places.garages.get(&garage.city)?;
                let at = projection.project(x, z)?;
                area.contains(&at).then(|| MapGarage {
                    at,
                    is_headquarters: garage.city == headquarters,
                    id: garage.id,
                    city: garage.city,
                })
            })
            .collect()
    }

    /// The viewpoints and photo trophies on screen (those whose layer shows).
    fn gallery_markers(&self, cx: &App) -> Vec<MapGalleryMarker> {
        let (Some(view), Some(projection), Some(area)) =
            (self.view, self.projection(), self.area.get())
        else {
            return Vec::new();
        };
        if !self.layers.viewpoints && !self.layers.photo_trophies {
            return Vec::new();
        }
        let has_icon = view.metres_per_pixel <= MARKER_ICON_ZOOM;
        gallery::entries(self.session.read(cx), cx)
            .into_iter()
            .filter(|entry| match entry.kind {
                GalleryKind::Viewpoint => self.layers.viewpoints,
                GalleryKind::Landmark => self.layers.photo_trophies,
            })
            .filter_map(|entry| {
                let (x, z) = entry.position?;
                let at = projection.project(x, z)?;
                area.contains(&at).then(|| MapGalleryMarker {
                    at,
                    kind: entry.kind,
                    is_done: entry.progress.is_done(),
                    id: entry.item.id,
                    has_icon,
                })
            })
            .collect()
    }

    /// Only the map, edge to edge: no legend, no frame (see `is_bare`).
    pub fn bare(mut self) -> Self {
        self.is_bare = true;
        self
    }

    /// Flags the city the running game's job goes to (`None`: no flag).
    pub fn set_destination(&mut self, city: Option<String>, cx: &mut Context<Self>) {
        if self.destination != city {
            self.destination = city;
            cx.notify();
        }
    }

    /// One step closer, or farther out, around the middle (the legend's + and −).
    pub fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.zoom(1.0 / STEP, None, cx);
    }

    pub fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.zoom(STEP, None, cx);
    }

    /// Tilts the map this far while it follows the running game's vehicle (0 flat, 1 the most:
    /// Live's Tilt slider). It moves there, unless `snaps` (while the slider is dragged).
    pub fn set_tilt(&mut self, tilt: f32, snaps: bool, cx: &mut Context<Self>) {
        let tilt = tilt.clamp(0.0, 1.0);
        if self.tilt_wanted == tilt {
            return;
        }
        let was_tilted = self.tilt_wanted > 0.0;
        self.tilt_wanted = tilt;
        self.snaps_next_tilt = snaps;
        // From flat to tilted, or back: tilted only while following, so tilting follows the
        // vehicle again (it may have been let go by a drag, or Whole map), close in.
        if (tilt > 0.0) != was_tilted {
            if tilt > 0.0 {
                self.follows_live = true;
            }
            self.needs_live_zoom = self.follows_live;
        }
        cx.notify();
    }

    /// While following, the vehicle in the middle of the map, or low on it with more of the road
    /// ahead (Live's Centred on you). Only when there's an ahead: tilted, or turning with it.
    pub fn set_centres_vehicle(&mut self, centres: bool, cx: &mut Context<Self>) {
        self.centres_vehicle = centres;
        cx.notify();
    }

    /// While following, north always up, or the map turning with the vehicle (Live's North up).
    pub fn set_keeps_north_up(&mut self, keeps_north_up: bool, cx: &mut Context<Self>) {
        if self.keeps_north_up != keeps_north_up {
            self.keeps_north_up = keeps_north_up;
            // It only turns while following: turning it on follows again, close in.
            if !keeps_north_up {
                self.follows_live = true;
            }
            self.needs_live_zoom = self.follows_live;
            cx.notify();
        }
    }

    /// How far the map is set to tilt while it follows the running game's vehicle (0 flat): the
    /// slider's value, not the tilt drawn this moment (which moves there).
    pub fn tilt_wanted(&self) -> f32 {
        self.tilt_wanted
    }

    /// Whether north stays up while the map follows the running game's vehicle.
    pub fn keeps_north_up(&self) -> bool {
        self.keeps_north_up
    }

    /// Whether, while following, the map is drawn through the camera (roads as shapes): tilted,
    /// or turning with the vehicle.
    fn wants_shapes(&self) -> bool {
        self.tilt_wanted > 0.0 || !self.keeps_north_up
    }

    /// Shows or hides one of the things the map shows (Live's settings).
    pub fn set_layer(&mut self, layer: Layer, shown: bool, cx: &mut Context<Self>) {
        let switch = self.layers.switch(layer);
        if *switch != shown {
            *switch = shown;
            cx.notify();
        }
    }

    /// How the map's points get to the screen as last drawn.
    fn projection(&self) -> Option<Projection> {
        match self.camera {
            Some(camera) => Some(Projection::Tilted(camera)),
            None => Some(Projection::Flat(self.view?, self.area.get()?)),
        }
    }

    /// Where the running game's truck is drawn: gliding to where the game last said it is
    /// (`SHORTEST_GLIDE`), asking for frames until it's there.
    fn glided(&mut self, to: Option<Pose>, window: &mut Window) -> Option<Pose> {
        let Some(to) = to else {
            self.glide = None;
            return None;
        };
        let now = std::time::Instant::now();
        let glide = match self.glide {
            Some(glide) if glide.to == to => glide,
            Some(glide) => {
                let from = glide.at(now);
                // Far away: moved there (a ferry, quick travel), not driven. No gliding.
                let is_jump = (to.x - from.x).hypot(to.z - from.z) > TRAIL_GAP;
                Glide {
                    from: if is_jump { to } else { from },
                    to,
                    started: now,
                    // As long as this position took to come.
                    lasts: now
                        .saturating_duration_since(glide.started)
                        .clamp(SHORTEST_GLIDE, LONGEST_GLIDE),
                }
            }
            None => Glide {
                from: to,
                to,
                started: now,
                lasts: SHORTEST_GLIDE,
            },
        };
        self.glide = Some(glide);
        if !glide.is_done(now) {
            window.request_animation_frame();
        }
        Some(glide.at(now))
    }

    /// Whether the map keeps the running game's truck in the middle.
    pub fn follows_live(&self) -> bool {
        self.follows_live
    }

    /// Starts or stops keeping the running game's truck in the middle, close up.
    pub fn follow_live(&mut self, follows: bool, cx: &mut Context<Self>) {
        self.follows_live = follows;
        self.needs_live_zoom = follows;
        cx.notify();
    }

    /// Moves the map to a point, close up (a viewpoint's or photo trophy's Show on map).
    pub fn find_point(&mut self, x: f32, z: f32, cx: &mut Context<Self>) {
        self.found = None;
        self.needs_to_show_found = false;
        let metres_per_pixel = self
            .view
            .map(|view| view.metres_per_pixel.clamp(CLOSEST, FOUND_ZOOM))
            .unwrap_or(FOUND_ZOOM);
        self.view = Some(View {
            x,
            z,
            metres_per_pixel,
        });
        cx.notify();
    }

    /// Moves the map to a city and marks it (Find a city, Show on map); done as soon as the map
    /// is ready, if it isn't yet.
    pub fn find_city(&mut self, token: &str, cx: &mut Context<Self>) {
        self.found = Some(token.to_string());
        self.needs_to_show_found = true;
        self.show_found();
        cx.notify();
    }

    /// Centres the found city, close up, once the map and the game's places are there.
    fn show_found(&mut self) {
        let (Some(token), Some(places), Some(view)) = (&self.found, &self.places, self.view) else {
            return;
        };
        // Where its name goes (the middle of its biggest area), else its garage.
        let position = places
            .cities
            .iter()
            .find(|city| &city.token == token)
            .map(|city| (city.x, city.z))
            .or_else(|| places.garages.get(token).copied());
        let Some((x, z)) = position else {
            return;
        };
        self.view = Some(View {
            x,
            z,
            // Closer, never farther out than the view already is.
            metres_per_pixel: view.metres_per_pixel.clamp(CLOSEST, FOUND_ZOOM),
        });
        self.needs_to_show_found = false;
    }

    /// What's under the pointer, the topmost first.
    fn target_at(&self, at: Point<Pixels>) -> Option<Target> {
        self.targets
            .iter()
            .find(|(bounds, _)| bounds.contains(&at))
            .map(|(_, target)| target.clone())
    }

    /// Opens what was clicked in its panel.
    fn open(&self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session.clone();
        match target {
            Target::City(token) => {
                // Already on the map: Show on map just moves to the city again.
                let map = cx.entity().downgrade();
                let show_on_map: details::ShowOnMap = std::rc::Rc::new(move |token, _, cx| {
                    let _ = map.update(cx, |map, cx| map.find_city(token, cx));
                });
                details::open_city(session, &token, Some(show_on_map), window, cx)
            }
            Target::Garage { id, .. } => {
                let garage = session
                    .read(cx)
                    .garages()
                    .into_iter()
                    .find(|garage| garage.id == id);
                if let Some(garage) = garage {
                    details::open_garage(session, &garage, window, cx);
                }
            }
            Target::Gallery(kind, id) => gallery::open(session, (kind, id), window, cx),
            Target::Truck(id) => {
                let truck = session
                    .read(cx)
                    .vehicles()
                    .into_iter()
                    .find(|vehicle| vehicle.id == id);
                if let Some(truck) = truck {
                    details::open_vehicle(session, &truck, window, cx);
                }
            }
        }
    }

    /// What to paint for each tile in view, marking the tiles used as shown: the tile itself
    /// once drawn, otherwise the closest coarser tile drawn, scaled up and cut to the missing
    /// tile's square (never underneath a tile that's ready, where it would show through the gaps
    /// between roads). Each entry: the square to fill, where the picture goes, the picture.
    fn tiles_to_paint(&mut self) -> Vec<TilePaint> {
        let (Some(index), Some(view), Some(area)) = (&self.index, self.view, self.area.get())
        else {
            return Vec::new();
        };
        if self.camera.is_some() {
            return Vec::new();
        }
        self.frame += 1;
        let level = index.level_for(view);
        let mut paint = Vec::new();
        for key in visible_tiles(index, view, area, level) {
            let square = tile_bounds(index, key, view, area);
            // The tile, else its closest drawn ancestor (`None` for one with no roads).
            let found = (0..=BACKING_LEVELS.min(level)).find_map(|up| {
                let ancestor = TileKey {
                    level: key.level - up,
                    x: key.x >> up,
                    y: key.y >> up,
                };
                self.tiles.get_mut(&ancestor).map(|tile| {
                    tile.shown = self.frame;
                    (ancestor, tile.image.clone())
                })
            });
            if let Some((ancestor, Some(image))) = found {
                paint.push(TilePaint {
                    square,
                    placed: tile_bounds(index, ancestor, view, area),
                    image,
                });
            }
        }
        paint
    }
}

/// One square of the map to paint: `square` on screen, filled from `image` placed at `placed`
/// (the same for a tile drawn at this zoom; bigger, for a coarser one standing in).
struct TilePaint {
    square: Bounds<Pixels>,
    placed: Bounds<Pixels>,
    image: Arc<RenderImage>,
}

/// Where a point of the map (in the game's metres) is on screen.
fn to_screen(view: View, area: Bounds<Pixels>, x: f32, z: f32) -> Point<Pixels> {
    point(
        area.center().x + px((x - view.x) / view.metres_per_pixel),
        area.center().y + px((z - view.z) / view.metres_per_pixel),
    )
}

/// Where the running game's truck is (in the game's metres) and the way it points (0 to 1,
/// counterclockwise from north, as the game says it).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    x: f32,
    z: f32,
    heading: f32,
}

/// The truck gliding from where it was drawn to where the game says it is now (see
/// `SHORTEST_GLIDE`).
#[derive(Clone, Copy, Debug)]
struct Glide {
    from: Pose,
    to: Pose,
    started: std::time::Instant,
    /// How long it takes.
    lasts: std::time::Duration,
}

impl Glide {
    /// Where the truck is drawn at a moment: part of the way from `from` to `to`.
    fn at(&self, now: std::time::Instant) -> Pose {
        let share = (now.saturating_duration_since(self.started).as_secs_f32()
            / self.lasts.as_secs_f32().max(0.001))
        .clamp(0.0, 1.0);
        if share >= 1.0 {
            return self.to;
        }
        // The short way round: from 0.95 to 0.05 is a tenth of a turn, not nine tenths.
        let mut turn = self.to.heading - self.from.heading;
        turn -= turn.round();
        Pose {
            x: self.from.x + (self.to.x - self.from.x) * share,
            z: self.from.z + (self.to.z - self.from.z) * share,
            heading: (self.from.heading + turn * share).rem_euclid(1.0),
        }
    }

    fn is_done(&self, now: std::time::Instant) -> bool {
        now.saturating_duration_since(self.started) >= self.lasts
    }
}

/// A number changing from one value to another over a while (the map's tilt, its zoom).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Change {
    from: f32,
    to: f32,
    started: std::time::Instant,
    lasts: std::time::Duration,
}

impl Change {
    /// How far through it is at a moment, 0 to 1.
    fn share(&self, now: std::time::Instant) -> f32 {
        (now.saturating_duration_since(self.started).as_secs_f32()
            / self.lasts.as_secs_f32().max(0.001))
        .clamp(0.0, 1.0)
    }

    fn is_done(&self, now: std::time::Instant) -> bool {
        self.share(now) >= 1.0
    }
}

/// Moves `value` towards `wanted`: starts a change when what's wanted is new (or jumps there when
/// `snaps`), and takes the change one frame on. Whether it's still changing (more frames wanted).
fn advance(
    value: &mut f32,
    change: &mut Option<Change>,
    wanted: f32,
    snaps: bool,
    now: std::time::Instant,
    lasts: std::time::Duration,
    easing: &gpui_kit::base::Easing,
) -> bool {
    let heading_for = change.map_or(*value, |change| change.to);
    if wanted != heading_for {
        if snaps {
            *value = wanted;
            *change = None;
        } else {
            *change = Some(Change {
                from: *value,
                to: wanted,
                started: now,
                lasts,
            });
        }
    }
    match *change {
        Some(going) if going.is_done(now) => {
            *value = going.to;
            *change = None;
            false
        }
        Some(going) => {
            *value = going.from + (going.to - going.from) * easing.sample(going.share(now));
            true
        }
        None => false,
    }
}

/// Live's tilted map: the ground seen from behind and above the truck, the way it drives
/// pointing up, as a sat nav shows the road ahead. A pinhole camera looks down at the truck at
/// up to `MOST_TILT_DEGREES` below the horizon, far enough back that at the truck one pixel is as many metres
/// as the flat map's zoom says: things ahead get smaller with distance, things behind bigger.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Camera {
    /// The truck, in the game's metres.
    x: f32,
    z: f32,
    /// The way the truck points, and a quarter turn to its right, on the ground (east, south),
    /// one metre long each.
    ahead: [f32; 2],
    right: [f32; 2],
    /// How far the camera is from the truck, along the way it looks, in metres.
    distance: f32,
    /// The camera's focal length, in pixels: how big one metre is, one metre away.
    focal: f32,
    /// The sine and cosine of how far below the horizon it looks.
    sin: f32,
    cos: f32,
    /// Where the truck is on screen.
    truck_at: Point<Pixels>,
}

impl Camera {
    /// The camera `tilt` of the way from looking straight down (0) to tilted (1), and turned
    /// `turn` of the way from north up (0) to the way the vehicle points (1). At 0 and 0 it draws
    /// exactly as the flat map does, so the map can tilt and turn into place.
    /// `truck_share` is where the vehicle sits once tilted or turned, as a share of the map's
    /// height from its top (`TILT_TRUCK_AT`, or a half: in the middle).
    fn new(
        pose: Pose,
        metres_per_pixel: f32,
        area: Bounds<Pixels>,
        tilt: f32,
        turn: f32,
        truck_share: f32,
    ) -> Self {
        // Turned from north towards the vehicle's heading, the short way round.
        let mut heading = pose.heading;
        heading -= heading.round();
        let angle = heading * turn * std::f32::consts::TAU;
        let ahead = [-angle.sin(), -angle.cos()];
        let height = f32::from(area.size.height).max(1.0);
        let focal = height / 2.0 / (TILT_FIELD_DEGREES.to_radians() / 2.0).tan();
        let pitch =
            90f32.to_radians() + (MOST_TILT_DEGREES.to_radians() - 90f32.to_radians()) * tilt;
        // Low on the map only where there's an ahead to see more of.
        let truck_share = 0.5 + (truck_share - 0.5) * tilt.max(turn);
        Self {
            x: pose.x,
            z: pose.z,
            ahead,
            right: [-ahead[1], ahead[0]],
            distance: focal * metres_per_pixel,
            focal,
            sin: pitch.sin(),
            cos: pitch.cos(),
            truck_at: point(area.center().x, area.origin.y + px(height * truck_share)),
        }
    }

    /// A point of the map on the ground as the truck sees it: metres to its right, and ahead.
    fn ground(&self, x: f32, z: f32) -> (f32, f32) {
        let (east, south) = (x - self.x, z - self.z);
        (
            east * self.right[0] + south * self.right[1],
            east * self.ahead[0] + south * self.ahead[1],
        )
    }

    /// How far from the camera, along the way it looks, a point this far ahead of the truck is.
    fn depth(&self, ahead: f32) -> f32 {
        ahead * self.cos + self.distance
    }

    /// How much bigger something at this depth is drawn than at the truck.
    fn scale(&self, depth: f32) -> f32 {
        self.distance / depth
    }

    /// Where a point on the ground, as the truck sees it, is on screen; `None` when it's about
    /// under the camera, or behind it.
    fn project_ground(&self, right: f32, ahead: f32) -> Option<Point<Pixels>> {
        let depth = self.depth(ahead);
        (depth >= self.distance * TILT_NEAREST).then(|| {
            point(
                self.truck_at.x + px(self.focal * right / depth),
                self.truck_at.y - px(self.focal * ahead * self.sin / depth),
            )
        })
    }

    /// Where a point of the map is on screen: `None` behind the camera, and beyond where roads
    /// fade out (steeply tilted, every far-off city's name would line up along the horizon).
    fn project(&self, x: f32, z: f32) -> Option<Point<Pixels>> {
        let (right, ahead) = self.ground(x, z);
        if ahead > self.distance * TILT_FARTHEST_AHEAD {
            return None;
        }
        self.project_ground(right, ahead)
    }

    /// How far ahead of the truck roads are drawn, in metres: to the top of the map, or to
    /// where they've faded out if that's nearer.
    fn farthest_ahead(&self, area: Bounds<Pixels>) -> f32 {
        let faded = self.distance * TILT_FARTHEST_AHEAD;
        // The point on the ground at the map's top edge, if the edge is below the horizon.
        let above = f32::from(self.truck_at.y - area.origin.y);
        let below_horizon = self.focal * self.sin - above * self.cos;
        if below_horizon > 0.0 {
            faded.min(above * self.distance / below_horizon * 1.05)
        } else {
            faded
        }
    }

    /// The part of the map the view can show (west, north, east, south, in metres): around the
    /// ground between the map's bottom edge and the farthest point drawn.
    fn extent(&self, area: Bounds<Pixels>) -> (f32, f32, f32, f32) {
        let below = f32::from(area.bottom() - self.truck_at.y);
        let behind = -below * self.distance / (self.focal * self.sin + below * self.cos);
        let half_width = f32::from(area.size.width) / 2.0;
        let (mut west, mut north, mut east, mut south) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for ahead in [behind, self.farthest_ahead(area)] {
            // As wide as the screen at that depth.
            let side = half_width * self.depth(ahead) / self.focal;
            for right in [-side, side] {
                let x = self.x + right * self.right[0] + ahead * self.ahead[0];
                let z = self.z + right * self.right[1] + ahead * self.ahead[1];
                (west, east) = (west.min(x), east.max(x));
                (north, south) = (north.min(z), south.max(z));
            }
        }
        (west, north, east, south)
    }
}

/// How the map's points get to the screen: flat, as on every map, or tilted (Live's, following
/// the truck).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Projection {
    Flat(View, Bounds<Pixels>),
    Tilted(Camera),
}

impl Projection {
    /// Where a point of the map is on screen (`None`: it can't be seen, behind the tilted
    /// map's camera).
    fn project(&self, x: f32, z: f32) -> Option<Point<Pixels>> {
        match self {
            Projection::Flat(view, area) => Some(to_screen(*view, *area, x, z)),
            Projection::Tilted(camera) => camera.project(x, z),
        }
    }
}

/// Runs of points cut to a rectangle: each piece clipped to it, a run broken where it leaves and
/// starting again where it comes back. GPUI draws nothing of a shape that reaches far outside
/// the window (the tilted map's road behind the truck goes thousands of pixels below it).
fn clip_runs(runs: Vec<Vec<Point<Pixels>>>, to: Bounds<Pixels>) -> Vec<Vec<Point<Pixels>>> {
    let (left, top) = (f32::from(to.left()), f32::from(to.top()));
    let (right, bottom) = (f32::from(to.right()), f32::from(to.bottom()));
    let mut clipped: Vec<Vec<Point<Pixels>>> = Vec::new();
    for run in runs {
        let mut current: Vec<Point<Pixels>> = Vec::new();
        for pair in run.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let (x0, y0) = (f32::from(from.x), f32::from(from.y));
            let (dx, dy) = (f32::from(to.x) - x0, f32::from(to.y) - y0);
            // Liang–Barsky: the share of the piece, from `enter` to `leave`, inside.
            let (mut enter, mut leave) = (0.0_f32, 1.0_f32);
            let mut is_inside = true;
            for (step, room) in [
                (-dx, x0 - left),
                (dx, right - x0),
                (-dy, y0 - top),
                (dy, bottom - y0),
            ] {
                if step == 0.0 {
                    if room < 0.0 {
                        is_inside = false;
                    }
                } else {
                    let share = room / step;
                    if step < 0.0 {
                        enter = enter.max(share);
                    } else {
                        leave = leave.min(share);
                    }
                }
            }
            if !is_inside || enter > leave {
                // Wholly outside: the run so far ends.
                if current.len() >= 2 {
                    clipped.push(std::mem::take(&mut current));
                }
                current.clear();
                continue;
            }
            let at = |share: f32| point(px(x0 + dx * share), px(y0 + dy * share));
            if current.is_empty() || enter > 0.0 {
                if current.len() >= 2 {
                    clipped.push(std::mem::take(&mut current));
                }
                current = vec![at(enter)];
            }
            current.push(at(leave));
            if leave < 1.0 {
                // It leaves here: the run ends.
                clipped.push(std::mem::take(&mut current));
            }
        }
        if current.len() >= 2 {
            clipped.push(current);
        }
    }
    clipped
}

/// The colour of the roads driven: the accent, a little less saturated in the dark theme, where
/// a whole map of roads in the full accent glares.
fn driven_colour(theme: &gpui_kit::component::Theme) -> Hsla {
    let accent = theme.primary;
    if theme.is_dark() {
        Hsla {
            s: accent.s * DRIVEN_SATURATION_DARK,
            ..accent
        }
    } else {
        accent
    }
}

/// A disc as a polygon around a point, with enough corners to look round at its size.
fn disc(centre: Point<Pixels>, radius: f32) -> Vec<Point<Pixels>> {
    let corners = ((radius * 1.5) as usize).clamp(8, 32);
    (0..corners)
        .map(|corner| {
            let angle = corner as f32 / corners as f32 * std::f32::consts::TAU;
            point(
                centre.x + px(radius * angle.cos()),
                centre.y + px(radius * angle.sin()),
            )
        })
        .collect()
}

/// How wide a road is drawn at the truck on the tilted map, in pixels, at a zoom.
fn tilted_road_width(metres_per_pixel: f32) -> f32 {
    (TILT_ROAD_METRES / metres_per_pixel).clamp(THINNEST_ROAD, TILT_WIDEST_ROAD)
}

/// Roads on the tilted map drawn at one width and colour: runs of points on screen.
struct TiltedRoads {
    width: Pixels,
    colour: Hsla,
    runs: Vec<Vec<Point<Pixels>>>,
}

/// The roads the tilted map shows, as shapes: wider and stronger near the truck, thinner and
/// fainter far ahead, the driven ones on top. Roads are sorted by how far away each piece is
/// into bands of width (see `TILT_BANDS_PER_PIXEL`), so a few dozen shapes draw them all.
fn tilted_roads(
    index: &Index,
    driven: &HashSet<u64>,
    camera: &Camera,
    area: Bounds<Pixels>,
    colours: (Option<Hsla>, Option<Hsla>),
    background: Hsla,
    metres_per_pixel: f32,
) -> Vec<TiltedRoads> {
    let (west, north, east, south) = camera.extent(area);
    let lines = index.lines_in(west, north, east, south);
    let farthest = camera.farthest_ahead(area);
    // Where the roads fade out: the scale at the start of the fade and at its end.
    let faded_ahead = camera.distance * TILT_FARTHEST_AHEAD;
    let fade_from = camera.scale(camera.depth(faded_ahead * TILT_FADE_FROM));
    let fade_to = camera.scale(camera.depth(faded_ahead));
    let width_at_truck = tilted_road_width(metres_per_pixel);
    let bands_per_doubling =
        (width_at_truck * TILT_BANDS_PER_PIXEL).clamp(TILT_FEWEST_BANDS, TILT_MOST_BANDS);
    let band_of = |scale: f32| (scale.log2() * bands_per_doubling).round() as i32;
    // The screen and a little around it (a road's width), where pieces are drawn.
    let near_screen = area.dilate(px(TILT_WIDEST_ROAD * 2.0));
    // Runs by whether they're driven and their band.
    let mut bands: HashMap<(bool, i32), Vec<Vec<Point<Pixels>>>> = HashMap::new();
    for line in lines {
        let is_driven = driven.contains(&line.id);
        if (if is_driven { colours.1 } else { colours.0 }).is_none() {
            continue;
        }
        // Enough pieces that a curve looks like one where it's nearest.
        let nearest_ahead = camera
            .ground(line.from[0], line.from[1])
            .1
            .min(camera.ground(line.to[0], line.to[1]).1);
        let largest_scale = camera.scale(
            camera
                .depth(nearest_ahead)
                .max(camera.distance * TILT_NEAREST),
        );
        let on_screen = line.length() / metres_per_pixel * largest_scale;
        let pieces = ((on_screen / TILT_PIECE).ceil() as usize).clamp(1, 256);
        // The run being drawn: its band and points (the last point, its depth).
        let mut run: Option<(i32, Vec<Point<Pixels>>, f32)> = None;
        // Whether the last point was on screen (or near it): pieces with both ends off it are
        // left out.
        let mut was_on_screen = false;
        for piece in 0..=pieces {
            let at = line.point(piece as f32 / pieces as f32);
            let (right, ahead) = camera.ground(at[0], at[1]);
            let screen = (ahead <= farthest)
                .then(|| camera.project_ground(right, ahead))
                .flatten();
            let Some(screen) = screen else {
                // Out of view: what's drawn so far ends here.
                if let Some((band, points, _)) = run.take()
                    && band != i32::MIN
                {
                    bands.entry((is_driven, band)).or_default().push(points);
                }
                was_on_screen = false;
                continue;
            };
            let depth = camera.depth(ahead);
            let is_on_screen = near_screen.contains(&screen);
            if !is_on_screen && !was_on_screen {
                // Off screen: what's drawn so far ends here, and a new run may start.
                if let Some((band, points, _)) = run.take()
                    && band != i32::MIN
                {
                    bands.entry((is_driven, band)).or_default().push(points);
                }
                run = Some((i32::MIN, vec![screen], depth));
                continue;
            }
            was_on_screen = is_on_screen;
            run = match run.take() {
                None => Some((i32::MIN, vec![screen], depth)),
                Some((band, mut points, last_depth)) => {
                    // The piece's band, by its middle.
                    let piece_band = band_of(camera.scale((depth + last_depth) / 2.0));
                    if band == i32::MIN || band == piece_band {
                        points.push(screen);
                        Some((piece_band, points, depth))
                    } else {
                        // A new band: the new run starts at the piece's start, and the old
                        // one takes in the piece too. The two overlap by a piece, so no seam
                        // shows where their ends meet (the colours are solid: the overlap
                        // doesn't show either).
                        let start = *points.last().unwrap_or(&screen);
                        points.push(screen);
                        bands.entry((is_driven, band)).or_default().push(points);
                        Some((piece_band, vec![start, screen], depth))
                    }
                }
            };
        }
        if let Some((band, points, _)) = run
            && band != i32::MIN
        {
            bands.entry((is_driven, band)).or_default().push(points);
        }
    }
    // Not driven first, far before near: the nearer and the driven on top.
    let mut keys: Vec<(bool, i32)> = bands.keys().copied().collect();
    keys.sort();
    keys.into_iter()
        .filter_map(|key| {
            let (is_driven, band) = key;
            let colour = if is_driven { colours.1 } else { colours.0 }?;
            let scale = 2f32.powf(band as f32 / bands_per_doubling);
            // Looking straight down (the start of a tilt), everything is as far away: no fade.
            let strength = if fade_from - fade_to > 0.0001 {
                ((scale - fade_to) / (fade_from - fade_to)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (strength > 0.0).then(|| TiltedRoads {
                runs: clip_runs(bands.remove(&key).unwrap_or_default(), near_screen),
                width: px((width_at_truck * scale).clamp(0.6, TILT_WIDEST_ROAD * 1.5)),
                // Mixed with the background rather than see-through: where two pieces overlap
                // (a band's end, a junction) it would show darker.
                colour: background.blend(colour.opacity(strength)),
            })
        })
        .collect()
}

/// A colour of one of the game's map icons (a channel's, as its material sets it).
fn game_colour(cx: &App, icon: &str, channel: usize) -> Option<Hsla> {
    let icon = game_data::map_icon(cx, icon)?;
    let [red, green, blue, alpha] = *icon.colours.get(channel)?;
    Some(Hsla::from(Rgba {
        r: f32::from(red) / 255.0,
        g: f32::from(green) / 255.0,
        b: f32::from(blue) / 255.0,
        a: f32::from(alpha) / 255.0,
    }))
}

/// The tiles of a level that the view shows.
fn visible_tiles(index: &Index, view: View, area: Bounds<Pixels>, level: i32) -> Vec<TileKey> {
    let side = index.tile_metres(level);
    let half_width = f32::from(area.size.width) / 2.0 * view.metres_per_pixel;
    let half_height = f32::from(area.size.height) / 2.0 * view.metres_per_pixel;
    let count = 1 << level;
    let column = |x: f32| (((x - index.world.west) / side).floor() as i32).clamp(0, count - 1);
    let row = |z: f32| (((z - index.world.north) / side).floor() as i32).clamp(0, count - 1);
    let (first_x, last_x) = (column(view.x - half_width), column(view.x + half_width));
    let (first_y, last_y) = (row(view.z - half_height), row(view.z + half_height));
    let mut keys = Vec::new();
    for y in first_y..=last_y {
        for x in first_x..=last_x {
            keys.push(TileKey { level, x, y });
        }
    }
    keys
}

/// Where a tile goes on screen.
fn tile_bounds(index: &Index, key: TileKey, view: View, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let (west, north, east, south) = index.tile_extent(key);
    let to_screen = |x: f32, z: f32| {
        point(
            area.center().x + px((x - view.x) / view.metres_per_pixel),
            area.center().y + px((z - view.z) / view.metres_per_pixel),
        )
    };
    Bounds::from_corners(to_screen(west, north), to_screen(east, south))
}

/// The extent of the roads.
fn world_of(roads: &[gamedata::MapRoad]) -> Option<World> {
    let mut world = World {
        west: f32::MAX,
        east: f32::MIN,
        north: f32::MAX,
        south: f32::MIN,
    };
    for road in roads {
        world.west = world.west.min(road.x);
        world.east = world.east.max(road.x);
        world.north = world.north.min(road.z);
        world.south = world.south.max(road.z);
    }
    (world.east > world.west && world.south > world.north).then_some(world)
}

/// The `x` and `z` of a placement (`(x, y, z) (w; x, y, z)`; numbers may be the game's `&hex`
/// floats).
fn placement_xz(placement: &str) -> Option<(f32, f32)> {
    let inside = placement.trim().strip_prefix('(')?.split(')').next()?;
    let mut numbers = inside.split(',').map(sii::value::parse_f32);
    let x = numbers.next()??;
    let _y = numbers.next()??;
    let z = numbers.next()??;
    Some((x, z))
}

/// One tile's picture, at `scale` device pixels per screen pixel: every road in it a dot, the
/// driven ones on top. `None` when no road touches it.
fn draw_tile(
    index: &Index,
    driven: &HashSet<u64>,
    key: TileKey,
    palette: Palette,
    scale: f32,
    as_dots: bool,
) -> Option<RenderImage> {
    let side = (TILE * scale).round() as i64;
    let (west, north, east, south) = index.tile_extent(key);
    let metres = (east - west) / side as f32;
    let dot = ((DOT_METRES / index.metres_per_pixel(key.level)).clamp(DOT, LARGEST_DOT) * scale)
        .round() as i64;
    // Dots just outside the tile reach into it.
    let margin = dot as f32 * metres;
    let roads = index.roads_in(west - margin, north - margin, east + margin, south + margin);
    // As dots: no lines, and every road a dot.
    let lines = if as_dots {
        Vec::new()
    } else {
        index.lines_in(west - margin, north - margin, east + margin, south + margin)
    };
    if roads.is_empty() && lines.is_empty() {
        return None;
    }
    // A road's line is as wide as a road once zoomed in, and never thinner than a hairline.
    let metres_per_pixel = index.metres_per_pixel(key.level);
    let width =
        ((ROAD_METRES / metres_per_pixel).clamp(THINNEST_ROAD, WIDEST_ROAD) * scale).round() as i64;
    // Driven roads a little wider from far away, where a hairline of them would be lost.
    let driven_extra = if metres_per_pixel > DRIVEN_WIDER_FROM {
        scale.round() as i64
    } else {
        0
    };
    let mut pixels = vec![0u8; (side * side * 4) as usize];
    let mut put = |x: i64, y: i64, color: [u8; 4]| {
        if x >= 0 && y >= 0 && x < side && y < side {
            let at = ((y * side + x) * 4) as usize;
            pixels[at..at + 4].copy_from_slice(&color);
        }
    };
    let mut any = false;
    for is_driven in [false, true] {
        let color = if is_driven {
            palette.driven
        } else {
            palette.road
        };
        let Some(color) = color else {
            continue;
        };
        // The roads as they run: points along each line, close enough to leave no gaps.
        let width = (width + if is_driven { driven_extra } else { 0 }).max(1);
        for line in lines
            .iter()
            .filter(|line| driven.contains(&line.id) == is_driven)
        {
            let length = line.length() / metres;
            let steps = ((length / (width as f32 * 0.5).max(0.5)).ceil() as i64).clamp(1, 20_000);
            for step in 0..=steps {
                let at = line.point(step as f32 / steps as f32);
                let x = ((at[0] - west) / metres) as i64 - width / 2;
                let y = ((at[1] - north) / metres) as i64 - width / 2;
                if x + width < 0 || y + width < 0 || x >= side || y >= side {
                    continue;
                }
                any = true;
                for dy in 0..width {
                    for dx in 0..width {
                        put(x + dx, y + dy, color);
                    }
                }
            }
        }
        // The roads and junctions without a line: a dot where each is.
        for road in roads
            .iter()
            .filter(|road| as_dots || !index.lined.contains(&road.id))
            .filter(|road| driven.contains(&road.id) == is_driven)
        {
            let x = ((road.x - west) / metres) as i64 - dot / 2;
            let y = ((road.z - north) / metres) as i64 - dot / 2;
            if x + dot < 0 || y + dot < 0 || x >= side || y >= side {
                continue;
            }
            any = true;
            for dy in 0..dot {
                for dx in 0..dot {
                    put(x + dx, y + dy, color);
                }
            }
        }
    }
    if !any {
        return None;
    }
    let buffer = image::RgbaImage::from_raw(side as u32, side as u32, pixels)?;
    Some(RenderImage::new(vec![image::Frame::new(buffer)]))
}

impl Render for MapView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The running game's truck: where it is (in the game's metres) and where it points.
        // Only when it's this save's game that runs: the other game's positions are on another
        // map.
        let is_this_game = crate::live::snapshot(cx).is_some_and(|snapshot| {
            crate::live::game_of(&snapshot) == self.session.read(cx).game()
        });
        let live = crate::live::snapshot(cx)
            .filter(|snapshot| snapshot.has_position && is_this_game)
            .map(|snapshot| Pose {
                x: snapshot.x as f32,
                z: snapshot.z as f32,
                heading: snapshot.heading,
            });
        let live = self.glided(live, window);
        let now = std::time::Instant::now();
        // A camera move takes longer than a control's: it moves the whole view.
        let move_lasts = cx.theme().motion_tokens().duration_slow * 2;
        let easing = cx.theme().motion_tokens().easing_move.clone();
        // Snapped, not moved: while dragging, and when the system asks for less motion.
        let snaps = self.drag.is_some() || cx.reduce_motion();
        if self.follows_live
            && let (Some(Pose { x, z, .. }), Some(view)) = (live, self.view)
        {
            // Starting to follow (or to tilt, or turn): in close, gliding there.
            if self.needs_live_zoom {
                self.needs_live_zoom = false;
                let (start, closest) = if self.wants_shapes() {
                    (TILT_START_ZOOM, TILT_CLOSEST)
                } else {
                    (FOUND_ZOOM, CLOSEST)
                };
                let to = view.metres_per_pixel.clamp(closest, start);
                self.zoom_change = (!snaps && to != view.metres_per_pixel).then_some(Change {
                    from: view.metres_per_pixel,
                    to,
                    started: now,
                    lasts: move_lasts,
                });
                if self.zoom_change.is_none() {
                    self.view = Some(View {
                        metres_per_pixel: to,
                        ..view
                    });
                }
            }
            let mut metres_per_pixel = self
                .view
                .map_or(view.metres_per_pixel, |view| view.metres_per_pixel);
            match self.zoom_change {
                Some(change) if change.is_done(now) => {
                    metres_per_pixel = change.to;
                    self.zoom_change = None;
                }
                Some(change) => {
                    // Evenly in scale: each frame zooms by the same factor.
                    let share = easing.sample(change.share(now));
                    metres_per_pixel =
                        (change.from.ln() + (change.to.ln() - change.from.ln()) * share).exp();
                    window.request_animation_frame();
                }
                // Tilted or turning, not as far out (see `TILT_FARTHEST_ZOOM`).
                None if self.wants_shapes() => {
                    metres_per_pixel = metres_per_pixel.min(TILT_FARTHEST_ZOOM);
                }
                None => {}
            }
            self.view = Some(View {
                x,
                z,
                metres_per_pixel,
            });
        }
        // Tilted and turned with the vehicle while following, as the player asks; let go
        // (dragged, the whole map), flat and north up again. Between, it moves into place.
        let is_following = self.follows_live && live.is_some();
        let wants_tilt = if is_following { self.tilt_wanted } else { 0.0 };
        let wants_turn = if !self.keeps_north_up && is_following {
            1.0
        } else {
            0.0
        };
        let is_tilting = advance(
            &mut self.tilt,
            &mut self.tilt_change,
            wants_tilt,
            snaps || std::mem::take(&mut self.snaps_next_tilt),
            now,
            move_lasts,
            &easing,
        );
        let is_turning = advance(
            &mut self.turn,
            &mut self.turn_change,
            wants_turn,
            snaps,
            now,
            move_lasts,
            &easing,
        );
        if is_tilting || is_turning {
            window.request_animation_frame();
        }
        // The vehicle low on the screen (more of the road ahead), or in the middle.
        let truck_share = if self.centres_vehicle {
            0.5
        } else {
            TILT_TRUCK_AT
        };
        self.camera = match (live, self.view, self.area.get()) {
            (Some(pose), Some(view), Some(area)) if self.tilt > 0.0 || self.turn > 0.0 => {
                Some(Camera::new(
                    // Around the middle of the view: the vehicle while following, where the map
                    // was let go otherwise.
                    Pose {
                        x: view.x,
                        z: view.z,
                        heading: pose.heading,
                    },
                    view.metres_per_pixel,
                    area,
                    self.tilt,
                    self.turn,
                    truck_share,
                ))
            }
            _ => None,
        };
        self.prepare(window, cx);
        let projection = self.projection();
        // Tilted, the roads as shapes, in the colours the tiles use.
        let tilted = match (
            self.camera,
            &self.index,
            &self.driven,
            self.view,
            self.area.get(),
        ) {
            (Some(camera), Some(index), Some(driven), Some(view), Some(area)) => {
                let theme = cx.theme();
                let colours = (
                    self.layers
                        .not_driven
                        .then(|| theme.muted_foreground.opacity(0.4)),
                    self.layers.driven.then_some(driven_colour(theme)),
                );
                tilted_roads(
                    index,
                    driven,
                    &camera,
                    area,
                    colours,
                    theme.background,
                    view.metres_per_pixel,
                )
            }
            _ => Vec::new(),
        };
        let paint = self.tiles_to_paint();
        let names = self.names(cx);
        let garages = self.garages(cx);
        let gallery_markers = self.gallery_markers(cx);
        // A copy: the legend's switches need the context while the theme is in use.
        let theme = cx.theme().clone();
        // The legend is the map's switches: each item shows or hides what it names, and a
        // hidden one is dimmed and struck through (so it doesn't rest on colour alone).
        let layers = self.layers;
        let item = |id: &'static str,
                    layer: Layer,
                    mark: gpui_kit::AnyElement,
                    label: SharedString,
                    cx: &mut Context<Self>| {
            let shown = layers.shows(layer);
            Button::new(id)
                .ghost()
                .xsmall()
                .tip(if shown {
                    t!(cx, "map-view-hide")
                } else {
                    t!(cx, "map-view-show")
                })
                .child(
                    h_flex()
                        .gap_1p5()
                        .items_center()
                        .text_xs()
                        .when(!shown, |this| this.opacity(0.45).line_through())
                        .child(mark)
                        .child(label),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.layers.toggle(layer);
                    cx.notify();
                }))
        };
        let dot = |color: Hsla| {
            div()
                .size(rems(0.6))
                .rounded_full()
                .bg(color)
                .into_any_element()
        };
        let square = div()
            .size(rems(0.6))
            .bg(theme.foreground)
            .border_1()
            .border_color(theme.background)
            .into_any_element();
        let driven_label = t!(cx, "map-view-driven");
        let not_driven_label = t!(cx, "map-view-not-driven");
        let truck_label = t!(cx, "map-view-truck");
        let live_label = t!(cx, "map-view-live");
        let garages_label = t!(cx, "map-view-garages");
        let names_label = t!(cx, "map-view-names");
        let viewpoints_label = t!(cx, "gallery-viewpoints");
        let photo_trophies_label = t!(cx, "gallery-photo-trophies");
        // The game's own icons in the legend, as on its map; ours without the game.
        let icon_mark = |game_icon: &str, name: gpui_kit::assets::IconName, cx: &App| {
            match game_data::map_icon(cx, game_icon) {
                Some(icon) => crate::ui::GameIconView::new(icon)
                    .size(1.1)
                    .into_any_element(),
                None => gpui_kit::component::Icon::new(name)
                    .xsmall()
                    .into_any_element(),
            }
        };
        let viewpoint_mark = icon_mark("viewpoint", gpui_kit::assets::IconName::Eye, cx);
        let photo_trophy_mark = icon_mark(
            "photo_sight_captured",
            gpui_kit::assets::IconName::Camera,
            cx,
        );
        // The legend's dot for driven roads in the roads' own colour.
        let (driven, muted, danger, info) = (
            driven_colour(&theme),
            theme.muted_foreground,
            theme.danger,
            theme.info,
        );
        let legend = h_flex()
            .gap_1()
            .flex_wrap()
            .items_center()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(item(
                "layer-driven",
                Layer::Driven,
                dot(driven),
                driven_label,
                cx,
            ))
            .child(item(
                "layer-not-driven",
                Layer::NotDriven,
                dot(muted.opacity(0.5)),
                not_driven_label,
                cx,
            ))
            .child(item(
                "layer-truck",
                Layer::Truck,
                dot(danger),
                truck_label,
                cx,
            ))
            // Only while the game is heard: there's nothing to show or hide otherwise.
            .children(live.is_some().then(|| {
                item(
                    "layer-live",
                    Layer::Live,
                    // An arrowhead, where the saved position is a dot: not told apart by colour
                    // alone.
                    gpui_kit::component::Icon::new(gpui_kit::assets::IconName::Navigation)
                        .xsmall()
                        .text_color(info)
                        .into_any_element(),
                    live_label,
                    cx,
                )
            }))
            .child(item(
                "layer-garages",
                Layer::Garages,
                square,
                garages_label,
                cx,
            ))
            .child(item(
                "layer-names",
                Layer::Names,
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .child("Aa")
                    .into_any_element(),
                names_label,
                cx,
            ))
            .child(item(
                "layer-viewpoints",
                Layer::Viewpoints,
                viewpoint_mark,
                viewpoints_label,
                cx,
            ))
            .child(item(
                "layer-photo-trophies",
                Layer::PhotoTrophies,
                photo_trophy_mark,
                photo_trophies_label,
                cx,
            ))
            .child(
                // How roads are drawn, for every map, kept between sessions.
                gpui_kit::component::checkbox::Checkbox::new("roads-as-dots")
                    .label(t!(cx, "map-view-as-dots"))
                    .checked(crate::settings::get(cx).map_roads_as_dots)
                    .on_change(|checked: &bool, _, cx| {
                        let as_dots = *checked;
                        crate::settings::update(cx, |settings| {
                            settings.map_roads_as_dots = as_dots
                        });
                        // Every map on screen draws its tiles again.
                        cx.refresh_windows();
                    }),
            )
            .child(div().flex_1())
            .child(t!(cx, "map-view-hint"))
            .child(
                ButtonGroup::new("map-zoom")
                    .outline()
                    .xsmall()
                    .child(
                        Button::new("zoom-in")
                            .label("+")
                            .tip(t!(cx, "map-view-zoom-in"))
                            .accessibility_label(t!(cx, "map-view-zoom-in")),
                    )
                    .child(
                        Button::new("zoom-out")
                            .label("−")
                            .tip(t!(cx, "map-view-zoom-out"))
                            .accessibility_label(t!(cx, "map-view-zoom-out")),
                    )
                    .child(Button::new("zoom-fit").label(t!(cx, "map-view-fit")))
                    .on_click(cx.listener(
                        |this, clicked: &Vec<usize>, _, cx| match clicked.first() {
                            Some(0) => this.zoom(1.0 / STEP, None, cx),
                            Some(1) => this.zoom(STEP, None, cx),
                            Some(2) => this.fit(cx),
                            _ => {}
                        },
                    )),
            );

        let has_roads = game_data::map_roads(cx).is_some();
        // "Drawing" only while something is: an area with no roads (the sea, past the map's
        // edge) just shows nothing.
        let is_getting_ready =
            self.index.is_none() || self.driven.is_none() || !self.drawing.is_empty();
        let message = if !has_roads {
            Some(t!(cx, "map-view-needs-game"))
        } else if paint.is_empty() && is_getting_ready {
            Some(t!(cx, "map-view-drawing"))
        } else {
            None
        };
        // The truck, drawn over the tiles at one size whatever the zoom.
        let truck = save::position(&self.session.read(cx).preview())
            .and_then(|position| placement_xz(&position.placement))
            .filter(|_| self.layers.truck);
        let truck_at = match (truck, projection, self.area.get()) {
            (Some((x, z)), Some(projection), Some(area)) => {
                projection.project(x, z).filter(|at| area.contains(at))
            }
            _ => None,
        };

        // The running game's truck, over everything: on screen, with the way it points. Heading
        // is 0 to 1 counterclockwise from north, and the screen's y grows downward (south).
        let live_at = match (
            live.filter(|_| self.layers.live),
            projection,
            self.area.get(),
        ) {
            (Some(pose), Some(projection), Some(area)) => {
                let angle = pose.heading * std::f32::consts::TAU;
                // The way it points on screen: towards where a point a metre ahead of it is
                // drawn (straight up once the map has turned with it).
                let at = projection.project(pose.x, pose.z);
                let ahead_at = projection.project(pose.x - angle.sin(), pose.z - angle.cos());
                at.zip(ahead_at)
                    .map(|(at, ahead_at)| {
                        let (x, y) = (f32::from(ahead_at.x - at.x), f32::from(ahead_at.y - at.y));
                        let length = x.hypot(y);
                        let ahead = if length > 0.0 {
                            (x / length, y / length)
                        } else {
                            (-angle.sin(), -angle.cos())
                        };
                        (at, ahead)
                    })
                    .filter(|(at, _)| area.contains(at))
            }
            _ => None,
        };

        // Where the running game's truck has been, as runs of points on screen. A new run starts
        // where two points are far apart: the truck was moved (a ferry, quick travel, a save
        // loaded), not driven.
        let mut trail_runs: Vec<Vec<Point<Pixels>>> = Vec::new();
        if self.layers.live
            && self.layers.trail
            && is_this_game
            && let Some(projection) = projection
        {
            let trail = crate::live::trail(cx);
            let mut before: Option<[f32; 2]> = None;
            for at in trail.iter() {
                let is_new_run = before
                    .is_none_or(|before| (at[0] - before[0]).hypot(at[1] - before[1]) > TRAIL_GAP);
                before = Some(*at);
                // Behind the tilted map's camera: the line breaks off there.
                let Some(on_screen) = projection.project(at[0], at[1]) else {
                    if trail_runs.last().is_some_and(|run| !run.is_empty()) {
                        trail_runs.push(Vec::new());
                    }
                    continue;
                };
                if is_new_run {
                    trail_runs.push(Vec::new());
                }
                if let Some(run) = trail_runs.last_mut() {
                    // Zoomed out, many points fall on the same few pixels: only those that
                    // move the line are kept, so a long session's trail stays cheap to draw.
                    let moves_the_line = run.last().is_none_or(|last| {
                        f32::from(on_screen.x - last.x).abs() >= TRAIL_DETAIL
                            || f32::from(on_screen.y - last.y).abs() >= TRAIL_DETAIL
                    });
                    if moves_the_line {
                        run.push(on_screen);
                    }
                }
            }
        }
        // Cut to the map (and a little around it) so no run reaches far outside the window.
        let trail_runs = match self.area.get() {
            Some(area) => clip_runs(trail_runs, area.dilate(px(TILT_WIDEST_ROAD * 2.0))),
            None => trail_runs,
        };
        // The job's destination: the city's place on the map.
        let destination_at = match (&self.destination, &self.places, projection, self.area.get()) {
            (Some(token), Some(places), Some(projection), Some(area))
                if self.layers.live && self.layers.destination =>
            {
                places
                    .cities
                    .iter()
                    .find(|city| &city.token == token)
                    .and_then(|city| projection.project(city.x, city.z))
                    .filter(|at| area.contains(at))
            }
            _ => None,
        };

        // What a click opens, in the order they're drawn, topmost first: the names (over the
        // map), the viewpoints and photo trophies, the truck, the garages.
        let mut targets = Vec::new();
        for name in &names {
            targets.push((name.room, Target::City(name.token.clone())));
        }
        // The last drawn is on top.
        for marker in gallery_markers.iter().rev() {
            targets.push((
                square_around(marker.at, marker.side(), HIT_MARGIN),
                Target::Gallery(marker.kind, marker.id.clone()),
            ));
        }
        if let (Some(at), Some(id)) = (truck_at, self.session.read(cx).own_truck()) {
            targets.push((
                square_around(at, px(MARKER * 2.0), HIT_MARGIN),
                Target::Truck(id),
            ));
        }
        for garage in &garages {
            targets.push((
                square_around(garage.at, garage.side(), HIT_MARGIN),
                Target::Garage {
                    id: garage.id.clone(),
                    city: garage.city.clone(),
                },
            ));
        }
        self.targets = targets;
        // Nothing is hovered while the map is dragged.
        self.hovered = match (self.pointer, self.drag) {
            (Some(pointer), None) => self.target_at(pointer),
            _ => None,
        };
        // A garage or the truck hovered says what it is, beside it (a name says it already).
        let hover_label = self.hovered.as_ref().and_then(|hovered| {
            let label: SharedString = match hovered {
                Target::City(_) => return None,
                Target::Garage { city, .. } => t!(
                    cx,
                    "detail-garage-in",
                    city = game_data::city_name(cx, city)
                ),
                Target::Truck(_) => t!(cx, "map-view-truck"),
                Target::Gallery(kind, id) => {
                    let entry = gallery::entries(self.session.read(cx), cx)
                        .into_iter()
                        .find(|entry| entry.kind == *kind && &entry.item.id == id)?;
                    t!(
                        cx,
                        "gallery-map-hover",
                        name = game_data::album_item_name(cx, &entry.item),
                        progress = gallery::progress_label(cx, entry.progress)
                    )
                }
            };
            let (bounds, _) = self.targets.iter().find(|(_, target)| target == hovered)?;
            Some((bounds.top_right(), bounds.size.height, label))
        });
        let hovered_city = match &self.hovered {
            Some(Target::City(token)) => Some(token.clone()),
            _ => None,
        };
        let marker = (theme.danger, theme.background);
        // The arrow, its edge, and the disc behind it. Not the accent colour: that's the driven
        // roads', which the truck is usually on.
        let live_marker = (theme.info, theme.background, theme.foreground.opacity(0.22));
        let garage_colors = (theme.foreground, theme.background, theme.primary);
        // Tilted and close in, the trail is as wide as part of the road it runs along.
        let trail_width = match (self.camera, self.view) {
            (Some(_), Some(view)) => {
                (tilted_road_width(view.metres_per_pixel) * TILT_TRAIL_SHARE).max(TRAIL_WIDTH)
            }
            _ => TRAIL_WIDTH,
        };
        let area = self.area.clone();
        let entity = cx.entity().downgrade();
        let map = canvas(
            move |bounds, _, cx| {
                // The area's size decides which tiles show: a new size, a new look.
                if area.get() != Some(bounds) {
                    area.set(Some(bounds));
                    let _ = entity.update(cx, |_, cx| cx.notify());
                }
            },
            move |bounds, _, window, _| {
                // The tilted map's roads: shapes, far and thin first.
                for roads in &tilted {
                    let mut shape = gpui_kit::PathBuilder::stroke(roads.width);
                    // Each run's ends rounded off: a line ends square, so where two roads meet
                    // at an angle (a junction, a bend between two pieces) a notch of background
                    // would show, plainly once roads are wide.
                    let mut ends = gpui_kit::PathBuilder::fill();
                    let radius = f32::from(roads.width) / 2.0;
                    for run in &roads.runs {
                        let mut points = run.iter();
                        let Some(first) = points.next() else {
                            continue;
                        };
                        shape.move_to(*first);
                        for at in points {
                            shape.line_to(*at);
                        }
                        if radius >= ROUNDED_FROM {
                            for end in [run.first(), run.last()].into_iter().flatten() {
                                ends.add_polygon(&disc(*end, radius), true);
                            }
                        }
                    }
                    if let Ok(shape) = shape.build() {
                        window.paint_path(shape, roads.colour);
                    }
                    if radius >= ROUNDED_FROM
                        && let Ok(ends) = ends.build()
                    {
                        window.paint_path(ends, roads.colour);
                    }
                }
                for tile in paint {
                    let square = tile.square.intersect(&bounds);
                    let _ = window.paint_image(
                        square,
                        tile.placed,
                        Corners::default(),
                        tile.image,
                        0,
                        false,
                    );
                }
                // The player's garages: squares, the headquarters bigger and ringed.
                for garage in garages {
                    let is_headquarters = garage.is_headquarters;
                    window.paint_quad(quad(
                        square_around(garage.at, garage.side(), 0.0),
                        px(1.0),
                        garage_colors.0,
                        px(if is_headquarters { 2.0 } else { 1.0 }),
                        if is_headquarters {
                            garage_colors.2
                        } else {
                            garage_colors.1
                        },
                        BorderStyle::Solid,
                    ));
                }
                if let Some(middle) = truck_at {
                    let radius = px(MARKER);
                    window.paint_quad(quad(
                        square_around(middle, radius * 2.0, 0.0),
                        radius,
                        marker.0,
                        px(2.0),
                        marker.1,
                        BorderStyle::Solid,
                    ));
                }
                // Where the running game's truck has been: a line behind it.
                for run in &trail_runs {
                    let mut points = run.iter();
                    let Some(first) = points.next() else {
                        continue;
                    };
                    let mut line = gpui_kit::PathBuilder::stroke(px(trail_width));
                    line.move_to(*first);
                    for at in points {
                        line.line_to(*at);
                    }
                    if let Ok(line) = line.build() {
                        window.paint_path(line, live_marker.0.opacity(0.7));
                    }
                }
                // The job's destination: a flag on a pole, standing on the city.
                if let Some(foot) = destination_at {
                    let pole = Bounds::new(
                        point(foot.x - px(1.0), foot.y - px(FLAG_POLE)),
                        size(px(2.0), px(FLAG_POLE)),
                    );
                    let flag = Bounds::new(
                        point(foot.x + px(1.0), foot.y - px(FLAG_POLE)),
                        size(px(FLAG_WIDTH), px(FLAG_HEIGHT)),
                    );
                    for (shape, corner) in [(pole, 0.0), (flag, 1.5)] {
                        window.paint_quad(quad(
                            shape,
                            px(corner),
                            garage_colors.0,
                            px(0.0),
                            garage_colors.0,
                            BorderStyle::Solid,
                        ));
                    }
                    window.paint_quad(quad(
                        square_around(foot, px(6.0), 0.0),
                        px(3.0),
                        garage_colors.0,
                        px(0.0),
                        garage_colors.0,
                        BorderStyle::Solid,
                    ));
                }
                // The running game's truck: an arrowhead pointing the way it drives, on a soft
                // disc, as the game's own map shows the player.
                if let Some((middle, (ahead_x, ahead_y))) = live_at {
                    let halo = px(LIVE_HALO);
                    window.paint_quad(quad(
                        square_around(middle, halo * 2.0, 0.0),
                        halo,
                        live_marker.2,
                        px(0.0),
                        live_marker.2,
                        BorderStyle::Solid,
                    ));
                    // The arrow is drawn pointing up, then turned: `ahead` is the way the truck
                    // points on screen, `right` a quarter turn clockwise from it.
                    let (right_x, right_y) = (-ahead_y, ahead_x);
                    let turned = |x: f32, y: f32| {
                        point(
                            middle.x + px(x * right_x - y * ahead_x),
                            middle.y + px(x * right_y - y * ahead_y),
                        )
                    };
                    // Tip, right wing, the notch at the back, left wing.
                    let outline = [
                        turned(0.0, -LIVE_ARROW),
                        turned(LIVE_ARROW * 0.72, LIVE_ARROW * 0.8),
                        turned(0.0, LIVE_ARROW * 0.38),
                        turned(-LIVE_ARROW * 0.72, LIVE_ARROW * 0.8),
                    ];
                    let shape = |mut path: gpui_kit::PathBuilder| {
                        path.move_to(outline[0]);
                        for corner in &outline[1..] {
                            path.line_to(*corner);
                        }
                        path.close();
                        path.build()
                    };
                    if let Ok(arrow) = shape(gpui_kit::PathBuilder::fill()) {
                        window.paint_path(arrow, live_marker.0);
                    }
                    // An edge in the page's colour, so it stands out on roads of any colour.
                    if let Ok(edge) = shape(gpui_kit::PathBuilder::stroke(px(1.5))) {
                        window.paint_path(edge, live_marker.1);
                    }
                }
            },
        )
        .size_full();

        let is_bare = self.is_bare;
        v_flex()
            .size_full()
            .when(!is_bare, |this| this.gap_3().child(legend))
            .child(
                div()
                    .id("map-view")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .when(!is_bare, |this| {
                        this.rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                    })
                    // A pointer over what a click opens; elsewhere, the map is dragged.
                    .map(|this| {
                        if self.hovered.is_some() {
                            this.cursor_pointer()
                        } else {
                            this.cursor_grab()
                        }
                    })
                    .on_hover(cx.listener(|this, is_hovered: &bool, _, cx| {
                        if !*is_hovered {
                            this.pointer = None;
                            if this.hovered.take().is_some() {
                                cx.notify();
                            }
                        }
                    }))
                    .on_scroll(
                        cx.listener(|this, event: &gpui_kit::ScrollEvent, window, cx| {
                            this.pointer = Some(event.position);
                            let delta = f32::from(event.delta.pixel_delta(window.line_height()).y);
                            // One wheel notch zooms by about a third.
                            this.zoom((-delta / 70.0).exp(), Some(event.position), cx);
                            cx.stop_propagation();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui_kit::MouseDownEvent, _, _| {
                            if let Some(view) = this.view {
                                this.drag = Some((event.position, view));
                            }
                        }),
                    )
                    .on_mouse_move(
                        cx.listener(|this, event: &gpui_kit::MouseMoveEvent, _, cx| {
                            this.pointer = Some(event.position);
                            let Some((from, start)) = this.drag else {
                                // Not dragging: drawn again only when what's under the pointer
                                // changes.
                                if this.target_at(event.position) != this.hovered {
                                    cx.notify();
                                }
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                this.drag = None;
                                return;
                            }
                            let moved = event.position - from;
                            // The player takes the map: it stops following the truck.
                            this.follows_live = false;
                            this.view = Some(View {
                                x: start.x - f32::from(moved.x) * start.metres_per_pixel,
                                z: start.z - f32::from(moved.y) * start.metres_per_pixel,
                                ..start
                            });
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui_kit::MouseUpEvent, window, cx| {
                            let Some((from, _)) = this.drag.take() else {
                                return;
                            };
                            // What's under the pointer counts again now the drag is over.
                            cx.notify();
                            // Let go about where it was pressed: a click, not a drag.
                            let moved = event.position - from;
                            let is_click = f32::from(moved.x).abs() <= CLICK_SLOP
                                && f32::from(moved.y).abs() <= CLICK_SLOP;
                            if is_click && let Some(target) = this.target_at(event.position) {
                                this.open(target, window, cx);
                            }
                        }),
                    )
                    .child(map)
                    // Viewpoints (an eye) and photo trophies (a camera): filled once visited or
                    // captured, hollow before (so it doesn't rest on colour alone).
                    .children(gallery_markers.into_iter().map(|marker| {
                        let offset = self.area.get().map(|area| area.origin).unwrap_or_default();
                        let side = marker.side();
                        let is_hovered = self.hovered.as_ref()
                            == Some(&Target::Gallery(marker.kind, marker.id.clone()));
                        // Zoomed in, the game's own icon, as its map shows it (ringed when hovered).
                        let game_icon = marker
                            .has_icon
                            .then(|| game_data::map_icon(cx, marker.game_icon_name()))
                            .flatten();
                        if let Some(icon) = game_icon {
                            // A ring two pixels out, there always (clear unless hovered) so the
                            // icon doesn't move when it shows.
                            let ring = px(2.0);
                            return div()
                                .absolute()
                                .left(marker.at.x - offset.x - side / 2.0 - ring)
                                .top(marker.at.y - offset.y - side / 2.0 - ring)
                                .size(side + ring * 2.0)
                                .border_2()
                                .rounded(px(4.0))
                                .border_color(if is_hovered {
                                    theme.primary
                                } else {
                                    gpui_kit::transparent_black()
                                })
                                .child(
                                    crate::ui::GameIconView::new(icon)
                                        .size(f32::from(side) / f32::from(window.rem_size())),
                                )
                                .into_any_element();
                        }
                        // Dots (zoomed out, or without the game's icons) in the game's colour for
                        // the kind: the viewpoint's purple, the captured photo trophy's orange.
                        let kind_colour = match marker.kind {
                            GalleryKind::Viewpoint => game_colour(cx, "viewpoint", gamedata::RED),
                            GalleryKind::Landmark => {
                                game_colour(cx, "photo_sight_captured", gamedata::GREEN)
                            }
                        }
                        .unwrap_or(theme.foreground);
                        let (fill, ink) = if marker.is_done {
                            (kind_colour, theme.background)
                        } else {
                            (theme.background, theme.muted_foreground)
                        };
                        let icon = match marker.kind {
                            GalleryKind::Viewpoint => gpui_kit::assets::IconName::Eye,
                            GalleryKind::Landmark => gpui_kit::assets::IconName::Camera,
                        };
                        div()
                            .absolute()
                            .left(marker.at.x - offset.x - side / 2.0)
                            .top(marker.at.y - offset.y - side / 2.0)
                            .size(side)
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(fill)
                            .border_1()
                            .when(!marker.is_done, |this| this.border_2())
                            .border_color(if is_hovered {
                                theme.primary
                            } else if marker.is_done {
                                theme.background
                            } else {
                                kind_colour
                            })
                            .when(marker.has_icon, |this| {
                                this.child(
                                    gpui_kit::component::Icon::new(icon)
                                        .size(px(GALLERY_MARKER - 6.0))
                                        .text_color(ink),
                                )
                            })
                            .into_any_element()
                    }))
                    // Cities' names over the map: the ones visited in full colour.
                    .children(names.into_iter().map(|name| {
                        let offset = self.area.get().map(|area| area.origin).unwrap_or_default();
                        let is_hovered = hovered_city.as_ref() == Some(&name.token);
                        div()
                            .absolute()
                            .left(name.room.origin.x - offset.x)
                            .top(name.room.origin.y - offset.y)
                            .px_1()
                            .rounded(theme.radius)
                            .bg(theme.background.opacity(0.7))
                            .text_xs()
                            .whitespace_nowrap()
                            .text_color(if name.is_visited || is_hovered {
                                theme.foreground
                            } else {
                                theme.muted_foreground
                            })
                            // The city found: in the accent colour, so it's seen at once (and not by
                            // colour alone: it's the one always named, in the middle).
                            .when(name.is_found, |this| {
                                this.bg(theme.primary).text_color(theme.primary_foreground)
                            })
                            // Hovered, it reads as a link: a click opens the city.
                            .when(is_hovered, |this| this.underline())
                            .child(name.name)
                    }))
                    .children(hover_label.map(|(top_right, height, label)| {
                        let offset = self.area.get().map(|area| area.origin).unwrap_or_default();
                        div()
                            .absolute()
                            .left(top_right.x - offset.x + px(2.0))
                            .top(top_right.y - offset.y + height / 2.0 - px(NAME_HEIGHT / 2.0))
                            .px_1()
                            .rounded(theme.radius)
                            .bg(theme.background.opacity(0.85))
                            .text_xs()
                            .whitespace_nowrap()
                            .text_color(theme.foreground)
                            .child(label)
                    }))
                    .children(message.map(|message| {
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(message)
                    })),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roads() -> Arc<Vec<gamedata::MapRoad>> {
        Arc::new(vec![
            gamedata::MapRoad {
                id: 1,
                x: 0.0,
                z: 0.0,
            },
            gamedata::MapRoad {
                id: 2,
                x: 25_600.0,
                z: 12_800.0,
            },
        ])
    }

    /// A map area of 800 by 600 pixels at the screen's corner.
    fn area() -> Bounds<Pixels> {
        Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0)))
    }

    #[test]
    fn the_tilted_map_puts_the_truck_low_and_the_road_ahead_up_the_screen() {
        // Heading north (0), 2 m a pixel.
        let truck = Pose {
            x: 1000.0,
            z: 5000.0,
            heading: 0.0,
        };
        let camera = Camera::new(truck, 2.0, area(), 1.0, 1.0, TILT_TRUCK_AT);
        let at_truck = camera
            .project(1000.0, 5000.0)
            .expect("the truck is in view");
        assert_eq!(at_truck, point(px(400.0), px(600.0 * TILT_TRUCK_AT)));
        // At the truck, a pixel is 2 m across, as the zoom says.
        let beside = camera.project(1010.0, 5000.0).expect("in view");
        assert!((f32::from(beside.x - at_truck.x) - 5.0).abs() < 0.01);
        // North of it is ahead: up the screen, and smaller the farther it is.
        let near = camera.project(1000.0, 4900.0).expect("in view");
        let far = camera.project(1000.0, 4800.0).expect("in view");
        assert!(near.y < at_truck.y && far.y < near.y);
        assert!(at_truck.y - near.y > near.y - far.y);
        // East is to the right.
        assert!(beside.x > at_truck.x);
        // Far behind it is behind the camera, and far ahead is past where roads fade: neither is
        // drawn.
        assert_eq!(camera.project(1000.0, 5000.0 + camera.distance * 2.0), None);
        let far_ahead = camera.distance * TILT_FARTHEST_AHEAD * 1.1;
        assert_eq!(camera.project(1000.0, 5000.0 - far_ahead), None);
        // Turned west (a quarter turn counterclockwise), west is ahead.
        let west = Camera::new(
            Pose {
                heading: 0.25,
                ..truck
            },
            2.0,
            area(),
            1.0,
            1.0,
            TILT_TRUCK_AT,
        );
        let ahead = west.project(900.0, 5000.0).expect("in view");
        assert!((f32::from(ahead.x) - 400.0).abs() < 0.01 && ahead.y < at_truck.y);
        // What it can show lies around the truck, reaching farther ahead than behind.
        let (west_edge, north_edge, east_edge, south_edge) = camera.extent(area());
        assert!(west_edge < 1000.0 && east_edge > 1000.0);
        assert!(5000.0 - north_edge > south_edge - 5000.0);
    }

    #[test]
    fn the_tilted_map_starts_out_exactly_as_the_flat_map() {
        // Not tilted at all, the camera draws every point where the flat map does, so the map
        // doesn't jump as it starts to tilt or once it's flat again.
        let pose = Pose {
            x: 1000.0,
            z: 5000.0,
            heading: 0.3,
        };
        let camera = Camera::new(pose, 4.0, area(), 0.0, 0.0, TILT_TRUCK_AT);
        let view = View {
            x: 1000.0,
            z: 5000.0,
            metres_per_pixel: 4.0,
        };
        for (x, z) in [(1000.0, 5000.0), (1400.0, 4800.0), (600.0, 5900.0)] {
            let tilted = camera.project(x, z).expect("in view");
            let flat = to_screen(view, area(), x, z);
            assert!(
                (f32::from(tilted.x - flat.x)).abs() < 0.01,
                "{tilted:?} {flat:?}"
            );
            assert!(
                (f32::from(tilted.y - flat.y)).abs() < 0.01,
                "{tilted:?} {flat:?}"
            );
        }
    }

    #[test]
    fn puts_the_truck_in_the_middle_when_asked() {
        let centred = Camera::new(
            Pose {
                x: 0.0,
                z: 0.0,
                heading: 0.2,
            },
            1.0,
            area(),
            1.0,
            1.0,
            0.5,
        );
        assert_eq!(centred.project(0.0, 0.0), Some(point(px(400.0), px(300.0))));
    }

    #[test]
    fn turns_with_the_vehicle_without_tilting() {
        // Flat, turned to the west (a quarter turn counterclockwise): west is up, a pixel is as
        // many metres as the zoom says, and the vehicle is low on the map.
        let pose = Pose {
            x: 0.0,
            z: 0.0,
            heading: 0.25,
        };
        let camera = Camera::new(pose, 2.0, area(), 0.0, 1.0, TILT_TRUCK_AT);
        let at = camera.project(0.0, 0.0).expect("in view");
        assert_eq!(at, point(px(400.0), px(600.0 * TILT_TRUCK_AT)));
        let west = camera.project(-20.0, 0.0).expect("in view");
        assert!((f32::from(west.x - at.x)).abs() < 0.01);
        assert!((f32::from(at.y - west.y) - 10.0).abs() < 0.01);
        // Neither tilted nor turned, it's in the middle whatever's asked.
        let flat = Camera::new(pose, 2.0, area(), 0.0, 0.0, TILT_TRUCK_AT);
        assert_eq!(flat.project(0.0, 0.0), Some(point(px(400.0), px(300.0))));
    }

    #[test]
    fn cuts_runs_to_a_rectangle() {
        let p = |x: f32, y: f32| point(px(x), px(y));
        let bounds = Bounds::new(p(0.0, 0.0), size(px(100.0), px(100.0)));
        // In, out and back in: two runs, each cut where it crosses the edge.
        let runs = clip_runs(
            vec![vec![
                p(50.0, 50.0),
                p(50.0, 150.0),
                p(80.0, 150.0),
                p(80.0, 50.0),
            ]],
            bounds,
        );
        assert_eq!(
            runs,
            vec![
                vec![p(50.0, 50.0), p(50.0, 100.0)],
                vec![p(80.0, 100.0), p(80.0, 50.0)],
            ]
        );
        // Wholly inside: as it was; wholly outside: nothing.
        let inside = vec![p(10.0, 10.0), p(20.0, 20.0), p(30.0, 10.0)];
        assert_eq!(clip_runs(vec![inside.clone()], bounds), vec![inside]);
        assert!(clip_runs(vec![vec![p(200.0, 0.0), p(300.0, 50.0)]], bounds).is_empty());
        // Crossing it from far outside: just the part inside.
        assert_eq!(
            clip_runs(vec![vec![p(50.0, -4000.0), p(50.0, 4000.0)]], bounds),
            vec![vec![p(50.0, 0.0), p(50.0, 100.0)]]
        );
    }

    #[test]
    fn the_truck_glides_the_short_way_round() {
        let started = std::time::Instant::now();
        let glide = Glide {
            from: Pose {
                x: 0.0,
                z: 0.0,
                heading: 0.95,
            },
            to: Pose {
                x: 10.0,
                z: 20.0,
                heading: 0.05,
            },
            started,
            lasts: std::time::Duration::from_millis(100),
        };
        let halfway = glide.at(started + glide.lasts / 2);
        assert!((halfway.x - 5.0).abs() < 0.01 && (halfway.z - 10.0).abs() < 0.01);
        // From 0.95 to 0.05 goes through north (0), not round through south.
        assert!(halfway.heading < 0.01 || halfway.heading > 0.99);
        assert!(!glide.is_done(started + glide.lasts / 2));
        assert!(glide.is_done(started + glide.lasts));
        assert_eq!(glide.at(started + glide.lasts * 3), glide.to);
    }

    #[test]
    fn draws_the_tilted_map_s_roads_nearer_ones_wider() {
        // A straight road running north from the truck, 3 km long.
        let lines = Arc::new(vec![gamedata::MapLine {
            id: 1,
            from: [0.0, 0.0],
            from_direction: [0.0, 0.0],
            to: [0.0, -3000.0],
            to_direction: [0.0, 0.0],
        }]);
        let index = Index::new(roads(), lines).expect("an index");
        let camera = Camera::new(
            Pose {
                x: 0.0,
                z: 0.0,
                heading: 0.0,
            },
            2.0,
            area(),
            1.0,
            1.0,
            TILT_TRUCK_AT,
        );
        let colour = Hsla::white();
        let background = Hsla::black();
        let drawn = tilted_roads(
            &index,
            &HashSet::new(),
            &camera,
            area(),
            (Some(colour), None),
            background,
            2.0,
        );
        // In several bands of width, the widest nearest: drawn last, on top.
        assert!(drawn.len() > 2);
        assert!(drawn.first().map(|roads| roads.width) < drawn.last().map(|roads| roads.width));
        assert!(drawn.iter().all(|roads| !roads.runs.is_empty()));
        // Roads not shown aren't drawn.
        let none = tilted_roads(
            &index,
            &HashSet::new(),
            &camera,
            area(),
            (None, None),
            background,
            2.0,
        );
        assert!(none.is_empty());
    }

    #[test]
    fn reads_a_placements_ground_position() {
        assert_eq!(
            placement_xz("(&45a2ec70, &41db0d04, -200) (1; 0, 0, 0)"),
            Some((f32::from_bits(0x45a2ec70), -200.0))
        );
        assert_eq!(placement_xz("nothing"), None);
    }

    #[test]
    fn one_tile_holds_the_whole_map_at_level_zero() {
        let index = Index::new(roads(), Arc::new(Vec::new())).expect("an index");
        // 25,600 m wide over 256 pixels: 100 m a pixel.
        assert_eq!(index.metres_per_pixel(0), 100.0);
        assert_eq!(index.tile_metres(1), 12_800.0);
        // A view 50 m a pixel needs level 1's tiles; 30 m, level 2's.
        let view = |metres_per_pixel| View {
            x: 0.0,
            z: 0.0,
            metres_per_pixel,
        };
        assert_eq!(index.level_for(view(50.0)), 1);
        assert_eq!(index.level_for(view(30.0)), 2);
        assert_eq!(index.roads_in(-10.0, -10.0, 10.0, 10.0).len(), 1);
    }

    #[test]
    fn draws_a_tile_with_its_roads_and_skips_an_empty_one() {
        let index = Index::new(roads(), Arc::new(Vec::new())).expect("an index");
        let palette = Palette {
            road: Some([1, 1, 1, 255]),
            driven: Some([2, 2, 2, 255]),
        };
        let driven: HashSet<u64> = [2].into_iter().collect();
        let whole = TileKey {
            level: 0,
            x: 0,
            y: 0,
        };
        let picture = draw_tile(&index, &driven, whole, palette, 2.0, false).expect("a picture");
        let drawn = picture.size(0);
        // At a scale of 2, twice a tile's side.
        assert_eq!((drawn.width.0, drawn.height.0), (512, 512));
        // Level 3: the tile at (3, 3) holds neither road.
        let empty = TileKey {
            level: 3,
            x: 3,
            y: 3,
        };
        assert!(draw_tile(&index, &driven, empty, palette, 1.0, false).is_none());
    }

    #[test]
    fn a_road_s_line_is_drawn_along_its_length_and_its_dot_is_not() {
        // The first road runs east from the map's corner to the middle of its north edge.
        let lines = Arc::new(vec![gamedata::MapLine {
            id: 1,
            from: [0.0, 0.0],
            from_direction: [0.0, 0.0],
            to: [12_800.0, 0.0],
            to_direction: [0.0, 0.0],
        }]);
        let index = Index::new(roads(), lines).expect("an index");
        let palette = Palette {
            road: Some([1, 1, 1, 255]),
            driven: Some([2, 2, 2, 255]),
        };
        let whole = TileKey {
            level: 0,
            x: 0,
            y: 0,
        };
        let picture =
            draw_tile(&index, &HashSet::new(), whole, palette, 1.0, false).expect("a picture");
        let pixels = picture.as_bytes(0).expect("the picture's pixels");
        let is_drawn = |x: usize, y: usize| pixels[(y * 256 + x) * 4 + 3] == 255;
        // 100 m a pixel: the line covers the top row's first 128 pixels, and no more.
        assert!(is_drawn(0, 0) && is_drawn(64, 0) && is_drawn(127, 0));
        assert!(!is_drawn(200, 0) && !is_drawn(64, 3));

        // As dots: the road is a dot at its place again, and its line isn't drawn.
        let picture =
            draw_tile(&index, &HashSet::new(), whole, palette, 1.0, true).expect("a picture");
        let pixels = picture.as_bytes(0).expect("the picture's pixels");
        let is_drawn = |x: usize, y: usize| pixels[(y * 256 + x) * 4 + 3] == 255;
        assert!(is_drawn(0, 0) && !is_drawn(64, 0));
    }

    #[test]
    fn places_tiles_where_the_view_puts_them() {
        let index = Index::new(roads(), Arc::new(Vec::new())).expect("an index");
        let area = Bounds::new(point(px(0.0), px(0.0)), size(px(256.0), px(256.0)));
        let whole = TileKey {
            level: 0,
            x: 0,
            y: 0,
        };
        // The view at the tile's middle, at its own scale: the tile fills the area.
        let view = View {
            x: 12_800.0,
            z: 12_800.0,
            metres_per_pixel: 100.0,
        };
        assert_eq!(tile_bounds(&index, whole, view, area), area);
        assert_eq!(visible_tiles(&index, view, area, 0), [whole]);
    }
}
