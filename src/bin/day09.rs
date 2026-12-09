const N: u8 = 0b0001;
const E: u8 = 0b0010;
const S: u8 = 0b0100;
const W: u8 = 0b1000;

const VALID_TILES: &[u8] = &[
    N | S, // | is a vertical trace
    E | W, // - is a horizontal trace
    N | E, // L connects to the tile above it and the tile to the right
    N | W, // J connects to the tile above it and the tile to the left
    S | E, // F connects to the tile below it and the tile to the right.
    S | W, // 7 connects to the tile below it and the tile to the left.
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeState {
    Required,  // Neigbour has a connection to us -> we Need to connect
    Forbidden, // Neighbor has no connection or out of bounds -> we cant have one
    Unknown,   //
}

// check neigbors
fn check(
    grid: &[Vec<Option<u8>>],
    rows: usize,
    cols: usize,
    nr: Option<usize>,
    nc: Option<usize>,
    opp_dir: u8,
) -> EdgeState {
    match (nr, nc) {
        (Some(row), Some(column)) if row < rows && column < cols => match grid[row][column] {
            Some(tile) => {
                if (tile & opp_dir) != 0 {
                    EdgeState::Required
                } else {
                    EdgeState::Forbidden
                }
            }
            None => EdgeState::Unknown,
        },
        // Out of bounds
        _ => EdgeState::Forbidden,
    }
}

fn get_neighbor_constraints(grid: &[Vec<Option<u8>>], row: usize, column: usize) -> [EdgeState; 4] {
    let rows = grid.len();
    let cols = grid[0].len();

    [
        check(grid, rows, cols, row.checked_sub(1), Some(column), S),
        check(grid, rows, cols, Some(row), column.checked_add(1), W),
        check(grid, rows, cols, row.checked_add(1), Some(column), N),
        check(grid, rows, cols, Some(row), column.checked_sub(1), E),
    ]
}

fn solve_part1(grid: &mut Vec<Vec<Option<u8>>>) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();
    let dirs = [N, E, S, W];

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                // Check if solved already
                if grid[r][c].is_some() {
                    continue;
                }

                let constraints = get_neighbor_constraints(grid, r, c);

                // filter all valid tiles which does not contratict with neighbors
                let mut candidates = VALID_TILES.iter().copied().filter(|&tile| {
                    dirs.iter().zip(constraints.iter()).all(|(&dir, &state)| {
                        let has_edge = (tile & dir) != 0;
                        match state {
                            EdgeState::Required => has_edge,
                            EdgeState::Forbidden => !has_edge,
                            EdgeState::Unknown => true,
                        }
                    })
                });

                // Check if ONLY one candidate remains
                if let Some(first) = candidates.next() {
                    if candidates.next().is_none() {
                        grid[r][c] = Some(first);
                        changed = true;
                    }
                }
            }
        }

        // nothing changed -> fixing board complete
        if !changed {
            break;
        }
    }
    printing_time(grid)
}

fn printing_time(grid: &Vec<Vec<Option<u8>>>) -> usize {
    const NS: u8 = N | S;
    const EW: u8 = E | W;
    const SE: u8 = S | E;
    const SW: u8 = S | W;
    const NE: u8 = N | E;
    const NW: u8 = N | W;

    let mut score: usize = 0;
    for (x, line) in grid.iter().enumerate() {
        let f: usize = line
            .iter()
            .enumerate()
            .map(|(y, g)| {
                (1 + y * 1000 + x)
                    * match *g {
                        Some(NS) => 2,
                        Some(EW) => 3,
                        Some(SE) => 5,
                        Some(SW) => 7,
                        Some(NE) => 11,
                        Some(NW) => 13,
                        _ => 0,
                    }
            })
            .sum();
        score += f;
    }
    score
}

fn part1(circuit_board: &str) -> usize {
    let mut grid: Vec<Vec<Option<u8>>> = circuit_board
        .lines()
        .map(|line| line.chars().map(parse_tile).collect())
        .collect();
    solve_part1(&mut grid)
}

fn part2(circuit_board: &str) -> usize {
    todo!()
}

fn parse_tile(ch: char) -> Option<u8> {
    match ch {
        '#' => Some(0), // Obstruction: solved, 0 connections
        '.' => None,    // Unknown cell to be solved
        '|' => Some(N | S),
        '-' => Some(E | W),
        'L' => Some(N | E),
        'J' => Some(N | W),
        'F' => Some(S | E),
        '7' => Some(S | W),
        _ => panic!("Unexpected character in input: {}", ch),
    }
}

fn main() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day09/day09.txt").trim())
    );
    //println!("Part 2: {}", part2("cthspkfg"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(include_str!("../../inputs/day09/day09_test.txt").trim()),
            1853455
        );
        assert_eq!(
            part1(include_str!("../../inputs/day09/day09_test2.txt").trim()),
            50104
        );
        assert_eq!(
            part1(include_str!("../../inputs/day09/day09_test3.txt").trim()),
            290521
        );
    }

    #[test]
    fn part2_examples() {}
}
