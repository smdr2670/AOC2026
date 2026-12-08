fn part1(seed: &str, password_start: usize, password_length: usize) -> String {
    let mut v: Vec<u8> = seed.bytes().into_iter().collect();

    let mut cursor_idx = 0;
    let mut current_length = v.len();
    while password_start + password_length > current_length {
        v.extend_from_within(cursor_idx..2 * cursor_idx + 1);
        v[current_length..].reverse();
        cursor_idx += 1;
        current_length = v.len();
    }

    String::from_utf8(
        v.iter()
            .skip(password_start - 1)
            .take(password_length)
            .copied()
            .collect::<Vec<_>>(),
    )
    .expect("Invalid UTF-8")
}

fn part2() -> String {
    todo!()
}

fn main() {
    println!("Part 1: {}", part1("cthspkfg", 1402, 16));
    println!("Part 1: {}", part1("cthspkfg", 100000000000000 + 1402, 16));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let seed = "abcde";
        let password_start = 60;
        let password_length = 8;
        assert_eq!(part1(&seed, password_start, password_length), "dceacbed");
    }

    #[test]
    fn part2_examples() {}
}
