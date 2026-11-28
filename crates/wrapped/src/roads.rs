//! The roads a career has driven, made ready to draw small: the game's map lines snapped to a
//! coarse grid, the roads not driven yet as dots, and the career's deliveries as trips along the
//! driven roads.
//!
//! A save doesn't record the way a delivery went, only where it started and ended. A trip is the
//! shortest way between the two along roads the save says were driven: a fair guess, not a
//! record. Driven roads come in pieces (a ferry leaves a gap, and so do junctions the map's
//! lines don't cover), so the pieces are joined by their nearest points with links that cost
//! more than a road and are never drawn.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use gamedata::MapLine;

/// The grid's cell, in the game's metres. A whole map is under 250 km across, so a picture
/// 1,000 pixels wide shows about this much per pixel.
const CELL_METRES: f32 = 200.0;
/// A line shorter than this has no length to speak of, and isn't kept. (Short real pieces are
/// kept: they join the roads on either side of them.)
const SHORTEST_LINE_METRES: f32 = 1.0;
/// Roads not driven are kept as one dot per this many cells.
const DOT_CELLS: i32 = 2;
/// How much dearer than a road a link between two unconnected pieces is, and what it costs at
/// least: enough that a trip only leaves the roads where it has to.
const GAP_COST: f32 = 4.0;
const GAP_FLAT_COST: f32 = 20.0;
/// How far from a city's middle its nearest driven road may be (in cells) for a trip to start
/// or end there.
const CITY_REACH: f32 = 40.0;
/// A trip shorter than this many pieces isn't worth drawing.
const SHORTEST_TRIP: usize = 4;

/// A point on the grid: cells east and south of the map's north-west corner.
pub type Point = [i32; 2];

/// One step of a trip: a driven piece, and whether it's travelled from its first end to its
/// second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub piece: u32,
    pub is_forward: bool,
}

/// A career's roads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Roads {
    /// The map's size, in cells.
    pub width: i32,
    pub height: i32,
    /// Where the grid's corner is, in the game's metres (east, south).
    origin: [f32; 2],
    /// Every driven piece of road, each once: from one point to another.
    pub driven: Vec<[Point; 2]>,
    /// The roads not driven, as dots.
    pub undriven: Vec<Point>,
    /// The deliveries that could be routed, oldest first.
    pub trips: Vec<Vec<Step>>,
}

impl Roads {
    /// Snaps the map's lines to the grid, the driven ones (by the save's `discovered_items`)
    /// apart from the rest.
    pub fn new(lines: &[MapLine], driven_ids: &HashSet<u64>) -> Roads {
        // The map's lines include some of no length, a few of them far outside the map (a
        // junction whose ends weren't found): they'd stretch the map's edges and show nothing.
        let lines: Vec<&MapLine> = lines
            .iter()
            .filter(|line| {
                (line.from[0] - line.to[0]).hypot(line.from[1] - line.to[1]) >= SHORTEST_LINE_METRES
            })
            .collect();
        if lines.is_empty() {
            return Roads::default();
        }
        let mut west = f32::MAX;
        let mut north = f32::MAX;
        let mut east = f32::MIN;
        let mut south = f32::MIN;
        for line in &lines {
            for end in [line.from, line.to] {
                west = west.min(end[0]);
                east = east.max(end[0]);
                north = north.min(end[1]);
                south = south.max(end[1]);
            }
        }
        let cell = |metres: [f32; 2]| -> Point {
            [
                ((metres[0] - west) / CELL_METRES).round() as i32,
                ((metres[1] - north) / CELL_METRES).round() as i32,
            ]
        };

        let mut driven: Vec<[Point; 2]> = Vec::new();
        let mut seen: HashSet<[Point; 2]> = HashSet::new();
        let mut driven_dots: HashSet<Point> = HashSet::new();
        for line in lines.iter().filter(|line| driven_ids.contains(&line.id)) {
            let piece = [cell(line.from), cell(line.to)];
            driven_dots.insert(dot_of(piece[0]));
            driven_dots.insert(dot_of(piece[1]));
            // Two lines can land on the same cells (lanes of one carriageway): once is enough.
            if piece[0] != piece[1] && seen.insert(piece) {
                driven.push(piece);
            }
        }
        let mut undriven: HashSet<Point> = HashSet::new();
        for line in lines.iter().filter(|line| !driven_ids.contains(&line.id)) {
            for end in [line.from, line.to] {
                let dot = dot_of(cell(end));
                if !driven_dots.contains(&dot) {
                    undriven.insert(dot);
                }
            }
        }
        let mut undriven: Vec<Point> = undriven
            .into_iter()
            .map(|dot| [dot[0] * DOT_CELLS, dot[1] * DOT_CELLS])
            .collect();
        // A set has no order of its own; sorted, the same save always gives the same picture.
        undriven.sort_unstable();

        Roads {
            width: ((east - west) / CELL_METRES).ceil() as i32,
            height: ((south - north) / CELL_METRES).ceil() as i32,
            origin: [west, north],
            driven,
            undriven,
            trips: Vec::new(),
        }
    }

    /// Where a place in the game's metres (east, south) is on the grid.
    pub fn point(&self, metres: [f32; 2]) -> [f32; 2] {
        [
            (metres[0] - self.origin[0]) / CELL_METRES,
            (metres[1] - self.origin[1]) / CELL_METRES,
        ]
    }

    /// Routes each journey (from one place to another, in the game's metres, oldest first) along
    /// the driven roads, and keeps the ones that could be: see the module's notes.
    pub fn route_trips(&mut self, journeys: &[([f32; 2], [f32; 2])]) {
        let graph = Graph::new(&self.driven);
        // Many deliveries share a city: look each one's nearest road up once.
        let mut nearest: HashMap<[i32; 2], Option<usize>> = HashMap::new();
        let mut node_near = |graph: &Graph, metres: [f32; 2]| -> Option<usize> {
            let at = self.point(metres);
            let key = [at[0].round() as i32, at[1].round() as i32];
            *nearest.entry(key).or_insert_with(|| graph.nearest(at))
        };
        let mut trips = Vec::new();
        for (from, to) in journeys {
            let (Some(start), Some(end)) = (node_near(&graph, *from), node_near(&graph, *to))
            else {
                continue;
            };
            if start == end {
                continue;
            }
            if let Some(trip) = graph.route(start, end)
                && trip.len() >= SHORTEST_TRIP
            {
                trips.push(trip);
            }
        }
        self.trips = trips;
    }

    /// The end of a piece a step arrives at.
    pub fn arrival(&self, step: Step) -> Point {
        let piece = self.driven[step.piece as usize];
        if step.is_forward { piece[1] } else { piece[0] }
    }
}

fn dot_of(point: Point) -> Point {
    [
        (point[0] as f32 / DOT_CELLS as f32).round() as i32,
        (point[1] as f32 / DOT_CELLS as f32).round() as i32,
    ]
}

/// A way out of a node: to another node, at a cost, along a piece (or a gap link, which has
/// none).
#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    cost: f32,
    step: Option<Step>,
}

/// The driven pieces as a graph: a node where pieces end, an edge along each piece.
struct Graph {
    points: Vec<Point>,
    edges: Vec<Vec<Edge>>,
}

impl Graph {
    fn new(pieces: &[[Point; 2]]) -> Graph {
        let mut ids: HashMap<Point, usize> = HashMap::new();
        let mut points: Vec<Point> = Vec::new();
        let mut node = |point: Point| -> usize {
            *ids.entry(point).or_insert_with(|| {
                points.push(point);
                points.len() - 1
            })
        };
        let ends: Vec<[usize; 2]> = pieces
            .iter()
            .map(|piece| [node(piece[0]), node(piece[1])])
            .collect();
        let mut graph = Graph {
            edges: vec![Vec::new(); points.len()],
            points,
        };
        // Which group of connected nodes each node is in (a union-find: `group[n]` leads, in
        // steps, to the group's own node).
        let mut group: Vec<usize> = (0..graph.points.len()).collect();
        for (index, [a, b]) in ends.iter().enumerate() {
            let cost = distance(graph.points[*a], graph.points[*b]);
            let piece = index as u32;
            graph.link(
                *a,
                *b,
                cost,
                Some(Step {
                    piece,
                    is_forward: true,
                }),
            );
            let (a, b) = (find(&mut group, *a), find(&mut group, *b));
            group[a] = b;
        }
        graph.join_groups(&mut group);
        graph
    }

    fn link(&mut self, a: usize, b: usize, cost: f32, step: Option<Step>) {
        self.edges[a].push(Edge { to: b, cost, step });
        let back = step.map(|step| Step {
            piece: step.piece,
            is_forward: !step.is_forward,
        });
        self.edges[b].push(Edge {
            to: a,
            cost,
            step: back,
        });
    }

    /// Joins the unconnected groups: each to its nearest other group, by their two nearest
    /// nodes, again and again until one group is left. Every round at least halves the number
    /// of groups, so a few rounds do it. Each round compares every node with every other,
    /// which a map's few ten thousand nodes allow.
    fn join_groups(&mut self, group: &mut [usize]) {
        // More rounds than any map needs (2^16 groups): a stop for the unexpected.
        for _ in 0..16 {
            let leaders: Vec<usize> = (0..group.len()).map(|node| find(group, node)).collect();
            let mut nearest: HashMap<usize, (f32, usize, usize)> = HashMap::new();
            for a in 0..self.points.len() {
                let mut best: Option<(f32, usize)> = None;
                for b in 0..self.points.len() {
                    if leaders[a] == leaders[b] {
                        continue;
                    }
                    let apart = distance(self.points[a], self.points[b]);
                    if best.is_none_or(|(least, _)| apart < least) {
                        best = Some((apart, b));
                    }
                }
                let Some((apart, b)) = best else {
                    // No node is in another group: all joined.
                    return;
                };
                let entry = nearest.entry(leaders[a]).or_insert((apart, a, b));
                if apart < entry.0 {
                    *entry = (apart, a, b);
                }
            }
            // In the nodes' order, so the same roads always join the same way.
            let mut links: Vec<(f32, usize, usize)> = nearest.into_values().collect();
            links.sort_by_key(|link| (link.1, link.2));
            for (apart, a, b) in links {
                let (leader_a, leader_b) = (find(group, a), find(group, b));
                if leader_a != leader_b {
                    group[leader_a] = leader_b;
                    self.link(a, b, apart * GAP_COST + GAP_FLAT_COST, None);
                }
            }
        }
    }

    /// The node nearest a place, if one is within a city's reach.
    fn nearest(&self, at: [f32; 2]) -> Option<usize> {
        let apart = |point: &Point| (point[0] as f32 - at[0]).hypot(point[1] as f32 - at[1]);
        let (node, point) = self
            .points
            .iter()
            .enumerate()
            .min_by(|a, b| apart(a.1).total_cmp(&apart(b.1)))?;
        (apart(point) <= CITY_REACH).then_some(node)
    }

    /// The cheapest way from one node to another (Dijkstra's algorithm), as the pieces
    /// travelled. Gap links are crossed but leave no step.
    fn route(&self, start: usize, end: usize) -> Option<Vec<Step>> {
        let mut cost = vec![f32::INFINITY; self.points.len()];
        let mut came_by: Vec<Option<(usize, Option<Step>)>> = vec![None; self.points.len()];
        // The heap wants a total order, which floats don't have: costs go in as thousandths.
        let mut queue: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
        cost[start] = 0.0;
        queue.push(Reverse((0, start)));
        while let Some(Reverse((queued, node))) = queue.pop() {
            if node == end {
                break;
            }
            if queued > (cost[node] * 1000.0) as u64 {
                // An older, dearer way to this node.
                continue;
            }
            for edge in &self.edges[node] {
                let next = cost[node] + edge.cost;
                if next < cost[edge.to] {
                    cost[edge.to] = next;
                    came_by[edge.to] = Some((node, edge.step));
                    queue.push(Reverse(((next * 1000.0) as u64, edge.to)));
                }
            }
        }
        let mut steps = Vec::new();
        let mut node = end;
        while node != start {
            let (before, step) = came_by[node]?;
            if let Some(step) = step {
                steps.push(step);
            }
            node = before;
        }
        steps.reverse();
        Some(steps)
    }
}

fn distance(a: Point, b: Point) -> f32 {
    ((a[0] - b[0]) as f32).hypot((a[1] - b[1]) as f32)
}

/// The group a node is in, shortening the way there as it goes.
fn find(group: &mut [usize], mut node: usize) -> usize {
    while group[node] != node {
        group[node] = group[group[node]];
        node = group[node];
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: u64, from: [f32; 2], to: [f32; 2]) -> MapLine {
        MapLine {
            id,
            from,
            from_direction: [0.0, 0.0],
            to,
            to_direction: [0.0, 0.0],
        }
    }

    /// An invented map: a road east in five pieces, a second road past a gap (a ferry), and a
    /// road nobody drove.
    fn map() -> (Vec<MapLine>, HashSet<u64>) {
        let mut lines = Vec::new();
        for index in 0..5u64 {
            let x = index as f32 * 1000.0;
            lines.push(line(index + 1, [x, 0.0], [x + 1000.0, 0.0]));
        }
        for index in 0..5u64 {
            let x = 8000.0 + index as f32 * 1000.0;
            lines.push(line(index + 11, [x, 0.0], [x + 1000.0, 0.0]));
        }
        lines.push(line(99, [0.0, 6000.0], [3000.0, 6000.0]));
        let driven = (1..=5).chain(11..=15).collect();
        (lines, driven)
    }

    #[test]
    fn keeps_driven_roads_apart_from_the_rest() {
        let (lines, driven) = map();
        let roads = Roads::new(&lines, &driven);
        assert_eq!(roads.driven.len(), 10);
        assert_eq!(roads.driven[0], [[0, 0], [5, 0]]);
        assert!(!roads.undriven.is_empty());
        assert!(roads.undriven.iter().all(|dot| dot[1] == 30));
        assert_eq!((roads.width, roads.height), (65, 30));
    }

    #[test]
    fn a_trip_follows_the_road_and_crosses_a_gap() {
        let (lines, driven) = map();
        let mut roads = Roads::new(&lines, &driven);
        roads.route_trips(&[([0.0, 0.0], [13000.0, 0.0])]);
        assert_eq!(roads.trips.len(), 1);
        let trip = &roads.trips[0];
        // All ten pieces, each forward; the gap between the two roads leaves no step.
        assert_eq!(trip.len(), 10);
        assert!(trip.iter().all(|step| step.is_forward));
        assert_eq!(roads.arrival(trip[9]), [65, 0]);
    }

    #[test]
    fn a_trip_back_runs_the_pieces_backwards() {
        let (lines, driven) = map();
        let mut roads = Roads::new(&lines, &driven);
        roads.route_trips(&[([5000.0, 0.0], [0.0, 0.0])]);
        let trip = &roads.trips[0];
        assert_eq!(trip.len(), 5);
        assert!(trip.iter().all(|step| !step.is_forward));
        assert_eq!(roads.arrival(trip[4]), [0, 0]);
    }

    #[test]
    fn a_journey_far_from_any_driven_road_is_left_out() {
        let (lines, driven) = map();
        let mut roads = Roads::new(&lines, &driven);
        roads.route_trips(&[([0.0, 0.0], [0.0, 60000.0])]);
        assert!(roads.trips.is_empty());
    }

    #[test]
    fn a_stray_line_of_no_length_doesnt_stretch_the_map() {
        let (mut lines, driven) = map();
        lines.push(line(500, [900_000.0, -900_000.0], [900_000.0, -900_000.0]));
        let roads = Roads::new(&lines, &driven);
        assert_eq!((roads.width, roads.height), (65, 30));
    }

    #[test]
    fn no_map_gives_no_roads() {
        assert_eq!(Roads::new(&[], &HashSet::new()), Roads::default());
    }
}
