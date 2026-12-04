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

fn solve(input: &str, rotated: bool) -> usize {
    let map: Grid<Tile> = input.parse().unwrap();
    let trees_by_col: Vec<Vec<i32>> = (0..map.width())
        .map(|x| {
            (0..map.height())
                .filter(|&y| map.get(Point(x, y)).is_some_and(Tile::is_tree))
                .collect()
        })
        .collect();

    let mut count = 0;
    // pyramid of doom
    for (x1, col1) in trees_by_col.iter().enumerate() {
        for (dx, col2) in trees_by_col[x1 + 1..].iter().enumerate() {
            for &y1 in col1 {
                for &y2 in col2 {
                    if y2 >= y1 {
                        let p1 = Point(i32::try_from(x1).unwrap(), y1);
                        let p2 = Point(i32::try_from(x1 + dx + 1).unwrap(), y2);
                        if is_square(&map, p1, p2, rotated) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

fn is_square(map: &Grid<Tile>, p1: Point, p2: Point, rotated: bool) -> bool {
    let dx = p2.0 - p1.0;
    let dy = p2.1 - p1.1;
    if !(rotated || dy == 0) {
        return false;
    }
    map.get(Point(p1.0 - dy, p1.1 + dx))
        .is_some_and(Tile::is_tree)
        && map
            .get(Point(p2.0 - dy, p2.1 + dx))
            .is_some_and(Tile::is_tree)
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

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn counts_squares_on_a_rectangular_grid() {
        let input = "####\n####\n####";
        assert_eq!(solve(input, false), 8);
        assert_eq!(solve(input, true), 10);
    }

    #[test]
    fn counts_tilted_squares_with_unequal_offsets_at_the_edges() {
        let input = "..#.\n#...\n...#\n.#..";
        assert_eq!(solve(input, false), 0);
        assert_eq!(solve(input, true), 1);
    }
}
