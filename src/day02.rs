pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        input
            .trim()
            .chars()
            .fold((0, 0), |(a, dist), wp| {
                let b = wp_to_d(wp);
                let d = if b <= a { b + 6 - a } else { b - a };
                (b, dist + d)
            })
            .1
            .to_string()
    }

    fn solve_2(&self, input: String) -> String {
        // Assume that instruction set contains all colors at least once.
        // the optimal instruction list is r*v*b*g*y*o*
        // Each chain of the same color is 6 * chain.len - 1, except the first, which is 6 * chain.len
        // r = 6 * r.len
        // o = 6 * o.len - 1
        // etc.
        // r + o + y + g + b + v = 6 * (r.len + o.len + y.len + g.len + b.len + v.len) - 5
        // r.len + o.len + y.len + g.len + b.len + v.len = input.len
        (6 * input.trim().len() - 5).to_string()
    }
}

fn wp_to_d(wp: char) -> u32 {
    match wp {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid waypoint color: {wp}"),
    }
}
