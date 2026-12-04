use std::error::Error;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let barcodes = input
        .lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<_>>>();

    // Part 1
    let mut total = 0;
    for barcode in barcodes.iter() {
        let mut length = 1;
        loop {
            let mut solution = vec!['?'; length];
            let mut solution_works = true;
            for i in 0..barcode.len() {
                // Populate solution
                if solution[i % length] == '?' {
                    solution[i % length] = barcode[i];
                }
                // Reject invalid solution
                if barcode[i] != '?' && solution[i % length] != barcode[i] {
                    solution_works = false;
                    break;
                }
            }
            if solution_works {
                break;
            }
            length += 1;
        }
        total += length
    }
    outputs.push(total);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
