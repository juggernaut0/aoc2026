use aoc::parse_lines;
use std::collections::BTreeMap;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Add;
use std::str::FromStr;

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let counts = solve(&input, Range::new(2026, 2027));
        log::info!("{counts}");
        counts.counts().next().unwrap().0.start.to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let counts = solve(&input, Range::all());
        log::info!("{counts}");
        counts.count_for(2026).to_string()
    }
}

fn solve(input: &str, initial: Range) -> RangeCounts {
    let mut initial_counts = RangeCounts::new();
    initial_counts.add_range(initial, 1);
    parse_lines(input).fold(initial_counts, |counts, instr: Instruction| {
        let mut new_counts = RangeCounts::new();
        let new_ranges: Vec<_> = counts.counts().collect();
        for (in_r, count) in new_ranges {
            for out_r in instr.apply(in_r) {
                new_counts.add_range(out_r, count);
            }
        }
        new_counts
    })
}

struct Instruction {
    add: bool,
    value: i64,
    condition: Option<Condition>,
}

struct Condition {
    operator: Op,
    value: i64,
}

#[derive(Copy, Clone)]
enum Op {
    Lt,
    Gt,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split_whitespace().collect();
        let add = parts[3] == "+";
        let value_str = if add { parts[4] } else { parts[2] };
        let value = value_str.parse().map_err(|e| format!("{e:?}"))?;
        let condition = if parts.len() > 5 {
            let operator = match parts[7] {
                "<" => Op::Lt,
                ">" => Op::Gt,
                _ => return Err(format!("Unknown operator: {}", parts[7])),
            };
            let condition_value = parts[8].parse().map_err(|e| format!("{e:?}"))?;
            Some(Condition {
                operator,
                value: condition_value,
            })
        } else {
            None
        };
        Ok(Instruction {
            add,
            value,
            condition,
        })
    }
}

impl Instruction {
    fn apply(&self, range: Range) -> Vec<Range> {
        if let Some(condition) = &self.condition {
            match condition.operator {
                Op::Lt => {
                    let (left, right) = range.split(condition.value);
                    let left_applied = left.map(|it| {
                        if self.add {
                            it + self.value
                        } else {
                            it.negate() + self.value
                        }
                    });
                    left_applied.into_iter().chain(right).collect()
                }
                Op::Gt => {
                    let (left, right) = range.split(condition.value + 1);
                    let right_applied = right.map(|it| {
                        if self.add {
                            it + self.value
                        } else {
                            it.negate() + self.value
                        }
                    });
                    left.into_iter().chain(right_applied).collect()
                }
            }
        } else if self.add {
            vec![range + self.value]
        } else {
            vec![range.negate() + self.value]
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }

    fn all() -> Self {
        Range::new(i64::MIN, i64::MAX)
    }

    fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    fn contains(&self, n: i64) -> bool {
        n >= self.start && n < self.end
    }

    // if n is outside the range, one of the resulting ranges will be None and the other will be a copy of self.
    // otherwise the range is split into two ranges at n. The first range ends at n and the second range starts at n.
    fn split(&self, n: i64) -> (Option<Range>, Option<Range>) {
        if n < self.start {
            return (None, Some(*self));
        }
        if n >= self.end {
            return (Some(*self), None);
        }
        let left = Range::new(self.start, n);
        let right = Range::new(n, self.end);
        (Some(left), Some(right))
    }

    fn negate(self) -> Self {
        let start = if self.end == i64::MAX {
            i64::MIN
        } else {
            -self.end + 1
        };
        let end = if self.start == i64::MIN {
            i64::MAX
        } else {
            -self.start + 1
        };
        Range::new(start, end)
    }
}

impl Add<i64> for Range {
    type Output = Self;

    fn add(self, rhs: i64) -> Self::Output {
        let start = if self.start == i64::MIN {
            i64::MIN
        } else {
            self.start + rhs
        };
        let end = if self.end == i64::MAX {
            i64::MAX
        } else {
            self.end + rhs
        };
        Range::new(start, end)
    }
}

impl Display for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match (self.start, self.end) {
            (i64::MIN, i64::MAX) => write!(f, ".."),
            (start, i64::MAX) => write!(f, "{start}.."),
            (i64::MIN, end) => write!(f, "..{end}"),
            (start, end) => write!(f, "{start}..{end}"),
        }
    }
}

impl Debug for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

type RangeCount = (Range, u64);

struct RangeCounts {
    counts: BTreeMap<i64, RangeCount>,
}

impl RangeCounts {
    fn new() -> Self {
        Self {
            counts: BTreeMap::new(),
        }
    }

    fn add_range(&mut self, range: Range, count: u64) {
        log::debug!("Adding range: {range}={count} to {self}");
        if range.is_empty() {
            return;
        }
        let start = range.start;
        let end = range.end;

        let first = self
            .counts
            .range(..start)
            .next_back()
            .filter(|(_, (r, _))| r.contains(start));
        let rest = self.counts.range(start..end);
        let overlapping_starts: Vec<_> = first
            .into_iter()
            .chain(rest)
            .map(|it| it.0)
            .copied()
            .collect();

        let mut overlapping = Vec::new();
        for r in &overlapping_starts {
            overlapping.push(self.counts.remove(r).unwrap());
        }

        let mut cursor = start;
        for (r, c) in overlapping {
            let a = r.start;
            let b = r.end;

            // left remnant: old range begins before the new one
            if a < start {
                self.counts.insert(a, (Range::new(a, start), c));
            }

            // gap before this old range: covered only by the new range
            let lo = a.max(start);
            if cursor < lo {
                self.counts.insert(cursor, (Range::new(cursor, lo), count));
            }

            // overlap: combine values
            let hi = b.min(end);
            self.counts.insert(lo, (Range::new(lo, hi), c + count));

            // right remnant: old range ends after the new one
            if b > end {
                self.counts.insert(end, (Range::new(end, b), c));
            }
            cursor = hi;
        }
        // trailing gap after the last overlapping range
        if cursor < end {
            self.counts.insert(cursor, (Range::new(cursor, end), count));
        }
    }

    fn counts(&self) -> impl Iterator<Item = RangeCount> {
        self.counts.values().copied()
    }

    fn count_for(&self, n: i64) -> u64 {
        match self.counts.range(..=n).next_back() {
            Some((_, (r, count))) if r.contains(n) => *count,
            _ => 0,
        }
    }
}

impl Display for RangeCounts {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for (i, (_, &(range, count))) in self.counts.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{range}={count}")?;
        }
        write!(f, "]")
    }
}
