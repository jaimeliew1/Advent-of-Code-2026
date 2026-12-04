use itertools::Itertools;

fn parse_input(filename: &str) -> Vec<u64> {
    let content = std::fs::read_to_string(filename).expect("can't find file");
    content.lines().map(|x| x.parse().unwrap()).collect()
}

fn solve() -> (u64, u64) {
    let numbers = parse_input("input/day01.txt");

    let counts: Vec<(u64, usize)> = numbers
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .collect();
    (
        counts.iter().take(3).map(|x| x.0).product(),
        counts.iter().rev().take(3).map(|x| x.0).product(),
    )
}

aoc2026::aoc!(solve);
