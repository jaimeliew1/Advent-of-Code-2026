use itertools::Itertools;
use std::collections::HashMap;

fn parse_input(filename: &str) -> Vec<char> {
    std::fs::read_to_string(filename)
        .expect("can't find file")
        .trim()
        .chars()
        .collect()
}

fn solve() -> (u64, u64) {
    let program = parse_input("input/day02.txt");
    let sequence: Vec<char> = "roygbv".chars().collect();
    let mapping: HashMap<(char, char), u64> = sequence
        .iter()
        .enumerate()
        .cartesian_product(sequence.iter().enumerate())
        .map(|((i, &a), (j, &b))| ((a, b), (j as i64 - i as i64 + 5).rem_euclid(6) as u64 + 1))
        .collect();

    let ans1 = program
        .iter()
        .fold(('r', 0), |(pos, d), &p| {
            (p, d + mapping.get(&(pos, p)).unwrap())
        })
        .1;

    let mut counts = program.into_iter().counts();
    let mut pos = 'r';
    let mut top_score = 0;
    while !counts.is_empty() {
        let (next, distance) = counts
            .keys()
            .map(|&next| (next, *mapping.get(&(pos, next)).unwrap()))
            .max_by_key(|&(_, distance)| distance)
            .unwrap();

        top_score += distance;
        pos = next;
        let count = counts.get_mut(&next).unwrap();
        *count -= 1;
        if *count == 0 {
            counts.remove(&next);
        }
    }

    (ans1, top_score)
}

aoc2026::aoc!(solve);
