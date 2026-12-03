use std::{collections::HashMap, fs};

fn count_squares(map: &[Vec<char>]) -> usize {
    let mut squares = 0;

    for (i, row) in map.iter().enumerate() {
        for j in 0..row.len() {
            if row[j] != '#' {
                continue;
            }

            let max_side = (map.len() - i).min(row.len() - j);
            squares += (1..max_side)
                .filter(|side| {
                    row[j + side] == '#'
                        && map[i + side][j] == '#'
                        && map[i + side][j + side] == '#'
                })
                .count();
        }
    }

    squares
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let map: Vec<Vec<char>> = contents
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let answer = count_squares(&map);
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let map: Vec<Vec<char>> = contents
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let mut answer = 0;

    for (i, row) in map.iter().enumerate() {
        for j in 0..row.len() {
            if row[j] != '#' {
                continue;
            }

            for di in 0..=j {
                for dj in 1..row.len() - j {
                    if i + di + dj < map.len()
                        && map[i + di][j + dj] == '#'
                        && map[i + dj][j - di] == '#'
                        && map[i + di + dj][j + dj - di] == '#'
                    {
                        answer += 1;
                    }
                }
            }
        }
    }

    println!("Part 2 Answer: {answer} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
