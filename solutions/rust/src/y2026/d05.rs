use regex::Regex;
use std::error::Error;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let step_regexes = [
        r"^\[(\d+)\]$",
        r"^\[\*(\d+)\]$",
        r"^\[/(\d+)\]$",
        r"^\[(\d)->(\d)\]$",
        r"^\[oct\]$",
        r"^\[bksp\]$",
    ]
    .map(|s| Regex::new(s).unwrap());
    let steps = input
        .split(" ")
        .map(|step_str| match step_str {
            _ if let Some(caps) = step_regexes[0].captures(step_str) => {
                Buttons::Append(caps[1].parse().unwrap())
            }
            _ if let Some(caps) = step_regexes[1].captures(step_str) => {
                Buttons::Multiply(caps[1].parse().unwrap())
            }
            _ if let Some(caps) = step_regexes[2].captures(step_str) => {
                Buttons::Divide(caps[1].parse().unwrap())
            }
            _ if let Some(caps) = step_regexes[3].captures(step_str) => {
                Buttons::Replace(caps[1].to_owned(), caps[2].to_owned())
            }
            _ if let Some(_) = step_regexes[4].captures(step_str) => Buttons::ToOctal,
            _ if let Some(_) = step_regexes[5].captures(step_str) => Buttons::Backspace,
            _ => panic!(),
        })
        .collect::<Vec<_>>();

    // Part 1
    let mut numbers = vec![0];
    for _pass in 0..3 {
        for number in numbers.clone().iter() {
            for step in steps.iter() {
                let new_number = apply_step(number, step);
                if !numbers.contains(&new_number) {
                    numbers.push(new_number);
                };
            }
        }
    }
    outputs.push(numbers.iter().sum::<u32>());

    // Part 2
    let mut unchecked_numbers = vec![0];
    let mut checked_numbers = vec![];
    while unchecked_numbers.len() != 0 {
        let old_unchecked_numbers = unchecked_numbers.drain(..).collect::<Vec<_>>();
        checked_numbers.extend(&old_unchecked_numbers);
        for number in old_unchecked_numbers {
            for step in steps.iter() {
                let new_number = apply_step(&number, step);
                if (new_number != 0 && new_number.ilog10() < 4)
                    && !checked_numbers.contains(&new_number)
                    && !unchecked_numbers.contains(&new_number)
                {
                    unchecked_numbers.push(new_number);
                };
            }
        }
    }
    outputs.push(checked_numbers.iter().sum::<u32>());

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

enum Buttons {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    ToOctal,
    Backspace,
}

fn apply_step(number: &u32, step: &Buttons) -> u32 {
    match step {
        Buttons::Append(n) => 10u32.pow(n.ilog10() + 1) * number + n,
        Buttons::Multiply(n) => number * n,
        Buttons::Divide(n) => number / n,
        Buttons::Replace(n, m) => number.to_string().replace(n, m).parse().unwrap(),
        Buttons::ToOctal => 'blk: {
            // Could probably have just used a crate like `convert_base` but decided to try implementing myself
            if *number == 0 {
                break 'blk 0;
            }
            let mut base10_number = *number;
            let mut base8_number_string = String::new();
            while base10_number != 0 {
                base8_number_string.insert_str(0, &(base10_number % 8).to_string());
                base10_number /= 8;
            }
            base8_number_string.parse().unwrap()
        }
        Buttons::Backspace => number / 10,
    }
}
