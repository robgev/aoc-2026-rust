use std::{collections::HashMap, fs};

fn find_sequence(barcode: &[char], p: usize) -> usize {
    let mut candidate: Vec<Option<char>> = vec![None; p];

    for i in 0..barcode.len() {
        if barcode[i] != '?' {
            let slot = i % p;
            match candidate[slot] {
                None => candidate[slot] = Some(barcode[i]),
                Some(color) if color == barcode[i] => continue,
                Some(_) => return find_sequence(barcode, p + 1),
            }
        }
    }
    p
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let answer = contents.lines().fold(0, |total, barcode| {
        let chars: Vec<char> = barcode.chars().collect();
        total + find_sequence(&chars, 1)
    });
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let barcode: Vec<char> = contents.lines().collect::<String>().chars().collect();
    let answer = find_sequence(&barcode, 1);

    println!("Part 2 Answer: {answer} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
