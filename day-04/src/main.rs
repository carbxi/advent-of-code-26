pub mod barcode;

use barcode::Barcode;
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let second_input = input.chars().filter(|c| *c != '\n').collect::<String>();
    println!("Part One: {}", solve(&input));
    println!("Part Two: {}", solve(&second_input));
}

fn solve(input: &str) -> i32 {
    input
        .lines()
        .map(Barcode::from_string)
        .map(|barcode| barcode.find_shortest_prefix_length())
        .sum::<i32>()
}
