use crate::utils::to_num;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type Graph = HashMap<u32, HashSet<u32>>;

fn parse(contents: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in contents.lines() {
        let (id, connections) = line.split_once('-').unwrap();
        let id: u32 = to_num(id);

        for other in connections.split(',') {
            let other: u32 = to_num(other);
            graph.entry(id).or_default().insert(other);
            graph.entry(other).or_default().insert(id);
        }
    }

    graph
}

type Point = (f64, f64);

fn bfs(graph: &Graph, starts: impl IntoIterator<Item = u32>) -> HashMap<u32, usize> {
    let mut distances: HashMap<u32, usize> = HashMap::new();
    let mut pending: VecDeque<u32> = VecDeque::new();

    for id in starts {
        distances.insert(id, 0);
        pending.push_back(id);
    }

    while let Some(id) = pending.pop_front() {
        let distance = distances[&id];

        for &next in &graph[&id] {
            if !distances.contains_key(&next) {
                distances.insert(next, distance + 1);
                pending.push_back(next);
            }
        }
    }

    distances
}

fn find_middle(graph: &Graph) -> u32 {
    let border = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() < 4)
        .map(|(&id, _)| id);

    bfs(graph, border)
        .into_iter()
        .max_by_key(|&(_, distance)| distance)
        .map(|(id, _)| id)
        .unwrap()
}

fn grid_positions(graph: &Graph) -> HashMap<u32, Point> {
    let last = (graph.len() as f64).sqrt() as usize - 1;
    let corners: Vec<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect();

    let from_a = bfs(graph, [corners[0]]);
    let corner_b = *corners.iter().find(|id| from_a[id] == last).unwrap();
    let from_b = bfs(graph, [corner_b]);

    graph
        .keys()
        .map(|id| {
            let (da, db, last) = (from_a[id] as f64, from_b[id] as f64, last as f64);
            (*id, ((da - db + last) / 2.0, (da + db - last) / 2.0))
        })
        .collect()
}

fn locate(graph: &Graph, anchors: [(u32, Point); 3], target: u32) -> Point {
    let grid = grid_positions(graph);
    let [(id1, (x1, y1)), (id2, (x2, y2)), (id3, (x3, y3))] = anchors;
    let (ox, oy) = grid[&id1];
    let relative = |id: u32| (grid[&id].0 - ox, grid[&id].1 - oy);

    let ((gx2, gy2), (gx3, gy3)) = (relative(id2), relative(id3));
    let grid_turn = gx3 * gy2 - gy3 * gx2;
    let anchor_turn = (x3 - x1) * (y2 - y1) - (y3 - y1) * (x2 - x1);
    let flip = if grid_turn * anchor_turn > 0.0 {
        1.0
    } else {
        -1.0
    };

    let gy3 = flip * gy3;
    let len = gx3 * gx3 + gy3 * gy3;
    let a = ((x3 - x1) * gx3 + (y3 - y1) * gy3) / len;
    let b = ((y3 - y1) * gx3 - (x3 - x1) * gy3) / len;

    let (tx, ty) = relative(target);
    let ty = flip * ty;
    (x1 + a * tx - b * ty, y1 + b * tx + a * ty)
}

fn solve_part_1() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let graph = parse(&contents);
    let answer = find_middle(&graph);
    println!("Part 1 Answer: {answer} \n");
}

fn solve_part_2() {
    let contents = fs::read_to_string("./src/input.txt").expect("Should read the file");
    let graph = parse(&contents);
    let anchors = [(1, (47.0, 30.0)), (2, (29.0, 59.0)), (3, (56.0, 35.0))];
    let (x, y) = locate(&graph, anchors, 2026);
    println!("Part 2 Answer: {},{} \n", x.round(), y.round());
}

pub fn solve() {
    self::solve_part_1();
    self::solve_part_2();
}
