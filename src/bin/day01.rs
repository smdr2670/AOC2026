use std::cmp::Reverse;
use std::collections::BTreeMap;

fn parse_input(input: &str) -> Vec<u64> {
    input
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect()
}

fn part1(nums: &Vec<u64>) -> u64 {
    let mut counts = BTreeMap::new();
    for &num in nums {
        *counts.entry(num).or_insert(0usize) += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| Reverse(count));
    sorted.into_iter().take(3).map(|(id, _)| id).product()
}

fn part2(nums: &Vec<u64>) -> u64 {
    let mut counts = BTreeMap::new();
    for &num in nums {
        *counts.entry(num).or_insert(0usize) += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| count);
    sorted.into_iter().take(3).map(|(id, _)| id).product()
}

fn main() {
    // Path is relative to this source file: src/bin/ -> ../../inputs/
    let input = parse_input(include_str!("../../inputs/day01/day01.txt"));
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
