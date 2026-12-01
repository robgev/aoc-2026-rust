use crate::utils::to_u_num;
use std::{
    collections::{BinaryHeap, HashMap},
    fs,
};

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let mut counts: HashMap<usize, i32> = HashMap::new();

    contents.lines().for_each(|line| {
        *counts.entry(to_u_num(line)).or_default() += 1;
    });

    let mut sorted_counts = counts.keys().collect::<Vec<&usize>>();
    sorted_counts.sort_by(|this, that| counts.get(that).unwrap().cmp(counts.get(this).unwrap()));

    let answer = sorted_counts[0] * sorted_counts[1] * sorted_counts[2];
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let mut counts: HashMap<usize, i32> = HashMap::new();

    contents.lines().for_each(|line| {
        *counts.entry(to_u_num(line)).or_default() += 1;
    });

    let mut sorted_counts = counts.keys().collect::<Vec<&usize>>();
    sorted_counts.sort_by(|this, that| counts.get(this).unwrap().cmp(counts.get(that).unwrap()));

    let answer = sorted_counts[0] * sorted_counts[1] * sorted_counts[2];
    println!("Part 2 Answer: {answer} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
