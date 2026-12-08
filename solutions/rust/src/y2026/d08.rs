use std::error::Error;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let mut temp = input.lines();
    let (seed, pw_start, pw_length) = (
        temp.next().unwrap()[6..].to_owned(),
        temp.next().unwrap()[16..].parse::<usize>().unwrap(),
        temp.next().unwrap()[17..].parse::<usize>().unwrap(),
    );

    // Part 1
    let mut long_string = seed.clone();
    let mut step_no = 0;
    while long_string.len() < pw_start + pw_length - 1 {
        long_string += &long_string[step_no..=(2 * step_no)]
            .chars()
            .rev()
            .collect::<String>();
        step_no += 1;
    }
    let pw = &long_string[(pw_start - 1)..(pw_start - 1 + pw_length)];
    outputs.push(pw);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}
