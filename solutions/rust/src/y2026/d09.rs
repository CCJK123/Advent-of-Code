use std::{collections::VecDeque, error::Error};

use itertools::Itertools;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let mut grid = input
        .lines()
        .map(|s| {
            s.chars()
                .map(|c| match c {
                    '#' => Cell::Obstruction,
                    '.' => Cell::Trace(Trace::Damaged),
                    '|' => Cell::Trace(Trace::NS),
                    '-' => Cell::Trace(Trace::EW),
                    'F' => Cell::Trace(Trace::SE),
                    '7' => Cell::Trace(Trace::SW),
                    'L' => Cell::Trace(Trace::NE),
                    'J' => Cell::Trace(Trace::NW),
                    _ => panic!(),
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    assert_eq!(grid.len(), grid[0].len());
    let mut fixed_edges = (0..grid.len() + 1) // For Part 1
        .map(|i| {
            (0..grid.len() + 1)
                .map(|j| {
                    let top = if i == 0 || i == grid.len() {
                        Edge::Blockage
                    } else {
                        Edge::NotFixed
                    };
                    let left = if j == 0 || j == grid.len() {
                        Edge::Blockage
                    } else {
                        Edge::NotFixed
                    };
                    EdgePair { top, left }
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    for coords in (0..grid.len()).cartesian_product(0..grid.len()) {
        set_cell(coords, None, &mut grid, &mut fixed_edges);
    }
    let mut loop_ends = (0..grid.len()) // For Part 2
        .map(|i| (0..grid.len()).map(|j| (i, j)).collect())
        .collect::<Vec<Vec<_>>>();
    for (range, direction) in [
        (
            (0..grid.len()).cartesian_product(0..grid.len() - 1),
            Dir::East,
        ),
        (
            (0..grid.len() - 1).cartesian_product(0..grid.len()),
            Dir::South,
        ),
    ] {
        for coords_a @ (x_a, y_a) in range {
            let _coords_b @ (x_b, y_b) = direction.shift(coords_a, loop_ends.len()).unwrap();
            if let Cell::Trace(trace_a) = grid[x_a][y_a]
                && trace_a != Trace::Damaged
                && TryInto::<[Dir; 2]>::try_into(trace_a)
                    .unwrap()
                    .contains(&direction)
                && let Cell::Trace(trace_b) = grid[x_b][y_b]
                && trace_b != Trace::Damaged
                && TryInto::<[Dir; 2]>::try_into(trace_b)
                    .unwrap()
                    .contains(&direction.inverse())
            {
                merge_loop_ends(coords_a, direction, &mut loop_ends);
            }
        }
    }

    // Part 1
    solve_cells_forced_by_neighbours(&mut grid, &mut fixed_edges, &mut loop_ends);
    outputs.push(get_print_duration(&grid));

    // Part 2
    // (apparently the possible inputs for this puzzle make this sufficient for a solution)
    loop {
        let mut changes_made =
            solve_cells_forced_by_neighbours(&mut grid, &mut fixed_edges, &mut loop_ends);
        changes_made |= solve_edges_forced_by_not_forming_smaller_loop(
            &mut grid,
            &mut fixed_edges,
            &mut loop_ends,
        );
        if !changes_made {
            break;
        }
    }
    assert!(
        grid.iter()
            .flatten()
            .all(|cell| !cell.has_incomplete_trace())
    );
    outputs.push(get_print_duration(&grid));

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

// Enums/Structs to more clearly represent the various possible states
#[derive(Clone, Copy, PartialEq)]
enum Trace {
    /// Corresponds to `.`
    Damaged,
    /// Corresponds to `|`
    NS,
    /// Corresponds to `-`
    EW,
    /// Corresponds to `F`
    SE,
    /// Corresponds to `7`
    SW,
    /// Corresponds to `L`
    NE,
    /// Corresponds to `J`
    NW,
    /// For Part 2
    Partial(Dir),
}

#[derive(PartialEq)]
enum Cell {
    Obstruction,
    Trace(Trace),
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    /// Edge is not fixed yet
    NotFixed,
    /// Edge is fixed, cannot connect to edge (i.e. obstruction/wall)
    Blockage,
    /// Edge is fixed, must connect to edge (i.e. adjacent tile has forced connection)
    Connection,
}

struct EdgePair {
    top: Edge,
    left: Edge,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    North,
    South,
    East,
    West,
}

impl Cell {
    fn has_incomplete_trace(&self) -> bool {
        matches!(self, Cell::Trace(Trace::Damaged | Trace::Partial(_)))
    }
}

impl TryFrom<Trace> for [Dir; 2] {
    type Error = ();

    fn try_from(trace: Trace) -> Result<Self, Self::Error> {
        match trace {
            Trace::NS => Ok([Dir::North, Dir::South]),
            Trace::NE => Ok([Dir::North, Dir::East]),
            Trace::NW => Ok([Dir::North, Dir::West]),
            Trace::SE => Ok([Dir::South, Dir::East]),
            Trace::SW => Ok([Dir::South, Dir::West]),
            Trace::EW => Ok([Dir::East, Dir::West]),
            _ => Err(()),
        }
    }
}

impl TryFrom<[Dir; 2]> for Trace {
    type Error = ();

    fn try_from(mut directions: [Dir; 2]) -> Result<Self, Self::Error> {
        directions.sort();
        match directions {
            [Dir::North, Dir::South] => Ok(Trace::NS),
            [Dir::North, Dir::East] => Ok(Trace::NE),
            [Dir::North, Dir::West] => Ok(Trace::NW),
            [Dir::South, Dir::East] => Ok(Trace::SE),
            [Dir::South, Dir::West] => Ok(Trace::SW),
            [Dir::East, Dir::West] => Ok(Trace::EW),
            _ => Err(()),
        }
    }
}

impl Dir {
    fn shift(&self, _coords @ (x, y): (usize, usize), grid_len: usize) -> Option<(usize, usize)> {
        Some(match &self {
            Dir::North => (x.checked_sub(1)?, y),
            Dir::South => (x + 1, y),
            Dir::East => (x, y + 1),
            Dir::West => (x, y.checked_sub(1)?),
        })
        .filter(|&(x, y)| x < grid_len && y < grid_len)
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

// Utilities
fn set_cell(
    _coords @ (x, y): (usize, usize),
    content: Option<Cell>,
    grid: &mut Vec<Vec<Cell>>,
    fixed_edges: &mut Vec<Vec<EdgePair>>,
) {
    let content_ref = content.as_ref().unwrap_or(&grid[x][y]);
    let nsew_edges = match content_ref {
        Cell::Obstruction => [false, false, false, false],
        Cell::Trace(Trace::NS) => [true, true, false, false],
        Cell::Trace(Trace::EW) => [false, false, true, true],
        Cell::Trace(Trace::SE) => [false, true, true, false],
        Cell::Trace(Trace::SW) => [false, true, false, true],
        Cell::Trace(Trace::NE) => [true, false, true, false],
        Cell::Trace(Trace::NW) => [true, false, false, true],
        _ => return,
    };
    [
        fixed_edges[x][y].top,
        fixed_edges[x + 1][y].top,
        fixed_edges[x][y + 1].left,
        fixed_edges[x][y].left,
    ] = nsew_edges.map(|b| if b { Edge::Connection } else { Edge::Blockage });
    if let Some(content) = content {
        grid[x][y] = content;
    }
}

fn get_nsew_edges(_coords @ (x, y): (usize, usize), fixed_edges: &Vec<Vec<EdgePair>>) -> [Edge; 4] {
    [
        fixed_edges[x][y].top,
        fixed_edges[x + 1][y].top,
        fixed_edges[x][y + 1].left,
        fixed_edges[x][y].left,
    ]
}

fn get_print_duration(grid: &Vec<Vec<Cell>>) -> usize {
    (0..grid.len())
        .cartesian_product(0..grid.len())
        .map(|(x, y)| {
            (1 + x + y * 1000)
                * match grid[x][y] {
                    Cell::Trace(Trace::NS) => 2,
                    Cell::Trace(Trace::EW) => 3,
                    Cell::Trace(Trace::SE) => 5,
                    Cell::Trace(Trace::SW) => 7,
                    Cell::Trace(Trace::NE) => 11,
                    Cell::Trace(Trace::NW) => 13,
                    _ => 0,
                }
        })
        .sum::<usize>()
}

fn merge_loop_ends(
    coords_a @ (x_a, y_a): (usize, usize),
    direction: Dir,
    loop_ends: &mut Vec<Vec<(usize, usize)>>,
) {
    let _coords_b @ (x_b, y_b) = direction.shift(coords_a, loop_ends.len()).unwrap();
    // Merge loops by getting tails of each previous loop to point to each other
    // (can ignore middle cos not relevant once tails merged)
    let tail_a @ (x_ta, y_ta) = loop_ends[x_a][y_a];
    let tail_b @ (x_tb, y_tb) = loop_ends[x_b][y_b];
    (loop_ends[x_ta][y_ta], loop_ends[x_tb][y_tb]) = (tail_b, tail_a);
}

// Constraint propagation logic
fn solve_cells_forced_by_neighbours(
    grid: &mut Vec<Vec<Cell>>,
    fixed_edges: &mut Vec<Vec<EdgePair>>,
    loop_ends: &mut Vec<Vec<(usize, usize)>>,
) -> bool {
    // Get initial candidates which fulfil criteria
    let mut candidates = (0..grid.len())
        .cartesian_product(0..grid.len())
        .filter(|&coords @ (x, y)| {
            // Ignore already filled cells
            if !grid[x][y].has_incomplete_trace() {
                return false;
            }
            // Get coords w/ exactly 2 fixed blocked edges or 2 fixed connected edges
            let counts =
                get_nsew_edges(coords, &fixed_edges)
                    .iter()
                    .fold([0, 0, 0], |mut acc, edge| {
                        acc[match edge {
                            Edge::NotFixed => 0,
                            Edge::Blockage => 1,
                            Edge::Connection => 2,
                        }] += 1;
                        acc
                    });
            counts[1] == 2 || counts[2] == 2
        })
        .collect::<VecDeque<_>>();
    if candidates.len() == 0 {
        return false;
    }
    // Fix each possible candidate
    while let Some(coords @ (x, y)) = candidates.pop_front() {
        // Skip candidates which have already been fixed
        if !grid[x][y].has_incomplete_trace() {
            continue;
        }
        // Place trace given neighbouring edges
        let nsew_edges = get_nsew_edges(coords, &fixed_edges);
        let trace_to_place =
            match nsew_edges {
                [Edge::Connection, Edge::Connection, _, _]
                | [_, _, Edge::Blockage, Edge::Blockage] => Trace::NS,
                [Edge::Connection, _, Edge::Connection, _]
                | [_, Edge::Blockage, _, Edge::Blockage] => Trace::NE,
                [Edge::Connection, _, _, Edge::Connection]
                | [_, Edge::Blockage, Edge::Blockage, _] => Trace::NW,
                [_, Edge::Connection, Edge::Connection, _]
                | [Edge::Blockage, _, _, Edge::Blockage] => Trace::SE,
                [_, Edge::Connection, _, Edge::Connection]
                | [Edge::Blockage, _, Edge::Blockage, _] => Trace::SW,
                [_, _, Edge::Connection, Edge::Connection]
                | [Edge::Blockage, Edge::Blockage, _, _] => Trace::EW,
                _ => continue,
            };
        let old_cell_partial_trace_direction = match grid[x][y] {
            Cell::Trace(Trace::Partial(direction)) => Some(direction),
            _ => None,
        };
        set_cell(coords, Some(Cell::Trace(trace_to_place)), grid, fixed_edges);
        // Determine future candidates to consider given newly placed trace
        let future_candidates: [Dir; 2] = trace_to_place.try_into().unwrap();
        for candidate_direction in future_candidates.iter() {
            // Update loop ends (for part 2)
            let _coords_b @ (x_b, y_b) = candidate_direction.shift(coords, grid.len()).unwrap();
            if grid[x_b][y_b] != Cell::Obstruction
                && !grid[x_b][y_b].has_incomplete_trace()
                && old_cell_partial_trace_direction != Some(*candidate_direction)
            {
                merge_loop_ends(coords, *candidate_direction, loop_ends);
            }
        }
        let future_candidates = if nsew_edges.iter().filter(|x| **x == Edge::Blockage).count() == 2
        {
            // Determined from the 2 fixed blocked edges, consider remaining connected edges
            future_candidates
        } else {
            // Determined from the 2 fixed connected edges, consider remaining blocked edges
            let mut temp = [Dir::North, Dir::South, Dir::East, Dir::West]
                .into_iter()
                .filter(|x| !future_candidates.contains(x));
            std::array::from_fn(|_| temp.next().unwrap())
        };
        for direction in future_candidates {
            match direction {
                Dir::North if x > 0 && grid[x - 1][y].has_incomplete_trace() => {
                    candidates.push_back((x - 1, y));
                }
                Dir::South if x < grid.len() - 1 && grid[x + 1][y].has_incomplete_trace() => {
                    candidates.push_back((x + 1, y));
                }
                Dir::East if y < grid.len() - 1 && grid[x][y + 1].has_incomplete_trace() => {
                    candidates.push_back((x, y + 1));
                }
                Dir::West if y > 0 && grid[x][y - 1].has_incomplete_trace() => {
                    candidates.push_back((x, y - 1));
                }
                _ => (),
            }
        }
    }
    true
}

fn solve_edges_forced_by_not_forming_smaller_loop(
    grid: &mut Vec<Vec<Cell>>,
    fixed_edges: &mut Vec<Vec<EdgePair>>,
    loop_ends: &mut Vec<Vec<(usize, usize)>>,
) -> bool {
    let mut changes_made = false;
    // Extend loop ends to form partial traces
    // (guaranteed to not overlap since you run the earlier solver)
    let partial_traces = (0..grid.len())
        .cartesian_product(0..grid.len())
        .filter(|&coords @ (x, y)| {
            let nsew_edges = get_nsew_edges(coords, &fixed_edges);
            let has_lone_connection = nsew_edges
                .iter()
                .filter(|&&edge| edge == Edge::Connection)
                .count()
                == 1;
            if has_lone_connection && !matches!(grid[x][y], Cell::Trace(Trace::Partial(_))) {
                // New partial traces shd be merged with their neighbouring loops
                let direction = match nsew_edges {
                    [Edge::Connection, _, _, _] => Dir::North,
                    [_, Edge::Connection, _, _] => Dir::South,
                    [_, _, Edge::Connection, _] => Dir::East,
                    [_, _, _, Edge::Connection] => Dir::West,
                    _ => panic!(),
                };
                grid[x][y] = Cell::Trace(Trace::Partial(direction));
                merge_loop_ends(coords, direction, loop_ends);
            };
            has_lone_connection
        })
        .collect::<Vec<_>>();
    // Selectively fix given loop membership and adjacency information
    let pair_candidates = partial_traces
        .iter()
        .flat_map(|&_coords @ (x, y)| {
            [
                (x < grid.len() - 1 && matches!(grid[x + 1][y], Cell::Trace(Trace::Partial(_))))
                    .then_some(((x, y), (x + 1, y))),
                (y < grid.len() - 1 && matches!(grid[x][y + 1], Cell::Trace(Trace::Partial(_))))
                    .then_some(((x, y), (x, y + 1))),
            ]
        })
        .flatten();
    for (_coords_a @ (x_a, y_a), coords_b @ (x_b, y_b)) in pair_candidates {
        if loop_ends[x_a][y_a] == coords_b {
            // Same loop, can force blockage
            match (x_b - x_a, y_b - y_a) {
                // Works cos x/y_b >= x/y_a given above generation
                (1, 0) => {
                    // b is south of a
                    fixed_edges[x_b][y_b].top = Edge::Blockage;
                }
                (0, 1) => {
                    // b is east of a
                    fixed_edges[x_b][y_b].left = Edge::Blockage;
                }
                _ => panic!(),
            };
            changes_made = true;
        }
    }
    changes_made
}
