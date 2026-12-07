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
    let locations = input
        .lines()
        .map(|s| match s {
            _ if let Some(caps) = location_regexes[0].captures(s) => (
                caps[1].to_owned(),
                Location::Exact(caps[2].parse().unwrap(), caps[3].parse().unwrap()),
            ),
            _ if let Some(caps) = location_regexes[1].captures(s) => (
                caps[1].to_owned(),
                Location::Relative(
                    caps[2].parse().unwrap(),
                    caps[3].parse().unwrap(),
                    caps[4].to_owned(),
                ),
            ),
            _ if let Some(caps) = location_regexes[2].captures(s) => (
                caps[1].to_owned(),
                Location::Between(caps[2].to_owned(), caps[3].to_owned()),
            ),
            _ => panic!(),
        })
        .collect::<HashMap<_, _>>();

    // Part 1
    let mut locations_cache = HashMap::new();
    let coords = locations["SHOVEL"].get_exact("SHOVEL", &locations, &mut locations_cache);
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
