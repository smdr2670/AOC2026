#[derive(Clone, Copy, Debug)]
enum Op {
    Add(isize),    // acc + c or c + acc
    SubRhs(isize), // acc - c
    SubLhs(isize), // c - acc
}

impl Op {
    fn parse(text: &str) -> Self {
        let t = text.trim();
        if let Some(rhs) = t.strip_prefix("acc + ") {
            Op::Add(rhs.trim().parse().unwrap())
        } else if let Some(rhs) = t.strip_prefix("acc - ") {
            Op::SubRhs(rhs.trim().parse().unwrap())
        } else if let Some((lhs, _)) = t.split_once(" + ") {
            Op::Add(lhs.trim().parse().unwrap())
        } else if let Some((lhs, _)) = t.split_once(" - ") {
            Op::SubLhs(lhs.trim().parse().unwrap())
        } else {
            panic!("Unsupported operation: {t}");
        }
    }

    fn invert_interval(&self, (s, e): (isize, isize)) -> (isize, isize) {
        match *self {
            Op::Add(c) => (s - c, e - c),
            Op::SubRhs(c) => (s + c, e + c),
            Op::SubLhs(c) => (c - e, c - s),
        }
    }

    fn calclate_value(&self, acc: isize) -> isize {
        match *self {
            Op::Add(c) => c + acc,
            Op::SubRhs(c) => acc - c,
            Op::SubLhs(c) => c - acc,
        }
    }
}

fn parse_condition(text: &str) -> (u8, isize) {
    let operand = text.bytes().nth(4);
    let number: isize = text[5..].trim().parse().unwrap();
    match operand {
        Some(b'>') => return (b'>', number),
        Some(b'<') => return (b'<', number),
        _ => panic!("This really shouldn't happen!"),
    }
}

fn parse_instruction(acc: isize, instruction: &str) -> isize {
    // every instruction starts with "acc =" -> skip first 5 bytes
    let skipped = &instruction[5..].trim();

    if let Some((operation_str, condition_block_str)) = skipped.split_once("if") {
        let op = Op::parse(operation_str);
        let (comp, comp_num) = parse_condition(condition_block_str.trim());

        match comp {
            b'>' => {
                if acc > comp_num {
                    return op.calclate_value(acc);
                } else {
                    return acc;
                }
            }
            b'<' => {
                if acc < comp_num {
                    return op.calclate_value(acc);
                } else {
                    return acc;
                }
            }
            _ => panic!(),
        };
    }

    // normal op
    Op::parse(skipped).calclate_value(acc)
}

// Part 2

// use intervals!

fn merge_intervals(mut intervals: Vec<(isize, isize)>) -> Vec<(isize, isize)> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();
    let mut merged = vec![intervals[0]];
    for (s, e) in intervals.into_iter().skip(1) {
        let last = merged.last_mut().unwrap();
        if s <= last.1 + 1 {
            last.1 = last.1.max(e);
        } else {
            merged.push((s, e));
        }
    }
    merged
}

fn reverse_step(intervals: &[(isize, isize)], instruction: &str) -> Vec<(isize, isize)> {
    let skipped = instruction[5..].trim();
    let mut next = Vec::new();

    if let Some((op_str, cond_str)) = skipped.split_once("if") {
        let op: Op = Op::parse(op_str);
        let (comp, k) = parse_condition(cond_str.trim());

        for &(start, end) in intervals {
            match comp {
                b'<' => {
                    // Branch 1: condition false -> acc >= k
                    let (s1, e1) = (start.max(k), end);
                    if s1 <= e1 {
                        next.push((s1, e1));
                    }
                    // Branch 2: condition true -> old_acc < k
                    let (inv_s, inv_e) = op.invert_interval((start, end));
                    let (s2, e2) = (inv_s, inv_e.min(k - 1));
                    if s2 <= e2 {
                        next.push((s2, e2));
                    }
                }
                b'>' => {
                    // Branch 1: condition false -> acc <= k
                    let (s1, e1) = (start, end.min(k));
                    if s1 <= e1 {
                        next.push((s1, e1));
                    }
                    // Branch 2: condition true -> old_acc > k
                    let (inv_s, inv_e) = op.invert_interval((start, end));
                    let (s2, e2) = (inv_s.max(k + 1), inv_e);
                    if s2 <= e2 {
                        next.push((s2, e2));
                    }
                }
                _ => panic!("Unsupported comparator"),
            }
        }
    } else {
        let op = Op::parse(skipped);
        for &interval in intervals {
            next.push(op.invert_interval(interval));
        }
    }
    merge_intervals(next)
}

//

fn part1(instructions: &str) -> isize {
    instructions.lines().fold(2026, parse_instruction)
}

fn part2(instructions: &str) -> usize {
    let mut intervals = vec![(2026, 2026)];

    for instruction in instructions
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .rev()
    {
        intervals = reverse_step(&intervals, instruction);
        if intervals.is_empty() {
            return 0;
        }
    }
    intervals.iter().map(|(s, e)| (e - s + 1) as usize).sum()
}

fn main() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day11/day11.txt").trim())
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day11/day11.txt").trim())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(include_str!("../../inputs/day11/day11_test.txt").trim()),
            3545
        );
    }

    #[test]
    fn part2_examples() {
        assert_eq!(
            part2(include_str!("../../inputs/day11/day11_test.txt").trim()),
            40
        );
    }
}
