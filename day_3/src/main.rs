use std::fs;

fn main() {
    let map = fs::read_to_string("map.txt").expect("Could not read file");
    let map_vec: Vec<Vec<char>> = map.lines().map(|line| line.chars().collect()).collect();
    let square_count = find_all_squares(map_vec);
    println!("Total squares found: {}", square_count);
}

fn find_all_squares(map: Vec<Vec<char>>) -> u32 {
    let mut count = 0;

    let rows = map.len();
    let cols = map[0].len();

    for i in 0..rows {
        for j in 0..cols {
            if map[i][j] != '#' {
                continue;
            }

            for k in j + 1..cols {
                if map[i][k] != '#' {
                    continue;
                }

                let delta = k - j;

                if i + delta < rows && map[i + delta][j] == '#' && map[i + delta][k] == '#' {
                    count += 1;
                }
            }
        }
    }

    count
}
