use aoc::{Counter, parse_lines};

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let (a, b, c) = top_three(parse_lines(&input), true);
        (a * b * c).to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let (a, b, c) = top_three(parse_lines(&input), false);
        (a * b * c).to_string()
    }
}

fn top_three(ids: impl Iterator<Item = i32>, desc: bool) -> (i32, i32, i32) {
    let mut counts: Vec<_> = Counter::<i32>::from_iter(ids).into_iter().collect();
    counts.sort_by_key(|&(_, count)| count);
    if desc {
        counts.reverse();
    }
    (counts[0].0, counts[1].0, counts[2].0)
}
