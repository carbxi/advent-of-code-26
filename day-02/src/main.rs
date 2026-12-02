use std::collections::HashMap;
use std::fs;
use std::io::Error;

fn main() -> Result<(), Error> {
    let input = fs::read_to_string("input.txt")?;
    let clean_input = input.trim_end();
    println!("Part One: {}", part_one(clean_input));
    println!("Part Two: {}", part_two(clean_input));
    Ok(())
}

fn part_one(input: &str) -> i32 {
    input
        .chars()
        .map(letter_to_val)
        .fold((0_i32, 0_i32), |(dist, curr), next| {
            (dist + (next - curr - 1).rem_euclid(6) + 1, next)
        })
        .0
}

fn letter_to_val(l: char) -> i32 {
    match l {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

//This can be done single pass pretty trivially
//I thought it out mentally but did not implement it
//Good thing O(100n) is still O(n) heheh
fn part_two(input: &str) -> i32 {
    let new_input = rearrange(input);
    part_one(&new_input)
}

//Not my best work :(
fn rearrange(input: &str) -> String {
    let mut map = HashMap::new();
    for char in input.chars() {
        map.entry(char).and_modify(|count| *count += 1).or_insert(1);
    }
    let mut repeats = Vec::new();
    for char in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let i = *map.get(&char).unwrap_or(&0);
        repeats.push(vec![char; i]);
    }
    repeats.iter().flatten().collect()
}
