use std::error::Error;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let grid = input
        .lines()
        .map(|r| r.chars().collect())
        .collect::<Vec<Vec<_>>>();
    let grid_size = grid.len();

    // Part 1
    let mut count = 0;
    for square_size in 1..grid_size {
        for i in 0..(grid_size - square_size) {
            for j in 0..(grid_size - square_size) {
                if grid[i][j] == '#'
                    && grid[i + square_size][j] == '#'
                    && grid[i][j + square_size] == '#'
                    && grid[i + square_size][j + square_size] == '#'
                {
                    count += 1;
                }
            }
        }
    }
    outputs.push(count);

    // Part 2
    let mut count = 0;
    for square_size in 1..grid_size {
        for i in 0..(grid_size - square_size) {
            for j in 0..(grid_size - square_size) {
                for offset in 0..square_size {
                    if grid[i][j + offset] == '#'
                        && grid[i + square_size - offset][j] == '#'
                        && grid[i + offset][j + square_size] == '#'
                        && grid[i + square_size][j + square_size - offset] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    outputs.push(count);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
