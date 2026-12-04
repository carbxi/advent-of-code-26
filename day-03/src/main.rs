use part_one::part_one;
use part_two::part_two;
use std::fs::File;
use std::io::{BufRead, BufReader};

mod part_one;
mod part_two;

fn read_in_file() -> Vec<Vec<bool>> {
    let file = File::open("input.txt").unwrap();
    let reader = BufReader::new(file);
    reader
        .lines()
        .map(|line| line.unwrap().chars().map(|c| c == '#').collect())
        .collect()
}

fn find_points(grid: &[Vec<bool>]) -> Vec<(usize, usize)> {
    let mut points: Vec<(usize, usize)> = vec![];
    for (y, row) in grid.iter().enumerate() {
        for (x, item) in row.iter().enumerate() {
            if *item {
                points.push((x, y));
            }
        }
    }
    points
}

//It saddens me that Imade thsi a Vec<Vec<T>> when I know better
//Will maybe refactor into a 1d array later
fn main() {
    let grid = read_in_file();
    let res_one = part_one(&grid);
    let res_two = part_two(&grid);
    println!("Part One: {res_one}");
    println!("Part Two: {res_two}");
}
