use std::{
    collections::{BinaryHeap, HashSet},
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
                }
            }
        }
        score *= steps;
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
