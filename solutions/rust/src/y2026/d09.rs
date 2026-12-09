use std::{collections::VecDeque, error::Error};

use itertools::Itertools;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let grid = input
        .lines()
        .map(|s| {
            s.chars()
                .map(|c| match c {
                    '#' => None,
                    '.' => Some(Trace::Damaged),
                    '|' => Some(Trace::NS),
                    '-' => Some(Trace::EW),
                    'F' => Some(Trace::SE),
                    '7' => Some(Trace::SW),
                    'L' => Some(Trace::NE),
                    'J' => Some(Trace::NW),
                    _ => panic!(),
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    assert_eq!(grid.len(), grid[0].len());

    // Part 1
    // Initialise grid
    let mut grid_mut = grid.clone();
    let mut fixed_edges = (0..grid.len() + 1)
        .map(|i| {
            (0..grid.len() + 1)
                .map(|j| {
                    let top = if i == 0 || i == grid.len() {
                        Some(false)
                    } else {
                        None
                    };
                    let left = if j == 0 || j == grid.len() {
                        Some(false)
                    } else {
                        None
                    };
                    EdgePair { top, left }
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    for coords @ (i, j) in (0..grid.len()).cartesian_product(0..grid.len()) {
        let nsew = match grid[i][j] {
            None => [false, false, false, false],
            Some(Trace::NS) => [true, true, false, false],
            Some(Trace::EW) => [false, false, true, true],
            Some(Trace::SE) => [false, true, true, false],
            Some(Trace::SW) => [false, true, false, true],
            Some(Trace::NE) => [true, false, true, false],
            Some(Trace::NW) => [true, false, false, true],
            Some(Trace::Damaged) => continue,
        };
        set_nsew(coords, nsew, &mut fixed_edges);
    }
    // Fill grid
    let mut candidates = (0..grid.len())
        .cartesian_product(0..grid.len())
        .filter(|&coords @ (i, j)| {
            // Ignore already filled cells
            if grid_mut[i][j] != Some(Trace::Damaged) {
                return false;
            }
            // Get coords w/ exactly 2 fixed connected edges or 2 fixed blocked edges
            let counts = get_nsew(coords, &fixed_edges)
                .iter()
                .fold([0, 0, 0], |mut acc, edge| {
                    acc[match edge {
                        None => 0,
                        Some(false) => 1,
                        Some(true) => 2,
                    }] += 1;
                    acc
                });
            counts[1] == 2 || counts[2] == 2
        })
        .collect::<VecDeque<_>>();
    while let Some(coords @ (x, y)) = candidates.pop_front() {
        let nsew = get_nsew(coords, &fixed_edges);
        let future_candidates = match nsew {
            [Some(true), Some(true), _, _] | [_, _, Some(false), Some(false)] => {
                set_nsew(coords, [true, true, false, false], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::NS);
                ["north", "south"]
            }
            [Some(true), _, Some(true), _] | [_, Some(false), _, Some(false)] => {
                set_nsew(coords, [true, false, true, false], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::NE);
                ["north", "east"]
            }
            [Some(true), _, _, Some(true)] | [_, Some(false), Some(false), _] => {
                set_nsew(coords, [true, false, false, true], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::NW);
                ["north", "west"]
            }
            [_, Some(true), Some(true), _] | [Some(false), _, _, Some(false)] => {
                set_nsew(coords, [false, true, true, false], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::SE);
                ["south", "east"]
            }
            [_, Some(true), _, Some(true)] | [Some(false), _, Some(false), _] => {
                set_nsew(coords, [false, true, false, true], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::SW);
                ["south", "west"]
            }
            [_, _, Some(true), Some(true)] | [Some(false), Some(false), _, _] => {
                set_nsew(coords, [false, false, true, true], &mut fixed_edges);
                grid_mut[x][y] = Some(Trace::EW);
                ["east", "west"]
            }
            _ => continue,
        };
        let future_candidates = if nsew.iter().filter(|&&x| x == Some(false)).count() == 2 {
            // Determined from the 2 fixed blocked edges, consider remaining connected edges
            future_candidates
        } else {
            // Determined from the 2 fixed connected edges, consider remaining blocked edges
            let mut temp = ["north", "south", "east", "west"]
                .into_iter()
                .filter(|x| !future_candidates.contains(x));
            std::array::from_fn(|_| temp.next().unwrap())
        };
        for direction in future_candidates {
            match direction {
                "north" if x > 0 && grid_mut[x - 1][y] == Some(Trace::Damaged) => {
                    candidates.push_back((x - 1, y));
                }
                "south" if x < grid.len() - 1 && grid_mut[x + 1][y] == Some(Trace::Damaged) => {
                    candidates.push_back((x + 1, y));
                }
                "east" if y < grid.len() - 1 && grid_mut[x][y + 1] == Some(Trace::Damaged) => {
                    candidates.push_back((x, y + 1));
                }
                "west" if y > 0 && grid_mut[x][y - 1] == Some(Trace::Damaged) => {
                    candidates.push_back((x, y - 1));
                }
                _ => (),
            }
        }
    }
    // Calculate print duration
    let print_duration = get_print_duration(&grid_mut);
    outputs.push(print_duration);

    // Part 2
    traverse_grid(Dir::West, (0, 1), &mut grid_mut, &mut fixed_edges);
    let print_duration = get_print_duration(&grid_mut);
    outputs.push(print_duration);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

#[derive(Clone, Copy, PartialEq)]
enum Trace {
    Damaged, // .
    NS,      // |
    EW,      // -
    SE,      // F
    SW,      // 7
    NE,      // L
    NW,      // J
}

struct EdgePair {
    /// None        : Not fixed yet
    /// Some(false) : Fixed, cannot connect to edge (i.e. obstruction/wall)
    /// Some(true)  : Fixed, must connect to edge (i.e. adjacent tile has forced connection)
    top: Option<bool>,
    left: Option<bool>,
}

fn set_nsew(
    _coords @ (i, j): (usize, usize),
    nsew: [bool; 4],
    fixed_edges: &mut Vec<Vec<EdgePair>>,
) {
    [
        fixed_edges[i][j].top,
        fixed_edges[i + 1][j].top,
        fixed_edges[i][j + 1].left,
        fixed_edges[i][j].left,
    ] = nsew.map(|b| Some(b));
}

fn set_nsew_opt(
    _coords @ (i, j): (usize, usize),
    nsew: [Option<bool>; 4],
    fixed_edges: &mut Vec<Vec<EdgePair>>,
) {
    [
        fixed_edges[i][j].top,
        fixed_edges[i + 1][j].top,
        fixed_edges[i][j + 1].left,
        fixed_edges[i][j].left,
    ] = nsew;
}

fn get_nsew(
    _coords @ (i, j): (usize, usize),
    fixed_edges: &Vec<Vec<EdgePair>>,
) -> [Option<bool>; 4] {
    [
        fixed_edges[i][j].top,
        fixed_edges[i + 1][j].top,
        fixed_edges[i][j + 1].left,
        fixed_edges[i][j].left,
    ]
}

fn get_print_duration(grid: &Vec<Vec<Option<Trace>>>) -> usize {
    (0..grid.len())
        .cartesian_product(0..grid.len())
        .map(|(x, y)| {
            (1 + x + y * 1000)
                * match grid[x][y] {
                    Some(Trace::NS) => 2,
                    Some(Trace::EW) => 3,
                    Some(Trace::SE) => 5,
                    Some(Trace::SW) => 7,
                    Some(Trace::NE) => 11,
                    Some(Trace::NW) => 13,
                    _ => 0,
                }
        })
        .sum::<usize>()
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    North,
    South,
    East,
    West,
}

impl Dir {
    fn shift(&self, _coords @ (x, y): (usize, usize)) -> (usize, usize) {
        match &self {
            Dir::North => (x - 1, y),
            Dir::South => (x + 1, y),
            Dir::East => (x, y + 1),
            Dir::West => (x, y - 1),
        }
    }
    fn inverse(&self) -> Dir {
        match &self {
            Dir::North => Dir::South,
            Dir::South => Dir::North,
            Dir::East => Dir::West,
            Dir::West => Dir::East,
        }
    }
}

impl TryFrom<usize> for Dir {
    type Error = ();
    fn try_from(x: usize) -> Result<Self, Self::Error> {
        match x {
            0 => Ok(Self::North),
            1 => Ok(Self::South),
            2 => Ok(Self::East),
            3 => Ok(Self::West),
            _ => Err(()),
        }
    }
}

fn traverse_grid(
    previous: Dir,
    coords @ (x, y): (usize, usize),
    grid: &mut Vec<Vec<Option<Trace>>>,
    fixed_edges: &mut Vec<Vec<EdgePair>>,
) -> bool {
    // Loop achieved, check if it spans whole grid
    if coords == (1, 0) {
        return grid.iter().flatten().all(|&x| x != Some(Trace::Damaged));
    }
    // Get possible directions to traverse
    let mut directions = Vec::new();
    let nsew = get_nsew(coords, fixed_edges);
    if let Some(i) = nsew
        .iter()
        .enumerate()
        .position(|(i, &x)| x == Some(true) && Dir::try_from(i).unwrap() != previous)
    {
        // One other fixed connection exists already, direction/trace is forced
        directions.push(Dir::try_from(i).unwrap());
    } else {
        // No fixed connections, add all possible connections
        if previous != Dir::North && nsew[0] == None {
            directions.push(Dir::North);
        }
        if previous != Dir::South && nsew[1] == None {
            directions.push(Dir::South);
        }
        if previous != Dir::East && nsew[2] == None {
            directions.push(Dir::East);
        }
        if previous != Dir::West && nsew[3] == None {
            directions.push(Dir::West);
        }
    }
    // Determine which traversal direction works
    for direction in directions {
        // Set current grid cell assuming given direction
        let mut direction_pair = [&previous, &direction];
        direction_pair.sort();
        let old_grid = grid[x][y];
        let new_trace = match direction_pair {
            [Dir::North, Dir::South] => Trace::NS,
            [Dir::North, Dir::East] => Trace::NE,
            [Dir::North, Dir::West] => Trace::NW,
            [Dir::South, Dir::East] => Trace::SE,
            [Dir::South, Dir::West] => Trace::SW,
            [Dir::East, Dir::West] => Trace::EW,
            _ => panic!(),
        };
        let old_nsew = get_nsew(coords, fixed_edges);
        let new_nsew = match new_trace {
            Trace::NS => [true, true, false, false],
            Trace::EW => [false, false, true, true],
            Trace::SE => [false, true, true, false],
            Trace::SW => [false, true, false, true],
            Trace::NE => [true, false, true, false],
            Trace::NW => [true, false, false, true],
            _ => panic!(),
        };
        grid[x][y] = Some(new_trace);
        set_nsew(coords, new_nsew, fixed_edges);
        // Attempt to traverse in given direction
        let new_coords = direction.shift(coords);
        let success = traverse_grid(direction.inverse(), new_coords, grid, fixed_edges);
        if success {
            // Found loop
            return true;
        } else {
            // Attempted direction didn't result in loop, revert changes
            grid[x][y] = old_grid;
            set_nsew_opt(coords, old_nsew, fixed_edges);
        }
    }
    // All attempted traversal directions failed, backtrack to try alternate direction
    false
}
