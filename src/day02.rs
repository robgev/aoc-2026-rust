use std::{collections::HashMap, fs};

fn count(chars: impl Iterator<Item = char>) -> i32 {
    let mut current_waypoint_index = 0;
    let waypoint_map: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    chars.fold(0, |acc, c| {
        let next = waypoint_map.get(&c).copied().unwrap();
        let step = (next - current_waypoint_index - 1).rem_euclid(waypoint_map.len() as i32) + 1;
        current_waypoint_index = next;
        acc + step
    })
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let answer = count(contents.trim().chars());
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let waypoint_costs: HashMap<char, i32> =
        HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]);
    let mut sorted_program = contents.trim().chars().collect::<Vec<char>>();
    sorted_program.sort_by(|this_waypoint, that_waypoint| {
        let this = waypoint_costs.get(this_waypoint).copied().unwrap();
        let that = waypoint_costs.get(that_waypoint).copied().unwrap();
        that.cmp(&this)
    });
    let answer = count(sorted_program.into_iter());
    println!("Part 2 Answer: {answer} \n");
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
