use aoc::{Point, parse_lines};
use num_rational::Rational64;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let pos = get_positions(&input);
        let Point(x, y) = pos.get("SHOVEL").unwrap();
        format!("{x},{y}")
    }

    fn solve_2(&self, input: String) -> String {
        let pos = get_positions(&input);
        let Point(x, y) = pos.get("X").unwrap();
        format!("{x},{y}")
    }
}

#[derive(Eq, PartialEq, Debug)]
enum Instr {
    At(String, Point),               // 0 is at 1
    Diff(String, Point, String),     // 0 is 1 from 2
    Between(String, String, String), // 0 is between 1 and 2
}

impl FromStr for Instr {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let name = s
            .split_whitespace()
            .next()
            .ok_or("Empty input")?
            .to_string();
        let instr = if s.contains("is at") {
            let p = s
                .split_whitespace()
                .nth(3)
                .ok_or("Malformed 'is at'")?
                .parse()
                .map_err(|_| "malformed coords in At")?;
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

const ZERO: Rational64 = Rational64::ZERO;
const ONE: Rational64 = Rational64::ONE;

type Matrix = Vec<Vec<Rational64>>;

fn get_positions(input: &str) -> HashMap<String, Point> {
    let (mut matrix, points) = make_matrix(input);
    gaussian_elimination(&mut matrix, points.len());
    let mut positions = HashMap::new();
    for (i, name) in points.iter().enumerate() {
        // not 100% correct, will give garbage for points that are not uniquely determined
        if let Some(row) = matrix.iter().find(|row| row[i] == ONE) {
            let x = i32::try_from(row[points.len()].to_integer()).unwrap();
            let y = i32::try_from(row[points.len() + 1].to_integer()).unwrap();
            positions.insert(name.clone(), Point(x, y));
        }
    }
    positions
}

fn make_matrix(input: &str) -> (Matrix, Vec<String>) {
    let instrs: Vec<Instr> = parse_lines(input).collect();
    let points: Vec<_> = {
        let mut points = HashSet::new();
        for instr in &instrs {
            match instr {
                Instr::At(name, _) => {
                    points.insert(name.clone());
                }
                Instr::Diff(name, _, target) => {
                    points.insert(name.clone());
                    points.insert(target.clone());
                }
                Instr::Between(name, a, b) => {
                    points.insert(name.clone());
                    points.insert(a.clone());
                    points.insert(b.clone());
                }
            }
        }
        points.into_iter().collect()
    };
    log::info!("Building {}x{} matrix", instrs.len(), points.len() + 2);
    let mut matrix = vec![vec![ZERO; points.len() + 2]; instrs.len()];
    for (row, instr) in instrs.iter().enumerate() {
        match instr {
            Instr::At(name, p) => {
                let col = points.iter().position(|x| x == name).unwrap();
                matrix[row][col] = ONE;
                matrix[row][points.len()] = Rational64::from_integer(i64::from(p.0));
                matrix[row][points.len() + 1] = Rational64::from_integer(i64::from(p.1));
            }
            Instr::Diff(name, d, target) => {
                let col_name = points.iter().position(|x| x == name).unwrap();
                let col_target = points.iter().position(|x| x == target).unwrap();
                matrix[row][col_name] = ONE;
                matrix[row][col_target] = -ONE;
                matrix[row][points.len()] = Rational64::from_integer(i64::from(d.0));
                matrix[row][points.len() + 1] = Rational64::from_integer(i64::from(d.1));
            }
            Instr::Between(name, a, b) => {
                let col_name = points.iter().position(|x| x == name).unwrap();
                let col_a = points.iter().position(|x| x == a).unwrap();
                let col_b = points.iter().position(|x| x == b).unwrap();
                matrix[row][col_name] = Rational64::from_integer(2);
                matrix[row][col_a] = -ONE;
                matrix[row][col_b] = -ONE;
            }
        }
    }
    (matrix, points)
}

#[allow(clippy::needless_range_loop)] // more clear with indices
fn gaussian_elimination(m: &mut Matrix, n_points: usize) {
    let rows = m.len();
    let cols = m[0].len();
    let mut r = 0;
    for c in 0..n_points {
        if r >= rows {
            break;
        }
        let mut pivot = r;
        while pivot < rows && m[pivot][c] == ZERO {
            pivot += 1;
        }
        if pivot == rows {
            continue;
        }
        m.swap(r, pivot);
        if m[r][c] != ONE {
            let div = m[r][c];
            for j in c..cols {
                m[r][j] /= div;
            }
        }
        for i in 0..rows {
            if i != r && m[i][c] != ZERO {
                let mul = m[i][c];
                for j in c..cols {
                    let mrj = m[r][j];
                    if mrj != ZERO {
                        m[i][j] -= mul * mrj;
                    }
                }
            }
        }
        r += 1;
    }
}
