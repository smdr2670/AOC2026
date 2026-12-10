use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, 1), (0, -1)];

fn get_neighbours(maze: &[Vec<u8>], selected_node: (usize, usize)) -> Vec<(usize, usize)> {
    let (row, col) = selected_node;

    DIRECTIONS
        .into_iter()
        .filter_map(|(dr, dc)| {
            let new_row = row.checked_add_signed(dr)?;
            let new_col = col.checked_add_signed(dc)?;
            (maze[new_row][new_col] != b'#').then_some((new_row, new_col))
        })
        .collect()
}

fn shortest_path(maze: &[Vec<u8>], start_node: (usize, usize)) -> Option<usize> {
    let mut frontier: VecDeque<((usize, usize), usize)> = VecDeque::new();
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    frontier.push_back((start_node, 0));
    visited.insert(start_node);

    while let Some((current, dist)) = frontier.pop_front() {
        let (row, col) = current;

        if maze[row][col] == b'S' {
            return Some(dist);
        }

        for neighbor in get_neighbours(maze, current) {
            if visited.insert(neighbor) {
                frontier.push_back((neighbor, dist + 1));
            }
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct RobotState {
    positions: Vec<(usize, usize)>,
}

impl RobotState {
    fn is_solved(&self, maze: &[Vec<u8>]) -> bool {
        self.positions
            .iter()
            .all(|(row, col)| maze[*row][*col] == b'S')
    }

    fn step(&self, dir: Direction, maze: &[Vec<u8>]) -> Option<RobotState> {
        let (dr, dc): (isize, isize) = match dir {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        };

        let mut new_positions = Vec::with_capacity(self.positions.len());

        let mut can_at_least_one_robot_move = false;
        for &(row, col) in &self.positions {
            let new_row = row.checked_add_signed(dr)?;
            let new_col = col.checked_add_signed(dc)?;

            if maze[new_row][new_col] == b'#' {
                new_positions.push((row, col)); // bot pushed against wall - robot stays at position
            } else {
                new_positions.push((new_row, new_col));
                can_at_least_one_robot_move = true;
            }
        }

        if can_at_least_one_robot_move {
            Some(RobotState {
                positions: new_positions,
            })
        } else {
            None
        }
    }

    fn heuristic(&self, dist_map: &[Vec<usize>]) -> usize {
        self.positions
            .iter()
            .map(|&(r, c)| dist_map[r][c])
            .max()
            .unwrap_or(0)
    }
}

#[derive(PartialEq, Eq)]
struct Node {
    f_cost: usize,
    g_cost: usize,
    state: RobotState,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // Flip ordering so BinaryHeap behaves as a min-heap on f_cost
        other
            .f_cost
            .cmp(&self.f_cost)
            .then_with(|| self.g_cost.cmp(&other.g_cost))
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn build_dist_map(maze: &[Vec<u8>]) -> Vec<Vec<usize>> {
    let height = maze.len();
    let width = maze[0].len();
    let mut dist_map = vec![vec![usize::MAX; width]; height];
    let mut queue = VecDeque::new();

    for (r, row) in maze.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'S' {
                dist_map[r][c] = 0;
                queue.push_back((r, c));
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        let next_dist = dist_map[r][c] + 1;

        for (dr, dc) in DIRECTIONS {
            if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                if nr < height && nc < width && maze[nr][nc] != b'#' {
                    if dist_map[nr][nc] == usize::MAX {
                        dist_map[nr][nc] = next_dist;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
    }

    dist_map
}

fn all_robots_at_once(maze: &[Vec<u8>], start_state: RobotState) -> Option<usize> {
    let dist_map = build_dist_map(maze);
    let start_h = start_state.heuristic(&dist_map);

    // Early exit if any robot cannot reach a target at all
    if start_h == usize::MAX {
        return None;
    }

    let mut frontier = BinaryHeap::new();
    let mut best_g: HashMap<RobotState, usize> = HashMap::new();

    best_g.insert(start_state.clone(), 0);
    frontier.push(Node {
        f_cost: start_h,
        g_cost: 0,
        state: start_state,
    });

    while let Some(Node {
        f_cost: _,
        g_cost,
        state,
    }) = frontier.pop()
    {
        if g_cost > *best_g.get(&state).unwrap_or(&usize::MAX) {
            continue;
        }

        if state.is_solved(maze) {
            return Some(g_cost);
        }

        for dir in Direction::ALL {
            if let Some(next_state) = state.step(dir, maze) {
                let next_g = g_cost + 1;

                if next_g < *best_g.get(&next_state).unwrap_or(&usize::MAX) {
                    let h = next_state.heuristic(&dist_map);
                    if h != usize::MAX {
                        best_g.insert(next_state.clone(), next_g);
                        frontier.push(Node {
                            f_cost: next_g + h,
                            g_cost: next_g,
                            state: next_state,
                        });
                    }
                }
            }
        }
    }

    None
}

fn parse_grids(input: &str) -> Vec<String> {
    let clean_input = input.trim_start_matches(|c: char| c != '#');

    let mut grids = Vec::new();
    let mut current = Vec::new();

    for line in clean_input.lines() {
        if line.trim().is_empty() {
            // Blank line reached: save the finished grid
            if !current.is_empty() {
                grids.push(current.join("\n"));
                current.clear();
            }
        } else {
            current.push(line);
        }
    }

    if !current.is_empty() {
        grids.push(current.join("\n"));
    }

    grids
}

fn part1(maze: &str) -> usize {
    let mazes = parse_grids(maze);

    mazes
        .iter()
        .map(|maze| {
            let region: Vec<Vec<u8>> = maze
                .lines()
                .map(|line| line.chars().map(|c| c as u8).collect())
                .collect();

            let start_indices: Vec<usize> = region[1]
                .iter()
                .enumerate()
                .filter_map(|(index, &val)| (val == b'@').then_some(index))
                .collect();

            start_indices
                .iter()
                .map(|rob| shortest_path(&region, (1, *rob)).unwrap_or(0))
                .sum::<usize>()
        })
        .product()
}

fn part2(maze: &str) -> usize {
    let mazes = parse_grids(maze);

    mazes
        .iter()
        .map(|maze| {
            let region: Vec<Vec<u8>> = maze
                .lines()
                .map(|line| line.chars().map(|c| c as u8).collect())
                .collect();

            let start_indices: Vec<(usize, usize)> = region[1]
                .iter()
                .enumerate()
                .filter_map(|(index, &val)| (val == b'@').then_some((1, index)))
                .collect();

            all_robots_at_once(
                &region,
                RobotState {
                    positions: start_indices,
                },
            )
            .unwrap_or(0)
        })
        .product()
}

fn main() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day10/day10.txt").trim())
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day10/day10.txt").trim())
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(include_str!("../../inputs/day10/day10_test.txt").trim()),
            48384
        );
    }

    #[test]
    fn part2_examples() {
        assert_eq!(
            part2(include_str!("../../inputs/day10/day10_test.txt").trim()),
            21 * 16 * 34
        );
    }
}
