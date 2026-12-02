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
//Good thing O(100n) is still O(n) eheheh
fn part_two(input: &str) -> i32 {
    let new_input = rearrange(input);
    part_one(&new_input)
}

//Not my best work :(
//Side note: Is this technically radix sort??
fn rearrange(input: &str) -> String {
    let mut counts = [0; 6];
    for i in input.chars().map(letter_to_val) {
        counts[i as usize] += 1;
    }
    let repeats = [
        vec!['r'; counts[0]],
        vec!['v'; counts[5]],
        vec!['b'; counts[4]],
        vec!['g'; counts[3]],
        vec!['y'; counts[2]],
        vec!['o'; counts[1]],
    ];
    repeats.iter().flatten().collect()
}
