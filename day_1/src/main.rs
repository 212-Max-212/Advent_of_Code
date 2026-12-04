use std::cmp::Reverse;
use std::{collections::HashMap, fs};

fn main() {
    // read file and write add ids to vector
    let ids: Vec<i32> = fs::read_to_string("ids.txt")
        .expect("Could not read file")
        .lines()
        .map(|line| line.parse().expect("Could not parse line to i32"))
        .collect();

    println!(
        "Result of 3 most common: {}",
        find_multiply_of_most_common_ids(ids.clone())
    );

    println!(
        "Result of 3 least common: {}",
        find_multiply_of_least_common_ids(ids.clone())
    );
}

// find multiply of 3 most common ID`s
fn find_multiply_of_most_common_ids(ids: Vec<i32>) -> i32 {
    let mut map = HashMap::new();

    ids.into_iter().for_each(|id| {
        *map.entry(id).or_insert(0) += 1;
    });

    let mut sorted: Vec<(i32, i32)> = map.into_iter().collect();
    sorted.sort_by_key(|(_, count)| Reverse(*count));

    sorted[..3].iter().map(|(id, _)| *id).product()
}

// find multiply of 3 least common ID`s
fn find_multiply_of_least_common_ids(ids: Vec<i32>) -> i32 {
    let mut map = HashMap::new();

    ids.into_iter().for_each(|id| {
        *map.entry(id).or_insert(0) += 1;
    });

    let mut sorted: Vec<(i32, i32)> = map.into_iter().collect();
    sorted.sort_by_key(|(_, count)| *count);

    sorted[..3].iter().map(|(id, _)| *id).product()
}
