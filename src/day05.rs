use crate::day05::Button::{Append, Bksp, Div, Mult, Oct, Trans};
use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

pub struct Solution;

impl aoc::Solution for Solution {
    fn solve_1(&self, input: String) -> String {
        let buttons: Vec<Button> = input
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let mut results = HashSet::new();
        for p1 in 0..buttons.len() {
            results.insert(press_buttons(&buttons, &[p1]));
            for p2 in 0..buttons.len() {
                results.insert(press_buttons(&buttons, &[p1, p2]));
                for p3 in 0..buttons.len() {
                    results.insert(press_buttons(&buttons, &[p1, p2, p3]));
                }
            }
        }
        results.iter().sum::<u64>().to_string()
    }

    fn solve_2(&self, input: String) -> String {
        let buttons: Vec<Button> = input
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let mut results = HashSet::<u64>::new();
        let mut q = VecDeque::from(["0".to_string()]);
        while let Some(value) = q.pop_front() {
            if results.insert(value.parse().unwrap()) {
                for &button in &buttons {
                    let mut new_value = value.clone();
                    press_button(&mut new_value, button);
                    q.push_back(new_value);
                }
            }
        }
        results.iter().sum::<u64>().to_string()
    }
}

#[derive(Copy, Clone)]
enum Button {
    Append(char),
    Mult(u64),
    Div(u64),
    Trans(char, char),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .ok_or("no [")?
            .strip_suffix(']')
            .ok_or("no ]")?;
        match inner.as_bytes() {
            b"oct" => Ok(Oct),
            b"bksp" => Ok(Bksp),
            &[d @ b'0'..=b'9'] => Ok(Append(char::from(d))),
            &[b'*', d @ b'0'..=b'9'] => Ok(Mult(u64::from(d - b'0'))),
            b"/0" => Err("cannot divide by zero".into()),
            &[b'/', d @ b'1'..=b'9'] => Ok(Div(u64::from(d - b'0'))),
            &[a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9'] => {
                Ok(Trans(char::from(a), char::from(b)))
            }
            _ => Err("invalid button syntax".into()),
        }
    }
}

fn press_buttons(buttons: &[Button], indices: &[usize]) -> u64 {
    let mut value = "0".to_string();
    for &i in indices {
        press_button(&mut value, buttons[i]);
    }
    value.parse().unwrap()
}

fn press_button(value: &mut String, button: Button) {
    match button {
        Append(c) => {
            if value == "0" {
                *value = c.to_string();
            } else if value.len() < 4 {
                value.push(c);
            }
        }
        Mult(n) => {
            let new_value = (value.parse::<u64>().unwrap() * n).to_string();
            if new_value.len() <= 4 {
                *value = new_value;
            }
        }
        Div(n) => {
            let new_value = (value.parse::<u64>().unwrap() / n).to_string();
            if new_value.len() <= 4 {
                *value = new_value;
            }
        }
        Trans(a, b) => *value = value.replace(a, b.to_string().as_str()),
        Oct => {
            let new_value = format!("{:o}", value.parse::<u64>().unwrap());
            if new_value.len() <= 4 {
                *value = new_value;
            }
        }
        Bksp => {
            value.pop();
        }
    }
    if value.is_empty() {
        *value = "0".to_string();
    }
}
