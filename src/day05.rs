use crate::utils::to_num;
use std::{
    collections::{HashSet, VecDeque},
    fs,
};

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(s: &str) -> Self {
        let label = s.trim_matches(['[', ']']);

        if label == "oct" {
            Button::Oct
        } else if label == "bksp" {
            Button::Bksp
        } else if let Some(a) = label.strip_prefix('*') {
            Button::Mul(to_num(a))
        } else if let Some(a) = label.strip_prefix('/') {
            Button::Div(to_num(a))
        } else if let Some((from, to)) = label.split_once("->") {
            Button::Replace(from.to_string(), to.to_string())
        } else {
            Button::Append(to_num(label))
        }
    }
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(a) => to_num(&format!("{value}{a}")),
            Button::Mul(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(from, to) => to_num(&value.to_string().replace(from, to)),
            Button::Oct => to_num(&format!("{value:o}")),
            Button::Bksp => value / 10,
        }
    }
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let buttons: Vec<Button> = contents.split_whitespace().map(Button::from).collect();
    let max_presses = 3;
    let mut pending_values: VecDeque<(u64, usize)> = VecDeque::from([(0, 0)]);
    let mut seen: HashSet<u64> = HashSet::new();

    while let Some((value, presses)) = pending_values.pop_front() {
        if seen.contains(&value) {
            continue;
        }

        seen.insert(value);

        if presses < max_presses {
            for button in &buttons {
                pending_values.push_back((button.apply(value), presses + 1));
            }
        }
    }

    let answer: u64 = seen.iter().sum();
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let buttons: Vec<Button> = contents.split_whitespace().map(Button::from).collect();
    let max_value = 10000;
    let mut pending_values: VecDeque<u64> = VecDeque::from([0]);
    let mut seen: HashSet<u64> = HashSet::new();

    while let Some(value) = pending_values.pop_front() {
        if seen.contains(&value) {
            continue;
        }

        seen.insert(value);

        for button in &buttons {
            let next_value = button.apply(value);
            if next_value < max_value {
                pending_values.push_back(next_value);
            }
        }
    }

    let answer: u64 = seen.iter().sum();
    println!("Part 2 Answer: {answer} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
