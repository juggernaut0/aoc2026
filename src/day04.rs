pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        input
            .lines()
            .map(|line| solve(line.as_bytes()))
            .sum::<usize>()
            .to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let chars: Vec<_> = input.bytes().filter(|&c| c != b'\n').collect();
        solve(&chars).to_string()
    }
}

fn solve(barcode: &[u8]) -> usize {
    for n in 1..=barcode.len() {
        if valid(barcode, n) {
            return n;
        }
    }
    panic!("didn't find any valid n");
}

fn valid(s: &[u8], n: usize) -> bool {
    for o in 0..n {
        let c = s
            .iter()
            .copied()
            .skip(o)
            .step_by(n)
            .try_fold(b'?', |acc, c| {
                if c == b'?' {
                    Some(acc)
                } else if acc == b'?' || acc == c {
                    Some(c)
                } else {
                    None
                }
            });
        if c.is_none() {
            return false;
        }
    }
    true
}
