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
        total += get_length(barcode);
    }
    outputs.push(total);

    // Part 2
    let barcode = input.lines().flat_map(str::chars).collect::<Vec<_>>();
    outputs.push(get_length(&barcode));

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

fn get_length(barcode: &Vec<char>) -> usize {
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
    length
}
