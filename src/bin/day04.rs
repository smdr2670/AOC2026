use std::collections::HashSet;

fn stamp_fits(stamp_length: usize, barcode: &str) -> bool {
    let mut stamp: Vec<Option<u8>> = vec![None; stamp_length];
    for (i, b) in barcode.bytes().enumerate() {
        if b != b'?' {
            if let Some(c) = stamp[i % stamp_length] {
                if b != c {
                    return false;
                }
            } else {
                stamp[i % stamp_length] = Some(b);
            }
        }
    }
    true
}

fn stamp(barcode: &str) -> usize {
    let alphabet: HashSet<_> = barcode.bytes().filter(|s| *s != b'?').collect();
    let min_length = alphabet.len();

    if alphabet.is_empty() || min_length == 1 {return 1;}

    for stamp_length in min_length..barcode.len() {
        if stamp_fits(stamp_length, barcode) {
            return stamp_length;
        }
    }
    barcode.len()
}

fn part1(program: &str) -> usize {
    program.lines().map(|line| stamp(line)).sum()
}


fn part2(program: &str) -> usize {
    todo!()
}

fn main() {
    // The puzzle input is the robot's program; trim() drops a trailing newline.
    let program = include_str!("../../inputs/day04/day04.txt").trim();
    println!("Part 1: {}", part1(program));
    //println!("Part 2: {}", part2(program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }

    #[test]
    fn part2_examples() {}
}
