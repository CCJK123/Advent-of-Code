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

    // Part 2
    let pw_start = pw_start + 100000000000000;
    let pw = ((pw_start - 1)..(pw_start - 1 + pw_length))
        .map(|i| get_char_from_index(&seed, i))
        .collect::<String>();
    outputs.push(&pw);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

fn get_step_from_index(seed: &String, index: usize) -> usize {
    if index < 5 {
        0
    } else {
        /*
         * For any step n, the indices it populates are the n indices starting from n(n-1)/2 + seed.len()
         * (essentially the triangular number formula but also need to offset base length of 5).
         * Can then solve the inverse by using the quadratic formula to solve n^2 - n - 2(index-seed.len()) = 0.
         * Rounding down to the nearest integer gets us the step number.
         */
        (1 + (1 + 4 * 1 * (2 * (index - seed.len()))).isqrt()) / 2 * 1
    }
}

fn get_min_target_index_of_step(seed: &String, step: usize) -> usize {
    if step == 0 {
        0
    } else {
        (step - 1) * step / 2 + seed.len()
    }
}

fn get_char_from_index(seed: &String, index: usize) -> char {
    if index < seed.len() {
        seed.chars().nth(index).unwrap()
    } else {
        /*
         * Essentially work backwards. Once you know which step added a char, and the char's relative
         * position within the chars added by the step, you can calculate where that char came from.
         * Repeat until you get back to an index within the seed which has known chars.
         */
        let step = get_step_from_index(seed, index);
        let min_target_index = get_min_target_index_of_step(seed, step);
        let offset = index - min_target_index; // +ve offset from min target index = -ve offset from max source index
        let source_index = 2 * step - 2 - offset;
        get_char_from_index(seed, source_index)
    }
}
