use std::collections::HashMap;

// The track: these six colours repeat forever, starting at red.
const WAYPOINTS: &[u8] = b"roygbv";

fn part1(program: &str) -> usize {
    // An unknown colour (e.g. a stray '\n') would never match below and loop forever.
    if let Some(bad) = program.bytes().find(|b| !WAYPOINTS.contains(b)) {
        panic!("unknown colour {:?} in program", bad as char);
    }

    let mut cursor: usize;
    let mut prog_iter = program.bytes();
    let mut next_waypoint = prog_iter.next();

    if next_waypoint.is_none() {
        return 0;
    }

    // cycle() turns the six colours into an endless track; the loop ends via the return below.
    for (i, &waypoint) in WAYPOINTS.iter().cycle().enumerate().skip(1) {
        if Some(waypoint) == next_waypoint {
            cursor = i;
            next_waypoint = prog_iter.next();

            if next_waypoint.is_none() {
                return cursor;
            }
        }
    }

    unreachable!("cycle() never ends")
}

fn push_color(char_counts: &mut HashMap<char, usize>, text: &mut String, color: char) {
    if let Some(&x) = char_counts.get(&color) {
        text.extend(std::iter::repeat_n(color, x));
    }
}

// basically reverse the sequence to travel (almost) complete cycles as much as possible
fn part2(program: &str) -> usize {
    let mut char_counts: HashMap<char, usize> = HashMap::new();

    for c in program.chars() {
        *char_counts.entry(c).or_insert(0) += 1;
    }

    let mut text = String::new();
    push_color(&mut char_counts, &mut text, 'r');
    push_color(&mut char_counts, &mut text, 'v');
    push_color(&mut char_counts, &mut text, 'b');
    push_color(&mut char_counts, &mut text, 'g');
    push_color(&mut char_counts, &mut text, 'y');
    push_color(&mut char_counts, &mut text, 'o');

    part1(&text)
}

fn main() {
    // The puzzle input is the robot's program; trim() drops a trailing newline.
    let program = include_str!("../../inputs/day02/day02.txt").trim();
    println!("Part 1: {}", part1(program));
    println!("Part 2: {}", part2(program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
        assert_eq!(part1(""), 0);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
