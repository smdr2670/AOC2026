use std::collections::{HashMap, VecDeque};

fn part1(maze: &str) -> usize {
    // parse adjancent list
    let mut adjacent_list: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in maze.lines() {
        if let Some((node_str, neighbours_str)) = line.split_once('-') {
            let node = node_str.parse::<u32>().unwrap();
            for n_str in neighbours_str.split(',') {
                if let Ok(neighbor) = n_str.trim().parse::<u32>() {
                    adjacent_list.entry(node).or_default().push(neighbor);
                    adjacent_list.entry(neighbor).or_default().push(node); // <-- Reverse edge!
                }
            }
        }
    }

    // BFS
    let max_node = *adjacent_list.keys().max().unwrap_or(&0) as usize;
    let mut eccentricities: HashMap<u32, u32> = HashMap::new();

    for &start_node in adjacent_list.keys() {
        let mut distance: Vec<Option<u32>> = vec![None; max_node + 1];
        distance[start_node as usize] = Some(0);
        let mut queue = VecDeque::from([start_node]);

        while let Some(current) = queue.pop_front() {
            if let Some(neighbors) = adjacent_list.get(&current) {
                for &neighbor in neighbors {
                    if distance[neighbor as usize].is_none() {
                        distance[neighbor as usize] = Some(distance[current as usize].unwrap() + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        // Eccentricity of the node (flatten ignores all None values)
        if let Some(max_dist) = distance.into_iter().flatten().max() {
            eccentricities.insert(start_node, max_dist);
        }
    }

    // min radius
    if let Some(&radius) = eccentricities.values().min() {
        let centers: Vec<_> = eccentricities
            .into_iter()
            .filter_map(|(node, ecc)| if ecc == radius { Some(node) } else { None })
            .collect();
        return *centers.first().unwrap() as usize;
    }
    0
}

fn part2(maze: &str) -> usize {
    todo!()
}

fn main() {
    let maze = include_str!("../../inputs/day06/day06.txt").trim();
    println!("Part 1: {}", part1(maze));
    //println!("Part 2: {}", part2(maze));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        let maze = include_str!("../../inputs/day06/day06_test.txt").trim();
        assert_eq!(part1(maze), 6);
    }

    #[test]
    fn part2_examples() {}
}
