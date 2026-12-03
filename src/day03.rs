use aoc::{Grid, Point};

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        solve(&input, false).to_string()
    }

    fn solve_2(&self, input: String) -> String {
        solve(&input, true).to_string()
    }
}

fn solve(input: &str, rotated: bool) -> u64 {
    let map: Grid<Tile> = input.parse().unwrap();
    map.points().map(|p| num_squares(&map, p, rotated)).sum()
}

enum Tile {
    Tree,
    Open,
}

impl Tile {
    fn is_tree(&self) -> bool {
        matches!(self, Tile::Tree)
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Tree,
            '.' => Tile::Open,
            _ => panic!("Invalid tile: {c}"),
        }
    }
}

// num of squares that have p as the top-left corner
fn num_squares(map: &Grid<Tile>, p: Point, rotated: bool) -> u64 {
    if !map[p].is_tree() {
        return 0;
    }
    let mut count = 0;
    let y_range = if rotated {
        p.1..map.height()
    } else {
        p.1..(p.1 + 1)
    };
    for p2y in y_range {
        for p2x in (p.0 + 1)..map.width() {
            let p2 = Point(p2x, p2y);
            let dx = p2.0 - p.0;
            let dy = p2.1 - p.1;
            let p3 = Point(p.0 - dy, p.1 + dx);
            let p4 = Point(p2.0 - dy, p2.1 + dx);
            if map.get(p2).is_some_and(Tile::is_tree)
                && map.get(p3).is_some_and(Tile::is_tree)
                && map.get(p4).is_some_and(Tile::is_tree)
            {
                count += 1;
            }
        }
    }
    count
}
