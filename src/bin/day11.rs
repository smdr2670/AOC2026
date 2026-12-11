use std::collections::HashSet;

fn parse_operation(text: &str, acc: isize) -> (isize, u8, isize) {
    if text.starts_with("acc") {
        let rhs: isize = text[6..].trim().parse().unwrap();
        match text.bytes().nth(4) {
            Some(b'+') => return (acc, b'+', rhs),
            Some(b'-') => return (acc, b'-', rhs),
            _ => panic!("This really shouldn't happen!"),
        }
    } else {
        // acc is rhs
        let operand_index = text.bytes().len() - 1 - 4;
        let operand = text.bytes().nth(operand_index);
        let lhs: isize = text[0..operand_index - 1].trim().parse().unwrap();
        match operand {
            Some(b'+') => return (lhs, b'+', acc),
            Some(b'-') => return (lhs, b'-', acc),
            _ => panic!("This really shouldn't happen!"),
        }
    }
}

fn parse_condition(text: &str) -> (u8, isize) {
    //println!("{text}");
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
        let (lhs, operand, rhs) = parse_operation(operation_str.trim(), acc);
        let (comp, comp_num) = parse_condition(condition_block_str.trim());

        match comp {
            b'>' => {
                if acc > comp_num {
                    if operand == b'+' {
                        return lhs + rhs;
                    } else {
                        return lhs - rhs;
                    }
                } else {
                    return acc;
                }
            }
            b'<' => {
                if acc < comp_num {
                    if operand == b'+' {
                        return lhs + rhs;
                    } else {
                        return lhs - rhs;
                    }
                } else {
                    return acc;
                }
            }
            _ => panic!(),
        }
    }

    // normal op
    let (lhs, operand, rhs) = parse_operation(skipped, acc);
    if operand == b'+' {
        return lhs + rhs;
    } else {
        return lhs - rhs;
    }
}

// Part 2

fn reverse_normal_operation(text: &str, acc: isize) -> isize {
    // acc is lhs
    if text.starts_with("acc") {
        let rhs: isize = text[6..].trim().parse().unwrap();
        match text.bytes().nth(4) {
            Some(b'+') => return acc - rhs,
            Some(b'-') => return acc + rhs,
            _ => panic!("This really shouldn't happen!"),
        }
    } else {
        // acc is rhs
        let operand_index = text.bytes().len() - 1 - 4;
        let operand = text.bytes().nth(operand_index);
        let lhs: isize = text[0..operand_index - 1].trim().parse().unwrap();
        match operand {
            Some(b'+') => return acc - lhs,
            Some(b'-') => return lhs - acc,
            _ => panic!("This really shouldn't happen!"),
        }
    }
}

fn reverse_instruction(target_acc: isize, instruction: &str) -> Vec<isize> {
    let skipped = &instruction[5..].trim();
    let mut result = Vec::new();
    if let Some((operation_str, condition_block_str)) = skipped.split_once("if") {
        let operation_str = operation_str.trim();
        let (comp, comp_num) = parse_condition(condition_block_str.trim());

        // unfold instruction and check if valid
        match comp {
            b'>' => {
                // Case 1: Condition was NOT met (acc stayed unchanged)
                if target_acc <= comp_num {
                    result.push(target_acc);
                }
                // Case 2: Condition was met
                let new_acc = reverse_normal_operation(operation_str, target_acc);
                if new_acc > comp_num {
                    result.push(new_acc);
                }
            }
            b'<' => {
                // Case 1: Condition was NOT met
                if target_acc >= comp_num {
                    result.push(target_acc);
                }
                // Case 2: Condition was met
                let new_acc = reverse_normal_operation(operation_str, target_acc);
                if new_acc < comp_num {
                    result.push(new_acc);
                }
            }
            _ => panic!(),
        }
        return result;
    } else {
        // reverse normal op
        vec![reverse_normal_operation(skipped, target_acc)]
    }
}

fn part1(instructions: &str) -> isize {
    let mut acc = 2026;
    for instruction in instructions.lines() {
        acc = parse_instruction(acc, instruction);
    }
    acc
}

fn part2(instructions: &str) -> usize {
    let mut current_states = HashSet::from([2026]);

    for instruction in instructions
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .rev()
    {
        let mut next_states = HashSet::new();

        for acc in current_states {
            for prev_acc in reverse_instruction(acc, instruction) {
                next_states.insert(prev_acc);
            }
        }

        let ll = next_states.len();
        println!("{instruction} - possible states: {ll}");

        current_states = next_states;

        // Early exit if no valid path exists
        if current_states.is_empty() {
            break;
        }
    }
    current_states.len()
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
