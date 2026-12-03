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
    let trees_by_row: Vec<Vec<i32>> = (0..map.height())
        .map(|y| {
            (0..map.width())
                .filter(|&x| map[Point(x, y)].is_tree())
                .collect()
        })
        .collect();
    (0..map.height())
        .zip(&trees_by_row)
        .flat_map(|(y, row)| row.iter().map(move |&x| Point(x, y)))
        .map(|p| num_squares(&map, &trees_by_row, p, rotated))
        .sum()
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

// Count squares whose topmost corner is p (leftmost if tied).
fn num_squares(map: &Grid<Tile>, trees_by_row: &[Vec<i32>], p: Point, rotated: bool) -> u64 {
    let remaining_rows = map.height() - 1 - p.1;
    let remaining_cols = map.width() - 1 - p.0;
    // The left corner is at x - dy and the bottom corner is at y + dy + dx.
    let max_dy = if rotated {
        p.0.min(remaining_rows - 1)
    } else {
        0
    };
    let mut count = 0;
    for dy in 0..=max_dy {
        let row = &trees_by_row[usize::try_from(p.1 + dy).unwrap()];
        let first = row.partition_point(|&x| x <= p.0);
        let max_x = p.0 + remaining_cols.min(remaining_rows - dy);
        for &x in &row[first..] {
            if x > max_x {
                break;
            }
            let dx = x - p.0;
            if map
                .get(Point(p.0 - dy, p.1 + dx))
                .is_some_and(Tile::is_tree)
                && map
                    .get(Point(x - dy, p.1 + dy + dx))
                    .is_some_and(Tile::is_tree)
            {
                count += 1;
            }
        }
    }
    count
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
