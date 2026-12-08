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
    let mut res = Vec::with_capacity(length);
    emit(seed, start, start + length, false, &mut res);
    String::from_utf8(res).unwrap()
}

/// Length of the string after `m` steps.
fn len_after(seed_len: usize, m: usize) -> usize {
    seed_len + m * (m + 1) / 2
}

/// The step `m` whose appended segment `[len_after(m - 1), len_after(m))` contains `p`.
/// Requires `p >= seed_len`.
fn segment_of(seed_len: usize, p: usize) -> usize {
    // largest k with k(k+1)/2 <= p - seed_len, so len_after(k) <= p < len_after(k + 1)
    let k = ((8 * (p - seed_len) + 1).isqrt() - 1) / 2;
    k + 1
}

/// Append `s[lo..hi]` to `out`, or the reverse of it if `rev` is set.
fn emit(seed: &[u8], lo: usize, hi: usize, rev: bool, out: &mut Vec<u8>) {
    if lo >= hi {
        return;
    }
    let s = seed.len();

    // Split [lo, hi) into chunks that each lie within the seed or within one segment.
    // Each chunk is either a direct seed slice, or a reversed copy of an earlier range.
    let mut chunks = Vec::new();
    let mut p = lo;
    if p < s {
        let end = hi.min(s);
        chunks.push((p, end, false));
        p = end;
    }
    while p < hi {
        let m = segment_of(s, p);
        let seg_start = len_after(s, m - 1);
        let end = hi.min(len_after(s, m));
        // segment position r maps to source position 2(m-1) - r
        let src_lo = 2 * (m - 1) - (end - 1 - seg_start);
        let src_hi = 2 * (m - 1) - (p - seg_start) + 1;
        chunks.push((src_lo, src_hi, true));
        p = end;
    }

    let mut handle = |(a, b, mapped): (usize, usize, bool)| match mapped {
        false if rev => out.extend(seed[a..b].iter().rev()),
        false => out.extend_from_slice(&seed[a..b]),
        true => emit(seed, a, b, !rev, out),
    };
    if rev {
        chunks.into_iter().rev().for_each(&mut handle);
    } else {
        chunks.into_iter().for_each(&mut handle);
    }
}
