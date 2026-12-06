use std::{collections::HashMap, error::Error};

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

    // Part 1
    /*
     * Can use no. of connections to determine if a light is on a corner/edge of the grid
     * Then can determine grid size, and traverse diagonally from a corner to the center of the grid
     */
    let grid_size = adjacency_list.values().filter(|v| v.len() == 3).count() / 4 + 2; // Non-corner edge length + 2 corners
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
    outputs.push(current_id);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
