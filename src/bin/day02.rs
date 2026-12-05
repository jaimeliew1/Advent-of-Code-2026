use std::collections::HashMap;

use itertools::Itertools;

fn parse_input(filename: &str) -> Vec<char> {
    std::fs::read_to_string(filename)
        .expect("can't find file")
        .chars()
        .collect()
}

fn solve() -> (u64, u64) {
    let program = parse_input("input/day02.txt");

    let sequence: Vec<char> = "roygbv".chars().collect();
    let mut mapping: HashMap<(char, char), u64> = HashMap::new();
    for ((i, &a), (j, &b)) in sequence
        .iter()
        .enumerate()
        .cartesian_product(sequence.iter().enumerate())
    {
        mapping.insert((a, b), ((j as i64 - i as i64 + 5).rem_euclid(6) + 1) as u64);
    }

    let mut pos = 'r';
    let mut ans1 = 0;
    for &p in program.iter() {
        ans1 += mapping.get(&(pos, p)).unwrap();
        pos = p
    }
    // println!("{:?}", mapping);
    (ans1, 0)
}

aoc2026::aoc!(solve);
