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

fn part_two(input: &str) -> i32 {
    let missed: i32 = contains(input).iter().rev().take_while(|&b| !b).count() as i32;
    input.len() as i32 * 6 - 5 + missed
}

//Some short circuiting to be done here for sure
fn contains(input: &str) -> [bool; 6] {
    let mut counts = [false; 6];
    for i in input.chars().map(letter_to_val_2) {
        counts[i as usize] = true;
    }
    counts
}

fn letter_to_val_2(l: char) -> i32 {
    match l {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 0,
    }
}
