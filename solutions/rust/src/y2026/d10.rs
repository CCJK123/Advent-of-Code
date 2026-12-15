use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    error::Error,
};

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let regions = input.lines().collect::<Vec<_>>();
    let regions = regions
        .split(|s| s.is_empty())
        .map(|a| {
            let robot_count = a[1].split('@').count() - 1;
            assert_eq!((a[0].len() - 1) % robot_count, 0);
            let grid_len = (a[0].len() - 1) / robot_count - 1;
            assert_eq!(grid_len + 2, a.len());
            let mut subregions = Vec::new();
            for i in 0..robot_count {
                let grid = a[1..grid_len + 1]
                    .iter()
                    .map(|row| {
                        row[1 + (grid_len + 1) * i..(grid_len + 1) * (i + 1)]
                            .chars()
                            .map(|c| match c {
                                '.' => Tile::Path,
                                '#' => Tile::Crystal,
                                '@' => Tile::Robot,
                                'S' => Tile::Shelter,
                                _ => panic!(),
                            })
                            .collect()
                    })
                    .collect::<Vec<Vec<_>>>();
                subregions.push(grid);
            }
            subregions
        })
        .collect::<Vec<Vec<_>>>();

    // Part 1
    let mut score = 1;
    for subregion in regions.iter() {
        let mut steps = 0;
        for grid in subregion {
            // Use A* to get shortest distance
            // (decided to try implementing A* since it's been a while since I've done it by hand)
            assert_eq!(grid[0][0], Tile::Robot);
            assert_eq!(grid[grid.len() - 1][grid.len() - 1], Tile::Shelter);
            let get_heuristic = |(x, y)| grid.len() * 2 - x - y - 2;
            let mut visited = HashSet::new();
            let mut priority_queue = BinaryHeap::from([TilePriority {
                priority: get_heuristic((0, 0)),
                distance: 0,
                coords: (0, 0),
            }]);
            while let Some(TilePriority {
                priority: _,
                distance,
                coords: coords @ (x, y),
            }) = priority_queue.pop()
            {
                if visited.contains(&coords) {
                    // Lazy deletion of outdated p-queue elements
                    continue;
                }
                let neighbours = [
                    (x > 0).then(|| (x - 1, y)),
                    (y > 0).then(|| (x, y - 1)),
                    (x < grid.len() - 1).then(|| (x + 1, y)),
                    (y < grid.len() - 1).then(|| (x, y + 1)),
                ]
                .into_iter()
                .flatten()
                .filter(|neighbour_coords @ &(nx, ny)| {
                    !visited.contains(neighbour_coords) && grid[nx][ny] != Tile::Crystal
                });
                for neighbour_coords in neighbours {
                    priority_queue.push(TilePriority {
                        priority: distance + get_heuristic(neighbour_coords),
                        distance: distance + 1,
                        coords: neighbour_coords,
                    });
                }
                visited.insert(coords);
                if get_heuristic(coords) == 0 {
                    steps += distance;
                    break;
                }
            }
        }
        score *= steps;
    }
    outputs.push(score);

    // Part 2
    let mut score = 1;
    for subregion in regions.iter() {
        // Do A* search on collective state instead of individual tile coords
        let mut heuristic_cache = vec![HashMap::<(_, _), _>::new(); subregion.len()];
        for (i, grid) in subregion.iter().enumerate() {
            // Precompute exact distances to shelter via flood fill
            let mut steps = 0;
            let mut visited = HashSet::new();
            let mut current_coords_vec = vec![(subregion[0].len() - 1, subregion[0].len() - 1)];
            while current_coords_vec.len() != 0 {
                let mut next_coords_vec = vec![];
                for &coords in current_coords_vec.iter() {
                    visited.insert(coords);
                    heuristic_cache[i].insert(coords, steps);
                    let neighbour_candidates = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                        .map(|dir| dir.shift(coords, grid));
                    for neighbour_coords in neighbour_candidates {
                        if !visited.contains(&neighbour_coords)
                            && !next_coords_vec.contains(&neighbour_coords)
                        {
                            next_coords_vec.push(neighbour_coords);
                        }
                    }
                }
                current_coords_vec = next_coords_vec;
                steps += 1;
            }
        }
        let get_heuristic = |coords_vec: &Vec<(usize, usize)>| {
            coords_vec
                .iter()
                .enumerate()
                .map(|(i, coords)| heuristic_cache[i][coords])
                // Can't use .sum() cos it'll become an optimistic heuristic (i.e. can potentially reach goal
                // in less steps than the heuristic predicts), which can then result in a non-optimal solutions
                .max()
                .unwrap()
        };
        let mut visited = HashSet::new();
        let mut priority_queue = BinaryHeap::from([StatePriority {
            priority: get_heuristic(&vec![(0, 0); subregion.len()]),
            steps: 0,
            coords_vec: vec![(0, 0); subregion.len()],
        }]);
        while let Some(StatePriority {
            priority: _,
            steps,
            coords_vec,
        }) = priority_queue.pop()
        {
            if visited.contains(&coords_vec) {
                continue;
            }
            let next_states = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .map(|dir| {
                    coords_vec
                        .iter()
                        .enumerate()
                        .map(|(i, &coords)| dir.shift(coords, &subregion[i]))
                        .collect::<Vec<_>>()
                })
                .into_iter()
                .filter(|v| *v != coords_vec);
            for new_coords_vec in next_states {
                priority_queue.push(StatePriority {
                    priority: steps + get_heuristic(&new_coords_vec),
                    steps: steps + 1,
                    coords_vec: new_coords_vec,
                });
            }
            if get_heuristic(&coords_vec) == 0 {
                score *= steps;
                break;
            }
            visited.insert(coords_vec);
        }
    }
    outputs.push(score);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    /// Corresponds to `.`
    Path,
    /// Corresponds to `#`
    Crystal,
    /// Corresponds to `@`
    Robot,
    /// Corresponds to `S`
    Shelter,
}

#[derive(PartialEq, Eq)]
struct TilePriority {
    priority: usize,
    distance: usize,
    coords: (usize, usize),
}

impl Ord for TilePriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority).reverse()
    }
}

impl PartialOrd for TilePriority {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(PartialEq, Eq)]
struct StatePriority {
    priority: usize,
    steps: usize,
    coords_vec: Vec<(usize, usize)>,
}

impl Ord for StatePriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority).reverse()
    }
}

impl PartialOrd for StatePriority {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn shift(&self, coords @ (x, y): (usize, usize), grid: &Vec<Vec<Tile>>) -> (usize, usize) {
        match &self {
            Dir::Up => (x > 0 && grid[x - 1][y] != Tile::Crystal).then(|| (x - 1, y)),
            Dir::Down => {
                (x < grid.len() - 1 && grid[x + 1][y] != Tile::Crystal).then(|| (x + 1, y))
            }
            Dir::Left => (y > 0 && grid[x][y - 1] != Tile::Crystal).then(|| (x, y - 1)),
            Dir::Right => {
                (y < grid.len() - 1 && grid[x][y + 1] != Tile::Crystal).then(|| (x, y + 1))
            }
        }
        .or(Some(coords))
        .unwrap()
    }
}
