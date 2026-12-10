use std::collections::HashSet;

const MAXBUTTONS: usize = 3;

const DIALPAD: [fn(usize) -> usize; 9] = [
    |num| num / 10,                                           // bksp
    |num| num * 10 + 9,                                       // append 9
    |num| format!("{:o}", num).parse().unwrap(),              // oct
    |num| num * 6,                                            // *6
    |num| num * 10 + 8,                                       // append 8
    |num| num >> 1,                                           // divide by 2
    |num| num * 7,                                            // *7
    |num| num.to_string().replace('1', "9").parse().unwrap(), // [1->9]
    |num| num.to_string().replace('0', "5").parse().unwrap(), // [0->5]
];

fn fancy_microwave_dfs(
    number: usize,
    distinct_numbers: &mut HashSet<usize>,
    visited: &mut HashSet<(usize, usize)>,
    button_pushed: usize,
    dial_pad: &[fn(usize) -> usize],
) {
    // max button reached
    if button_pushed > MAXBUTTONS {
        return;
    }

    // Only skip if we reached this exact number with the exact same press count
    if !visited.insert((number, button_pushed)) {
        return;
    }

    distinct_numbers.insert(number);

    for dial in dial_pad {
        fancy_microwave_dfs(
            dial(number),
            distinct_numbers,
            visited,
            button_pushed + 1,
            dial_pad,
        );
    }
}

fn fancy_microwave_dfs_part2(
    number: usize,
    distinct_numbers: &mut HashSet<usize>,
    dial_pad: &[fn(usize) -> usize],
) {
    if !distinct_numbers.insert(number) {
        return;
    }

    for dial in dial_pad {
        let dialed_number = dial(number);
        fancy_microwave_dfs_part2(
            if dialed_number > 9999 {
                number
            } else {
                dialed_number
            },
            distinct_numbers,
            dial_pad,
        );
    }
}

fn part1(dial_pad: &[fn(usize) -> usize]) -> usize {
    let mut distinct_numbers = HashSet::new();
    let mut visited = HashSet::new();
    fancy_microwave_dfs(0, &mut distinct_numbers, &mut visited, 0, dial_pad);
    distinct_numbers.iter().sum()
}

fn part2(dial_pad: &[fn(usize) -> usize]) -> usize {
    let mut distinct_numbers = HashSet::new();
    fancy_microwave_dfs_part2(0, &mut distinct_numbers, dial_pad);
    distinct_numbers.iter().sum()
}

fn main() {
    println!("Part 1: {}", part1(&DIALPAD));
    println!("Part 2: {}", part2(&DIALPAD));
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIALPAD_TEST: [fn(usize) -> usize; 6] = [
        |num| num * 10 + 9,
        |num| num * 9,
        |num| num >> 1,
        |num| num.to_string().replace('1', "9").parse().unwrap(),
        |num| format!("{:o}", num).parse().unwrap(),
        |num| num / 10,
    ];

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&DIALPAD_TEST), 4268);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&DIALPAD_TEST), 35332647);
    }
}
