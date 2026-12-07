use std::collections::{HashMap};

fn backtrack_shovel(start: &str, instruction_set: &HashMap<&str, &str>) -> (isize, isize) {
    let instruction = *instruction_set.get(start).unwrap();
    if instruction.contains("is at") {
        // exact case
        let coords = instruction.split_whitespace().last().unwrap();
        let (x_str, y_str) = coords.split_once(',').unwrap();
        return (
            x_str.parse::<isize>().unwrap(),
            y_str.parse::<isize>().unwrap(),
        );
    } else if instruction.contains("is between") {
        // between case

        let (_, after_between) = instruction.split_once("is between").unwrap();
        let (first, second) = after_between.trim().split_once(" and ").unwrap();

        let (x1, y1) = backtrack_shovel(first, instruction_set);
        let (x2, y2) = backtrack_shovel(second, instruction_set);
        return ((x1 + x2) / 2, (y1 + y2) / 2);
    } else if instruction.contains("from") {
        // relative case

        let (_, rest) = instruction.split_once("is ").unwrap();
        let (coords_str, target) = rest.split_once(" from ").unwrap();
        let (x_str, y_str) = coords_str.split_once(',').unwrap();

        let x = x_str.parse::<isize>().unwrap();
        let y = y_str.parse::<isize>().unwrap();

        let (x2, y2) = backtrack_shovel(target, instruction_set);
        return (x + x2, y + y2);
    }
    panic!("this really shouldnt happen");
}

fn part1(program: &str) -> (isize, isize) {
    let mut instruction_set = HashMap::new();
    for line in program.lines() {
        let (node, instruction) = line.split_once(" ").unwrap();
        instruction_set.insert(node, instruction);
    }
    backtrack_shovel("SHOVEL", &instruction_set)
}

fn part2(program: &str) -> (usize, usize) {
    todo!()
}

fn main() {
    let instructions = include_str!("../../inputs/day07/day07.txt").trim();
    println!("Part 1: {:?}", part1(instructions));
    //println!("Part 2: {:?}", part2(instructions));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let instructions = include_str!("../../inputs/day07/day07_test.txt").trim();
        assert_eq!(part1(instructions), (10185, 13797));
    }

    #[test]
    fn part2_examples() {}
}
