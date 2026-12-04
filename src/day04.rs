pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        input
            .lines()
            .map(|line| {
                let chars: Vec<_> = line.chars().collect();
                solve(&chars)
            })
            .sum::<usize>()
            .to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let chars: Vec<_> = input.chars().filter(|&c| c != '\n').collect();
        solve(&chars).to_string()
    }
}

fn solve(barcode: &[char]) -> usize {
    for n in 1..=barcode.len() {
        if valid(barcode, n) {
            return n;
        }
    }
    panic!("didn't find any valid n");
}

fn valid(s: &[char], n: usize) -> bool {
    for o in 0..n {
        let c = s
            .iter()
            .copied()
            .skip(o)
            .step_by(n)
            .try_fold('?', |acc, c| {
                if c == '?' {
                    Some(acc)
                } else if acc == '?' || acc == c {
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
