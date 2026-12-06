use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

use itertools::Itertools;
use nalgebra::{matrix, Affine2, Matrix3, Point2, Vector3};

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let pairs = input
        .lines()
        .flat_map(|s| {
            let mut connections = s.split("-");
            let i = connections.next().unwrap();
            connections.next().unwrap().split(",").map(move |j| (i, j))
        })
        .collect::<Vec<_>>();
    let mut adjacency_list = HashMap::new();
    for (i, j) in pairs {
        adjacency_list.entry(i).or_insert(Vec::new()).push(j);
        adjacency_list.entry(j).or_insert(Vec::new()).push(i);
    }
    let grid_size = adjacency_list.values().filter(|v| v.len() == 3).count() / 4 + 2; // Non-corner edge length + 2 corners

    // Part 1
    /*
     * Can use no. of connections to determine if a light is on a corner/edge of the grid
     * Then can determine grid size, and traverse diagonally from a corner to the center of the grid
     */
    let traversals = (grid_size - 1) / 2;
    let mut current_id = adjacency_list // Use one of the corners as a starting point
        .iter()
        .find_map(|(k, v)| (v.len() == 2).then(|| k))
        .unwrap();
    let mut shared_lights = vec![];
    for _ in 0..traversals {
        shared_lights = adjacency_list[current_id]
            .iter()
            .filter(|id| !shared_lights.contains(id))
            .collect();
        assert!(shared_lights.len() == 2);
        current_id = adjacency_list
            .iter()
            .find_map(|(k, v)| {
                (k != current_id && shared_lights.iter().all(|x| v.contains(x))).then(|| k)
            })
            .unwrap();
    }
    outputs.push(*current_id);

    // Part 2
    // Reconstruct grid to get grid coords of lights 1, 2, 3, and 2026
    let mut grid = vec![vec![None; grid_size]; grid_size];
    let mut populated_ids = HashSet::new();
    let mut grid_coords = Matrix3::zeros();
    let mut grid_coords_to_translate = Point2::origin();
    grid[0][0] = adjacency_list
        .iter()
        .find_map(|(k, v)| (v.len() == 2).then(|| k));
    populated_ids.insert(grid[0][0].unwrap());
    for i in 0..grid_size {
        for j in 0..grid_size {
            // Populate grid
            if !(i == 0 && j == 0) {
                grid[i][j] = adjacency_list.iter().find_map(|(k, v)| {
                    (!populated_ids.contains(k)
                        && (i == 0 || v.contains(grid[i - 1][j].unwrap()))
                        && (j == 0 || v.contains(grid[i][j - 1].unwrap()))
                        && ((i != 0 && j != 0) || v.len() <= 3))
                        .then(|| k)
                });
                populated_ids.insert(grid[i][j].unwrap());
            }
            // Save grid coords of select IDs once found
            if let Some((k, _)) = ["1", "2", "3"]
                .iter()
                .find_position(|&x| x == grid[i][j].unwrap())
            {
                grid_coords.set_column(k, &Vector3::new(i, j, 1).cast::<f32>());
            } else if *grid[i][j].unwrap() == "2026" {
                grid_coords_to_translate = Point2::new(i, j).cast::<f32>();
            }
        }
    }
    assert!(grid.iter().flatten().all(Option::is_some));
    // Translate from grid coords to actual coords
    // (couldn't be bothered with implementing the linear algebra code myself so used a crate instead)
    let actual_coords = matrix![
        47, 29, 56;
        30, 59, 35;
        1, 1, 1
    ]
    .cast::<f32>();
    let transformation = // Affine transformation needed since origin not guaranteed to be preserved (i.e. translation possible)
        Affine2::from_matrix_unchecked(actual_coords * grid_coords.try_inverse().unwrap());
    let translated_actual_coords = transformation.transform_point(&grid_coords_to_translate);
    let translated_actual_coords_string = format!(
        "{},{}",
        translated_actual_coords.x.round(),
        translated_actual_coords.y.round()
    );
    outputs.push(&translated_actual_coords_string);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
