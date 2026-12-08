use std::{collections::HashMap, error::Error};

use regex::Regex;

pub fn run(input: &str) -> Result<Vec<String>, Box<dyn Error>> {
    // Initial setup
    let mut outputs = Vec::new();
    let location_regexes = [
        r"^([A-Z]+) is at (\d+),(\d+)$",
        r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$",
        r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$",
    ]
    .map(|s| Regex::new(s).unwrap());
    let instructions = input
        .lines()
        .map(|s| match s {
            _ if let Some(caps) = location_regexes[0].captures(s) => Instruction::Exact(
                caps[1].to_owned(),
                caps[2].parse().unwrap(),
                caps[3].parse().unwrap(),
            ),
            _ if let Some(caps) = location_regexes[1].captures(s) => Instruction::Relative(
                caps[1].to_owned(),
                caps[2].parse().unwrap(),
                caps[3].parse().unwrap(),
                caps[4].to_owned(),
            ),
            _ if let Some(caps) = location_regexes[2].captures(s) => {
                Instruction::Between(caps[1].to_owned(), caps[2].to_owned(), caps[3].to_owned())
            }
            _ => panic!(),
        })
        .collect::<Vec<_>>();
    let locations = instructions
        .iter()
        .map(|instruction| match instruction {
            Instruction::Exact(s, x, y) => (s.clone(), Location::Exact(*x, *y)),
            Instruction::Relative(s1, x, y, s2) => {
                (s1.clone(), Location::Relative(*x, *y, s2.clone()))
            }
            Instruction::Between(s1, s2, s3) => {
                (s1.clone(), Location::Between(s2.clone(), s3.clone()))
            }
        })
        .collect::<HashMap<_, _>>();

    // Part 1
    let mut locations_cache = HashMap::new();
    let coords = locations["SHOVEL"].get_exact("SHOVEL", &locations, &mut locations_cache);
    let coords_string = format!("{},{}", coords.0, coords.1);
    outputs.push(coords_string);

    // Part 2
    let mut locations_cache = HashMap::new();
    let mut instructions_mut = instructions.iter().cloned().map(Some).collect::<Vec<_>>();
    let coords =
        try_get_exact_via_instructions("X", &mut instructions_mut, &mut locations_cache).unwrap();
    let coords_string = format!("{},{}", coords.0, coords.1);
    outputs.push(coords_string);

    Ok(outputs.iter().map(|s| s.to_string()).collect())
}

enum Location {
    Exact(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
}

impl Location {
    fn get_exact<'a>(
        &'a self,
        self_name: &'a str,
        locations: &'a HashMap<String, Location>,
        locations_cache: &mut HashMap<&'a str, (i32, i32)>,
    ) -> (i32, i32) {
        if locations_cache.contains_key(self_name) {
            locations_cache[self_name]
        } else {
            let coords = match &self {
                Location::Exact(x, y) => (*x, *y),
                Location::Relative(x_offset, y_offset, loc_str) => {
                    let (x, y) = locations[loc_str].get_exact(loc_str, locations, locations_cache);
                    (x + x_offset, y + y_offset)
                }
                Location::Between(loc_str_1, loc_str_2) => {
                    let (x_1, y_1) =
                        locations[loc_str_1].get_exact(loc_str_1, locations, locations_cache);
                    let (x_2, y_2) =
                        locations[loc_str_2].get_exact(loc_str_2, locations, locations_cache);
                    ((x_1 + x_2) / 2, (y_1 + y_2) / 2)
                }
            };
            locations_cache.insert(self_name, coords);
            coords
        }
    }
}

#[derive(Clone)]
enum Instruction {
    Exact(String, i32, i32),
    Relative(String, i32, i32, String),
    Between(String, String, String),
}

fn try_get_exact_via_instructions(
    target: &str,
    instructions: &mut Vec<Option<Instruction>>,
    locations_cache: &mut HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    if let Some(coords) = locations_cache.get(target) {
        return Some(*coords);
    }
    for instruction_index in 0..instructions.len() {
        // Filter out irrelevant instructions
        if !match &instructions[instruction_index] {
            Some(Instruction::Exact(s, ..)) => s == target,
            Some(Instruction::Relative(s1, .., s2)) => s1 == target || s2 == target,
            Some(Instruction::Between(s1, s2, s3)) => s1 == target || s2 == target || s3 == target,
            None => false,
        } {
            continue;
        }
        // Try out relevant instructions
        let instruction_to_try = instructions[instruction_index].take().unwrap();
        if let Some(coords) = match &instruction_to_try {
            Instruction::Exact(_, x, y) => Some((*x, *y)),
            Instruction::Relative(s1, x_offset, y_offset, s2) => {
                if s1 == target
                    && let Some((x, y)) =
                        try_get_exact_via_instructions(&s2, instructions, locations_cache)
                {
                    Some((x + x_offset, y + y_offset))
                } else if s2 == target
                    && let Some((x, y)) =
                        try_get_exact_via_instructions(&s1, instructions, locations_cache)
                {
                    Some((x - x_offset, y - y_offset))
                } else {
                    None
                }
            }
            Instruction::Between(s_mid, s_left, s_right) => {
                if s_mid == target
                    && let Some((x_left, y_left)) =
                        try_get_exact_via_instructions(&s_left, instructions, locations_cache)
                    && let Some((x_right, y_right)) =
                        try_get_exact_via_instructions(&s_right, instructions, locations_cache)
                {
                    Some(((x_left + x_right) / 2, (y_left + y_right) / 2))
                } else if s_left == target
                    && let Some((x_mid, y_mid)) =
                        try_get_exact_via_instructions(&s_mid, instructions, locations_cache)
                    && let Some((x_right, y_right)) =
                        try_get_exact_via_instructions(&s_right, instructions, locations_cache)
                {
                    Some((
                        x_right + 2 * (x_mid - x_right),
                        y_right + 2 * (y_mid - y_right),
                    ))
                } else if s_right == target
                    && let Some((x_mid, y_mid)) =
                        try_get_exact_via_instructions(&s_mid, instructions, locations_cache)
                    && let Some((x_left, y_left)) =
                        try_get_exact_via_instructions(&s_left, instructions, locations_cache)
                {
                    Some((x_left + 2 * (x_mid - x_left), y_left + 2 * (y_mid - y_left)))
                } else {
                    None
                }
            }
        } {
            locations_cache.insert(target.to_owned(), coords);
            return Some(coords);
        } else {
            instructions[instruction_index] = Some(instruction_to_try);
        }
    }
    None
}
