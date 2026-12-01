use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
// There is a nice generalized mode finding algorithm I read about nice
// I don't feel like googling it right now
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut counts = HashMap::<i32, i32>::new();
    for line in reader.lines() {
        let num: i32 = line?.parse()?;
        let count = *counts.get(&num).unwrap_or(&0);
        counts.insert(num, count + 1);
    }
    let mut entries: Vec<_> = counts.iter().collect();
    //Do NOT need to sort here but guess what? It's day 1
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));
    let lo = entries.iter().take(3).fold(1, |acc, x| acc * x.0);
    let hi = entries.iter().rev().take(3).fold(1, |acc, x| acc * x.0);
    println!("Part 1: {hi}\nPart 2: {lo}");
    Ok(())
}
