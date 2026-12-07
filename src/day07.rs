use crate::utils::to_num;
use std::{collections::HashMap, fs};

type Point = (f64, f64);

fn parse_point(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (to_num(x), to_num(y))
}

fn equation(line: &str) -> (Vec<(&str, f64)>, Point) {
    let (name, rest) = line.split_once(" is ").unwrap();

    if let Some(point) = rest.strip_prefix("at ") {
        (vec![(name, 1.0)], parse_point(point))
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").unwrap();
        (vec![(name, 2.0), (a, -1.0), (b, -1.0)], (0.0, 0.0))
    } else {
        let (offset, from) = rest.split_once(" from ").unwrap();
        (vec![(name, 1.0), (from, -1.0)], parse_point(offset))
    }
}

fn locate(contents: &str, target: &str) -> (i64, i64) {
    let equations: Vec<_> = contents.lines().map(equation).collect();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for (name, _) in equations.iter().flat_map(|(terms, _)| terms) {
        let id = ids.len();
        ids.entry(name).or_insert(id);
    }

    let n = ids.len();
    let mut rows: Vec<Vec<f64>> = equations
        .iter()
        .map(|(terms, (x, y))| {
            let mut row = vec![0.0; n + 2];
            terms.iter().for_each(|(name, c)| row[ids[name]] += c);
            row[n] = *x;
            row[n + 1] = *y;
            row
        })
        .collect();

    let mut pivots: HashMap<usize, usize> = HashMap::new();
    for col in 0..n {
        let r = pivots.len();
        let Some(best) = (r..rows.len())
            .filter(|&i| rows[i][col].abs() > 1e-9)
            .max_by(|&i, &j| rows[i][col].abs().total_cmp(&rows[j][col].abs()))
        else {
            continue;
        };

        rows.swap(r, best);
        let lead = rows[r][col];
        rows[r].iter_mut().for_each(|v| *v /= lead);
        let pivot = rows[r].clone();

        for (i, row) in rows.iter_mut().enumerate() {
            let factor = row[col];
            if i != r && factor != 0.0 {
                row.iter_mut()
                    .zip(&pivot)
                    .for_each(|(v, p)| *v -= factor * p);
            }
        }
        pivots.insert(col, r);
    }

    let row = &rows[pivots[&ids[target]]];
    (row[n].round() as i64, row[n + 1].round() as i64)
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let (x, y) = locate(&contents, "SHOVEL");
    println!("Part 1 Answer: {x},{y} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let (x, y) = locate(&contents, "X");
    println!("Part 2 Answer: {x},{y} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
