use std::collections::{HashMap, VecDeque};
use std::str::FromStr;
use aoc::{parse_lines, Point};

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let pos = get_positions(&input);
        let Point(x, y) = pos.get("SHOVEL").unwrap();
        format!("{},{}", x, y)
    }

    fn solve_2(&self, input: String) -> String {
        let pos = get_positions(&input);
        let Point(x, y) = pos.get("X").unwrap();
        format!("{},{}", x, y)
    }
}

#[derive(Eq, PartialEq, Debug)]
enum Instr {
    At(String, Point),
    Diff(String, Point, String), // 0 is 1 from 2
    Between(String, String, String), // 0 is between 1 and 2
}

impl FromStr for Instr {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let name = s.split_whitespace().next().ok_or("Empty input")?.to_string();
        let instr = if s.contains("is at") {
            let p = s.split_whitespace().nth(3).ok_or("Malformed 'is at'")?.parse().map_err(|_| "malformed coords in At")?;
            Instr::At(name, p)
        } else if s.contains("from") {
            let parts: Vec<&str> = s.split_whitespace().collect();
            let d = parts[2].parse().map_err(|_| "malformed distance in Diff")?;
            let target = parts[4].to_string();
            Instr::Diff(name, d, target)
        } else if s.contains("between") {
            let parts: Vec<&str> = s.split_whitespace().collect();
            let a = parts[3].to_string();
            let b = parts[5].to_string();
            Instr::Between(name, a, b)
        } else {
            return Err("Unknown instruction kind".to_string());
        };
        Ok(instr)
    }
}

fn get_positions(input: &str) -> HashMap<String, Point> {
    let mut instrs: Vec<Instr> = parse_lines(input).collect();
    replace_between_aliases(&mut instrs);
    let mut pos: HashMap<String, Point> = HashMap::new();

    let mut solve = |instr: &Instr| -> bool {
        let entry = match instr {
            Instr::At(name, p) => Some((name.clone(), *p)),
            Instr::Diff(name, d, target) => {
                if let Some(target_point) = pos.get(target) {
                    let new_point = *target_point + *d;
                    Some((name.clone(), new_point))
                } else if let Some(name_point) = pos.get(name) {
                    let new_point = *name_point - *d;
                    Some((target.clone(), new_point))
                } else {
                    None
                }
            },
            Instr::Between(name, a, b) => {
                if let (Some(a_point), Some(b_point)) = (pos.get(a), pos.get(b)) {
                    let new_point = Point((a_point.0 + b_point.0) / 2, (a_point.1 + b_point.1) / 2);
                    Some((name.clone(), new_point))
                } else if let (Some(name_point), Some(a_point)) = (pos.get(name), pos.get(a)) {
                    let new_point = Point(2 * name_point.0 - a_point.0, 2 * name_point.1 - a_point.1);
                    Some((b.clone(), new_point))
                } else if let (Some(name_point), Some(b_point)) = (pos.get(name), pos.get(b)) {
                    let new_point = Point(2 * name_point.0 - b_point.0, 2 * name_point.1 - b_point.1);
                    Some((a.clone(), new_point))
                } else {
                    None
                }
            },
        };
        if let Some((name, point)) = entry {
            pos.insert(name, point);
            true
        } else {
            false
        }
    };

    while find_remove(&mut instrs, &mut solve) {}

    println!("{pos:?}");
    println!("{}", instrs.len());
    for instr in &instrs {
        print_instr(&pos, instr)
    }
    pos
}

fn print_instr(pos: &HashMap<String, Point>, instr: &Instr) {
    match instr {
        Instr::Between(a, b, c) => {
            let a_str = pos.get(a).map(|p| format!("{:?}", p)).unwrap_or_else(|| format!("{a:?}"));
            let b_str = pos.get(b).map(|p| format!("{:?}", p)).unwrap_or_else(|| format!("{b:?}"));
            let c_str = pos.get(c).map(|p| format!("{:?}", p)).unwrap_or_else(|| format!("{c:?}"));
            println!("Between({}, {}, {})", a_str, b_str, c_str);
        }
        _ => {
            println!("{:?}", instr)
        }
    }
}

fn find_remove<T>(vec: &mut Vec<T>, pred: impl FnMut(&T) -> bool) -> bool {
    let index = vec
        .iter()
        .position(pred);
    if let Some(i) = index {
        vec.remove(i);
        true
    } else {
        false
    }
}

/// Replace Between instructions that share two names in matching roles with
/// a Diff 0 instruction for the remaining names. Endpoints are interchangeable.
fn replace_between_aliases(instrs: &mut Vec<Instr>) {
    let mut groups = HashMap::new();
    let mut matched = vec![false; instrs.len()];
    let mut aliases = Vec::new();

    for (i, instr) in instrs.iter().enumerate() {
        if let Instr::Between(name, a, b) = instr {
            let (a, b) = if a <= b { (a, b) } else { (b, a) };
            let pairs = [
                ((false, a, b), name),
                ((true, name, a), b),
                ((true, name, b), a),
            ];
            // The key distinguishes two endpoints from a midpoint and an endpoint.
            for &(key, other) in &pairs[..if a == b { 2 } else { 3 }] {
                let &mut (first, first_other) = groups.entry(key).or_insert((i, other));
                if first != i {
                    matched[first] = true;
                    matched[i] = true;
                    if first_other != other {
                        aliases.push(Instr::Diff(first_other.clone(), Point::zero(), other.clone()));
                    }
                }
            }
        }
    }

    let mut matched = matched.into_iter();
    instrs.retain(|_| !matched.next().unwrap());
    instrs.extend(aliases);
}
