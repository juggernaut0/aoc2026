pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let (seed, start, length) = extract_params(&input);
        solve(&seed, start, length)
    }

    fn solve_2(&self, input: String) -> String {
        let (seed, mut start, length) = extract_params(&input);
        start += 100_000_000_000_000;
        solve(&seed, start, length)
    }
}

fn extract_params(input: &str) -> (Vec<u8>, usize, usize) {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut length = 0;
    for line in input.lines() {
        if line.starts_with("Seed: ") {
            seed = line.trim_prefix("Seed: ").bytes().collect();
        } else if line.starts_with("Password start: ") {
            start = line.trim_prefix("Password start: ").parse().unwrap();
        } else if line.starts_with("Password length: ") {
            length = line.trim_prefix("Password length: ").parse().unwrap();
        }
    }
    (seed, start - 1, length)
}

fn solve(seed: &[u8], start: usize, length: usize) -> String {
    let n = triangle_n(seed.len(), start + length);
    let mut res = Vec::new();
    for absp in start..start + length {
        res.push(value_at(seed, n, absp));
    }
    String::from_utf8(res).unwrap()
}

// find the iteration n such that the string would be larger than the target size
fn triangle_n(start: usize, target: usize) -> usize {
    for n in 0.. {
        if start + (n * (n + 1)) / 2 >= target {
            return n;
        }
    }
    unreachable!("Should have found an iteration n that satisfies the condition");
}

fn value_at(seed: &[u8], mut n: usize, mut p: usize) -> u8 {
    while n > 0 {
        if p >= seed.len() + (n - 1) * n / 2 {
            let r = p - (seed.len() + (n - 1) * n / 2);
            p = 2 * (n - 1) - r;
        }
        n -= 1;
    }
    seed[p]
}
