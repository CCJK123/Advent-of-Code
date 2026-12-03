use std::{collections::HashMap, error::Error};

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let ids = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0u32) += 1;
    }
    let mut ordered_counts = counts.iter().collect::<Vec<_>>();
    ordered_counts.sort_by_key(|k| k.1);

    // Part 1
    let output = ordered_counts[ordered_counts.len() - 3..]
        .iter()
        .map(|(id, _)| **id)
        .product::<u32>();
    outputs.push(output);

    // Part 2
    let output = ordered_counts[..3]
        .iter()
        .map(|(id, _)| **id)
        .product::<u32>();
    outputs.push(output);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
