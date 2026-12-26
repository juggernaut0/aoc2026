use Tile::{
    Damaged, EastWest, NorthEast, NorthSouth, NorthWest, Obstruction, SouthEast, SouthWest,
};
use aoc::{Grid, Point};
use std::collections::VecDeque;

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let grid = input.parse().unwrap();
        let mut solver = Solver::new(grid);
        let mut work_queue: VecDeque<_> = solver
            .tiles
            .points_with_item()
            .filter_map(|(p, &t)| if t == Damaged { Some(p) } else { None })
            .collect();
        solver.propagate(&mut work_queue);
        print_grid(&solver.tiles);
        score(&solver.tiles).to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let grid = input.parse().unwrap();
        let mut solver = Solver::new(grid);
        solver.solve();
        score(&solver.tiles).to_string()
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Damaged,
    Obstruction,
    EastWest,
    NorthSouth,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

const N: Point = Point(0, -1);
const E: Point = Point(1, 0);
const S: Point = Point(0, 1);
const W: Point = Point(-1, 0);

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Damaged,
            '#' => Obstruction,
            '-' | '─' => EastWest,
            '|' | '│' => NorthSouth,
            'J' | '┘' => NorthWest,
            'L' | '└' => NorthEast,
            '7' | '┐' => SouthWest,
            'F' | '┌' => SouthEast,
            _ => panic!("Invalid tile character: {value}"),
        }
    }
}

impl Tile {
    const WIRES: [Tile; 6] = [
        EastWest, NorthSouth, NorthWest, NorthEast, SouthWest, SouthEast,
    ];

    fn is_wire(self) -> bool {
        Tile::WIRES.contains(&self)
    }

    fn connections(self) -> [Point; 2] {
        match self {
            Damaged | Obstruction => panic!("No connections for damaged or obstruction tiles"),
            EastWest => [E, W],
            NorthSouth => [N, S],
            NorthWest => [N, W],
            NorthEast => [N, E],
            SouthWest => [S, W],
            SouthEast => [S, E],
        }
    }

    fn from_connections(points: [Point; 2]) -> Self {
        match points {
            [N, S] | [S, N] => NorthSouth,
            [E, W] | [W, E] => EastWest,
            [N, W] | [W, N] => NorthWest,
            [N, E] | [E, N] => NorthEast,
            [S, W] | [W, S] => SouthWest,
            [S, E] | [E, S] => SouthEast,
            _ => panic!("Invalid connection points: {points:?}"),
        }
    }

    fn base_score(self) -> u64 {
        match self {
            Damaged | Obstruction => 0,
            NorthSouth => 2,
            EastWest => 3,
            SouthEast => 5,
            SouthWest => 7,
            NorthEast => 11,
            NorthWest => 13,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Edge {
    On,
    Off,
    Unknown,
}

#[derive(Debug)]
struct Edges {
    n: Edge,
    e: Edge,
    s: Edge,
    w: Edge,
}

enum OpenEdges {
    Contradiction,
    Two([Point; 2]),
    MoreThanTwo,
}

impl Edges {
    fn of_all(edge: Edge) -> Self {
        Self {
            n: edge,
            e: edge,
            s: edge,
            w: edge,
        }
    }

    fn open_edges(&self) -> OpenEdges {
        let mut on = [Point(0, 0); 4];
        let mut open = [Point(0, 0); 4];
        let mut on_count = 0;
        let mut open_count = 0;

        for (edge, d) in [(self.n, N), (self.e, E), (self.s, S), (self.w, W)] {
            match edge {
                Edge::On => {
                    on[on_count] = d;
                    on_count += 1;
                    open[open_count] = d;
                    open_count += 1;
                }
                Edge::Unknown => {
                    open[open_count] = d;
                    open_count += 1;
                }
                Edge::Off => {}
            }
        }

        if on_count == 2 {
            OpenEdges::Two([on[0], on[1]])
        } else if open_count == 2 {
            OpenEdges::Two([open[0], open[1]])
        } else if open_count < 2 || on_count > 2 {
            OpenEdges::Contradiction
        } else {
            OpenEdges::MoreThanTwo
        }
    }

    fn dec_rank(&self) -> i32 {
        // 1 on edge and 2 or 3 unknown edges
        let mut on_count = 0;
        let mut unknown_count = 0;
        for edge in [self.n, self.e, self.s, self.w] {
            match edge {
                Edge::On => on_count += 1,
                Edge::Unknown => unknown_count += 1,
                Edge::Off => {}
            }
        }
        match (on_count, unknown_count) {
            (1, 2) => 1,
            (1, 3) => 2,
            (0, 3) => 3,
            (0, 4) => 4,
            _ => unreachable!(
                "Invalid combination of on and unknown edges: (on: {on_count}, unknown:{unknown_count})"
            ),
        }
    }
}

type SegmentChange = [(Point, Option<Point>); 2];
type Change = (Point, SegmentChange);

struct Segments {
    end: Grid<Option<Point>>,
}

impl Segments {
    fn new(tiles: &Grid<Tile>) -> Self {
        let mut end = Grid::build(tiles.width(), tiles.height(), |_| None);
        let sections = sectionize(tiles);
        for (a, b) in sections {
            end[a] = Some(b);
            end[b] = Some(a);
        }
        Self { end }
    }

    fn connect(&mut self, p: Point, tile: Tile) -> SegmentChange {
        let conns = tile.connections();
        let a = p + conns[0];
        let b = p + conns[1];
        match (self.end[a], self.end[b]) {
            // new segment
            (None, None) => {
                self.end[p] = Some(p);
                [(p, None), (p, None)]
            }
            // extending an existing segment
            (Some(ae), None) => {
                self.end[p] = Some(ae);
                let prev = self.end[ae];
                self.end[ae] = Some(p);
                [(p, None), (ae, prev)]
            }
            (None, Some(be)) => {
                self.end[p] = Some(be);
                let prev = self.end[be];
                self.end[be] = Some(p);
                [(p, None), (be, prev)]
            }
            // merging two existing segments
            (Some(ae), Some(be)) => {
                let prev_a = self.end[ae];
                let prev_b = self.end[be];
                self.end[ae] = Some(be);
                self.end[be] = Some(ae);
                [(ae, prev_a), (be, prev_b)]
            }
        }
    }

    fn disconnect(&mut self, sc: SegmentChange) {
        for (p, prev) in sc {
            self.end[p] = prev;
        }
    }

    fn is_loop(&self, p: Point, tile: Tile) -> bool {
        let conns = tile.connections();
        let a = p + conns[0];
        let b = p + conns[1];
        self.end.get(a) == Some(&Some(b))
    }
}

struct Solver {
    tiles: Grid<Tile>,
    edges: Grid<Edges>,
    trail: Vec<Change>,
    segments: Segments,
    remaining_damaged: usize,
}

impl Solver {
    fn new(tiles: Grid<Tile>) -> Self {
        let edges = Self::get_edges(&tiles);
        let segments = Segments::new(&tiles);
        let remaining_damaged = tiles
            .points_with_item()
            .filter(|(_, tile)| **tile == Damaged)
            .count();
        Self {
            tiles,
            edges,
            trail: Vec::new(),
            segments,
            remaining_damaged,
        }
    }

    fn get_edges(tiles: &Grid<Tile>) -> Grid<Edges> {
        let mut edges = Grid::build(tiles.width(), tiles.height(), |_| {
            Edges::of_all(Edge::Unknown)
        });
        for (p, &tile) in tiles.points_with_item() {
            if tile == Damaged {
                if p.1 == 0 {
                    edges[p].n = Edge::Off;
                }
                if p.0 == tiles.width() - 1 {
                    edges[p].e = Edge::Off;
                }
                if p.1 == tiles.height() - 1 {
                    edges[p].s = Edge::Off;
                }
                if p.0 == 0 {
                    edges[p].w = Edge::Off;
                }
            } else if tile == Obstruction {
                edges[p].n = Edge::Off;
                edges[p].e = Edge::Off;
                edges[p].s = Edge::Off;
                edges[p].w = Edge::Off;
                if edges.contains_point(p + N) {
                    edges[p + N].s = edges[p].n;
                }
                if edges.contains_point(p + E) {
                    edges[p + E].w = edges[p].e;
                }
                if edges.contains_point(p + S) {
                    edges[p + S].n = edges[p].s;
                }
                if edges.contains_point(p + W) {
                    edges[p + W].e = edges[p].w;
                }
            } else {
                let conns = tile.connections();
                edges[p].n = if conns.contains(&N) {
                    Edge::On
                } else {
                    Edge::Off
                };
                edges[p].e = if conns.contains(&E) {
                    Edge::On
                } else {
                    Edge::Off
                };
                edges[p].s = if conns.contains(&S) {
                    Edge::On
                } else {
                    Edge::Off
                };
                edges[p].w = if conns.contains(&W) {
                    Edge::On
                } else {
                    Edge::Off
                };

                if edges.contains_point(p + N) {
                    edges[p + N].s = edges[p].n;
                }
                if edges.contains_point(p + E) {
                    edges[p + E].w = edges[p].e;
                }
                if edges.contains_point(p + S) {
                    edges[p + S].n = edges[p].s;
                }
                if edges.contains_point(p + W) {
                    edges[p + W].e = edges[p].w;
                }
            }
        }
        edges
    }

    fn set_tile(&mut self, p: Point, tile: Tile) {
        self.tiles[p] = tile;
        let conns = tile.connections();
        self.edges[p].n = if conns.contains(&N) {
            Edge::On
        } else {
            Edge::Off
        };
        self.edges[p].e = if conns.contains(&E) {
            Edge::On
        } else {
            Edge::Off
        };
        self.edges[p].s = if conns.contains(&S) {
            Edge::On
        } else {
            Edge::Off
        };
        self.edges[p].w = if conns.contains(&W) {
            Edge::On
        } else {
            Edge::Off
        };

        if self.edges.contains_point(p + N) {
            self.edges[p + N].s = self.edges[p].n;
        }
        if self.edges.contains_point(p + E) {
            self.edges[p + E].w = self.edges[p].e;
        }
        if self.edges.contains_point(p + S) {
            self.edges[p + S].n = self.edges[p].s;
        }
        if self.edges.contains_point(p + W) {
            self.edges[p + W].e = self.edges[p].w;
        }
        let sc = self.segments.connect(p, tile);
        self.remaining_damaged -= 1;
        self.trail.push((p, sc));
    }

    fn undo(&mut self) {
        if let Some((p, sc)) = self.trail.pop() {
            self.remaining_damaged += 1;
            self.segments.disconnect(sc);
            self.tiles[p] = Damaged;
            if let Some(Damaged) = self.tiles.get(p + N) {
                self.edges[p].n = Edge::Unknown;
                self.edges[p + N].s = Edge::Unknown;
            }
            if let Some(Damaged) = self.tiles.get(p + E) {
                self.edges[p].e = Edge::Unknown;
                self.edges[p + E].w = Edge::Unknown;
            }
            if let Some(Damaged) = self.tiles.get(p + S) {
                self.edges[p].s = Edge::Unknown;
                self.edges[p + S].n = Edge::Unknown;
            }
            if let Some(Damaged) = self.tiles.get(p + W) {
                self.edges[p].w = Edge::Unknown;
                self.edges[p + W].e = Edge::Unknown;
            }
        }
    }

    fn rollback_to(&mut self, i: usize) {
        while self.trail.len() > i {
            self.undo();
        }
    }

    fn propagate(&mut self, work_queue: &mut VecDeque<Point>) -> bool {
        log::debug!("propagate start");
        while let Some(p) = work_queue.pop_front() {
            if self.tiles[p] != Damaged {
                continue;
            }
            let edges = &self.edges[p];
            let open = edges.open_edges();
            match open {
                OpenEdges::Contradiction => return false,
                OpenEdges::Two(points) => {
                    let tile = Tile::from_connections(points);
                    if self.remaining_damaged > 1 && self.segments.is_loop(p, tile) {
                        return false;
                    }
                    self.set_tile(p, tile);
                    for d in [N, E, S, W] {
                        let a = p + d;
                        if let Some(Damaged) = self.tiles.get(a) {
                            work_queue.push_back(a);
                        }
                    }
                }
                OpenEdges::MoreThanTwo => {}
            }
        }
        true
    }

    fn is_valid(&self, p: Point, tile: Tile) -> bool {
        if self.segments.is_loop(p, tile) {
            return false;
        }
        let edges = &self.edges[p];
        let conns = tile.connections();
        if conns.contains(&N) && (edges.n == Edge::Off) {
            return false;
        }
        if !conns.contains(&N) && (edges.n == Edge::On) {
            return false;
        }
        if conns.contains(&E) && (edges.e == Edge::Off) {
            return false;
        }
        if !conns.contains(&E) && (edges.e == Edge::On) {
            return false;
        }
        if conns.contains(&S) && (edges.s == Edge::Off) {
            return false;
        }
        if !conns.contains(&S) && (edges.s == Edge::On) {
            return false;
        }
        if conns.contains(&W) && (edges.w == Edge::Off) {
            return false;
        }
        if !conns.contains(&W) && (edges.w == Edge::On) {
            return false;
        }
        log::debug!("{tile:?} is valid at {p} (edges {edges:?})");
        true
    }

    fn solve(&mut self) {
        let mut dec_q: Vec<SearchState> = Vec::new();
        let mut work_queue: VecDeque<_> = self
            .tiles
            .points_with_item()
            .filter_map(|(p, &t)| if t == Damaged { Some(p) } else { None })
            .collect();
        while self.remaining_damaged > 0 {
            let i = self.trail.len();
            if self.propagate(&mut work_queue) {
                print_grid(&self.tiles);
                if self.remaining_damaged == 0 {
                    break;
                }
                // make a new decision
                let p = self
                    .tiles
                    .points_with_item()
                    .filter_map(|(p, &t)| (t == Damaged).then_some(p))
                    .min_by_key(|&p| self.edges[p].dec_rank())
                    .unwrap();
                let wire_i = Tile::WIRES
                    .iter()
                    .position(|&w| self.is_valid(p, w))
                    .expect("No valid wire for decision point");

                log::info!(
                    "Making decision at point {p:?} with wire index {wire_i}"
                );
                dec_q.push(SearchState {
                    p,
                    wire_i,
                    trail_i: self.trail.len(),
                });
                self.set_tile(p, Tile::WIRES[wire_i]);
                for d in [N, E, S, W] {
                    let a = p + d;
                    if let Some(Damaged) = self.tiles.get(a) {
                        work_queue.push_back(a);
                    }
                }
            } else {
                print_grid(&self.tiles);
                log::info!("Propagation failed, rolling back");
                self.rollback_to(i);
                work_queue.clear();
                // modify the last decision
                let mut last_dec = dec_q.pop().expect("No valid search state to backtrack to");
                self.rollback_to(last_dec.trail_i);
                print_grid(&self.tiles);
                loop {
                    last_dec.wire_i = Tile::WIRES
                        .iter()
                        .enumerate()
                        .skip(last_dec.wire_i + 1)
                        .find_map(|(i, &w)| {
                            if self.is_valid(last_dec.p, w) {
                                Some(i)
                            } else {
                                None
                            }
                        })
                        .unwrap_or(Tile::WIRES.len());
                    if last_dec.wire_i >= Tile::WIRES.len() {
                        last_dec = dec_q.pop().expect("No valid search state to backtrack to");
                        self.rollback_to(last_dec.trail_i);
                        continue;
                    }
                    break;
                }

                let SearchState { p, wire_i, .. } = last_dec;
                log::info!(
                    "Making decision at point {p:?} with wire index {wire_i} ({:?})",
                    Tile::WIRES[wire_i]
                );
                dec_q.push(last_dec);
                self.set_tile(p, Tile::WIRES[wire_i]);
                for d in [N, E, S, W] {
                    let a = p + d;
                    if let Some(Damaged) = self.tiles.get(a) {
                        work_queue.push_back(a);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct SearchState {
    p: Point,
    wire_i: usize,
    trail_i: usize,
}

fn sectionize(grid: &Grid<Tile>) -> Vec<(Point, Point)> {
    let mut visited = Grid::from_elem(grid.width(), grid.height(), false);
    let mut sections = Vec::new();
    for (p, tile) in grid.points_with_item() {
        if visited[p] {
            continue;
        }
        if !tile.is_wire() {
            continue;
        }
        visited[p] = true;
        let (mut left, mut right) = (p, p);
        log::debug!("Starting new section at point {p:?}");
        loop {
            let next = grid[left]
                .connections()
                .into_iter()
                .map(|c| left + c)
                .find(|&a| !visited[a])
                .unwrap_or_else(|| {
                    print_grid(grid);
                    panic!("No unvisited connections found for left at {left} left is {right}");
                });
            if grid[next].is_wire() {
                log::debug!("Extending section to the left at point {next:?}");
                left = next;
                visited[next] = true;
            } else {
                break;
            }
        }
        loop {
            let next = grid[right]
                .connections()
                .into_iter()
                .rev()
                .map(|c| right + c)
                .find(|&a| !visited[a])
                .unwrap_or_else(|| {
                    print_grid(grid);
                    panic!("No unvisited connections found for right at {right} left is {left}");
                });
            if grid[next].is_wire() {
                log::debug!("Extending section to the right at point {next:?}");
                right = next;
                visited[next] = true;
            } else {
                break;
            }
        }
        sections.push((left, right));
    }
    sections
}

fn score(grid: &Grid<Tile>) -> u64 {
    let mut score = 0;
    for (p, tile) in grid.points_with_item() {
        let pos_factor = u64::try_from(1 + p.1 + 1000 * p.0).unwrap();
        score += tile.base_score() * pos_factor;
    }
    score
}

fn print_grid(grid: &Grid<Tile>) {
    if log::max_level() < log::Level::Info {
        return;
    }
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let tile = grid[Point(x, y)];
            let c = match tile {
                Damaged => '.',
                Obstruction => '#',
                EastWest => '\u{2500}',
                NorthSouth => '\u{2502}',
                NorthWest => '\u{2518}',
                NorthEast => '\u{2514}',
                SouthWest => '\u{2510}',
                SouthEast => '\u{250C}',
            };
            print!("{c}");
        }
        println!();
    }
    //println!();
}
