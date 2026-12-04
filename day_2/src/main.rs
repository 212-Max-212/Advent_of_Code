use std::{collections::HashMap, fs};

fn main() {
    let road = String::from("roygbv");
    let start_pos = 'r';
    let program = fs::read_to_string("program.txt").expect("Could not read file");

    println!("Result: {}", find_distance(&program, &road, start_pos));
    println!(
        "Result of rearranged: {}",
        find_rearranged_distance(&program, &road, start_pos)
    );
}

// assigns an index to each character
fn assign_indices(s: &str) -> HashMap<char, i32> {
    s.chars()
        .enumerate()
        .map(|(idx, character)| (character, idx as i32))
        .collect()
}

// find distance between current position and next character in program
fn find_distance(program: &str, road: &str, start_pos: char) -> i32 {
    let char_indices = assign_indices(road);

    let mut current_pos_idx = char_indices.get(&start_pos).copied().unwrap_or(0);
    let mut total_distance = 0;

    for c in program.chars() {
        let next_pos_idx = char_indices.get(&c).expect("Character not found in road");

        if next_pos_idx > &current_pos_idx {
            total_distance += next_pos_idx - current_pos_idx;
        } else {
            total_distance += next_pos_idx - current_pos_idx + road.len() as i32;
        }
        current_pos_idx = *next_pos_idx;
    }
    total_distance
}

// find distance between current position and next character in program if the program is rearranged to maximize the distance
fn find_rearranged_distance(program: &str, road: &str, start_pos: char) -> i32 {
    let char_indices = assign_indices(road);
    let mut counts = program.chars().fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });

    let road_len = road.len() as i32;

    let mut current_pos_idx = *char_indices
        .get(&start_pos)
        .expect("Starting position not found");
    let mut total_distance = 0;

    while !counts.is_empty() {
        // removing and adding 1 to ensure that the distance is always positive and in the range of 1 to road_len
        let next_char = counts
            .iter()
            .max_by_key(|&(&c, _)| {
                (char_indices[&c] - current_pos_idx - 1 + road_len) % road_len + 1
            })
            .map(|(&c, _)| c)
            .expect("No characters left in counts");

        let count_of_characters = counts
            .remove(&next_char)
            .expect("Character not found in counts");
        let next_pos_idx = char_indices[&next_char];

        let distance = (next_pos_idx - current_pos_idx - 1 + road_len) % road_len + 1;

        total_distance += distance + (count_of_characters - 1) * road_len;
        current_pos_idx = next_pos_idx;
    }

    total_distance
}
