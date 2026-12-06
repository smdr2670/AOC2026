use std::collections::BTreeSet;
use std::collections::HashSet;

fn check_if_square_exists_and_add(
    trees: &BTreeSet<(i32, i32)>,
    a: (i32, i32),
    b: (i32, i32),
    c: (i32, i32),
    d: (i32, i32),
    found_squares: &mut HashSet<[(i32, i32); 4]>,
) {
    if trees.contains(&c) && trees.contains(&d) {
        let mut corners = [a, b, c, d];
        corners.sort();
        found_squares.insert(corners);
    }
}

fn part1(input: &str) -> usize {
    // Guaranteed to have left vertical edge or top horizontal edge
    let mut trees = BTreeSet::new();
    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.bytes().enumerate() {
            if c == b'#' {
                trees.insert((row as i32, col as i32));
            }
        }
    }

    let tree_list: Vec<(i32, i32)> = trees.iter().copied().collect();
    let mut found_squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    // check for squares
    for i in 0..tree_list.len() {
        for j in (i + 1)..tree_list.len() {
            let a = tree_list[i];
            let b = tree_list[j];
            let dx = a.1 - b.1;
            let dy = a.0 - b.0;

            // sanity check
            if dx == 0 && dy == 0 {
                continue;
            }

            // same column
            if dx == 0 && dy != 0 {
                check_if_square_exists_and_add(
                    &trees,
                    a,
                    b,
                    (a.0, a.1 + dy),
                    (b.0, b.1 + dy),
                    &mut found_squares,
                );
                check_if_square_exists_and_add(
                    &trees,
                    a,
                    b,
                    (a.0, a.1 - dy),
                    (b.0, b.1 - dy),
                    &mut found_squares,
                );
            }

            // same row
            if dy == 0 && dx != 0 {
                check_if_square_exists_and_add(
                    &trees,
                    a,
                    b,
                    (a.0 + dx, a.1),
                    (b.0 + dx, b.1),
                    &mut found_squares,
                );

                check_if_square_exists_and_add(
                    &trees,
                    a,
                    b,
                    (a.0 - dx, a.1),
                    (b.0 - dx, b.1),
                    &mut found_squares,
                );
            }
        }
    }
    found_squares.len()
}

fn part2(input: &str) -> usize {
    // Guaranteed to have left vertical edge or top horizontal edge
    let mut trees = BTreeSet::new();
    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.bytes().enumerate() {
            if c == b'#' {
                trees.insert((row as i32, col as i32));
            }
        }
    }

    let tree_list: Vec<(i32, i32)> = trees.iter().copied().collect();
    let mut found_squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    // check for squares
    for i in 0..tree_list.len() {
        for j in (i + 1)..tree_list.len() {
            let a = tree_list[i];
            let b = tree_list[j];
            let dx = a.1 - b.1;
            let dy = a.0 - b.0;

            // sanity check
            if dx == 0 && dy == 0 {
                continue;
            }

            // Rotate edge vector (dy, dx) by +90° -> (dx, -dy)
            check_if_square_exists_and_add(
                &trees,
                a,
                b,
                (a.0 + dx, a.1 - dy),
                (b.0 + dx, b.1 - dy),
                &mut found_squares,
            );

            // Rotate edge vector (dy, dx) by -90° -> (-dx, dy)
            check_if_square_exists_and_add(
                &trees,
                a,
                b,
                (a.0 - dx, a.1 + dy),
                (b.0 - dx, b.1 + dy),
                &mut found_squares,
            );
        }
    }
    found_squares.len()
}

fn main() {
    // The puzzle input is the robot's program; trim() drops a trailing newline.
    let maze = include_str!("../../inputs/day03/day03.txt").trim();
    println!("Part 1: {}", part1(maze));
    println!("Part 2: {}", part2(maze));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square1_test1.txt").trim()),
            1
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square1_test2.txt").trim()),
            1
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square1_test3.txt").trim()),
            1
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square1_test4.txt").trim()),
            1
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square2_test1.txt").trim()),
            2
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square2_test2.txt").trim()),
            2
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square2_test3.txt").trim()),
            2
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square2_test4.txt").trim()),
            2
        );
        assert_eq!(
            part1(include_str!("../../inputs/day03/day03_square30_test.txt").trim()),
            30
        );
    }

    #[test]
    fn part2_examples() {
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square1_test1.txt").trim()),
            1
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square1_test2.txt").trim()),
            1
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square1_test3.txt").trim()),
            1
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square1_test4.txt").trim()),
            1
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square6_test1.txt").trim()),
            6
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square6_test2.txt").trim()),
            6
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square5_test.txt").trim()),
            5
        );
        assert_eq!(
            part2(include_str!("../../inputs/day03/day03_part2_square196_test.txt").trim()),
            196
        );
    }
}
