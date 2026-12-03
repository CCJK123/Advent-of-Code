use std::{collections::HashMap, error::Error};

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let waypoints = "roygbv";

    // Part 1
    let mut distance = 0;
    let mut previous_index = 0;
    for p in input.chars() {
        let current_index = waypoints.find(p).unwrap();
        let relative_dist = 6 + current_index - previous_index;
        distance += if relative_dist <= 6 {
            relative_dist
        } else {
            relative_dist - 6
        };
        previous_index = current_index;
    }
    outputs.push(distance);

    // Part 2
    let mut counts = HashMap::new();
    for p in input.chars() {
        *counts.entry(p).or_insert(0) += 1
    }
    // We can arrange the waypoints in the order `r...rv...vb...bg...gy...yo...o` to maximise distance
    let reverse_waypoints = "rvbgyo";
    let missing_waypoint_count = 6 - counts.len();
    let distance = 6 * counts.values().map(|x| x - 1).sum::<usize>() // Same-waypoint-colour jumps (e.g. v->v)
        + 6 // Additional first r->r jump
        + 5 * (5 - missing_waypoint_count) // Consecutive-waypoint-colour jumps (e.g. r->v)
        - missing_waypoint_count // Correct for if certain waypoints colours aren't present
        + (5 - counts.keys().map(|p| reverse_waypoints.find(*p).unwrap()).max().unwrap()); // Correct for if `o` is not last waypoint reached
    outputs.push(distance);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
