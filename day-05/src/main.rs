mod display;

use display::Operator;

fn main() {
    let ops = Operator::get_input();
    println!("Part One: {}", display::part_one(&ops));
    println!("Part Two: {}", display::part_two(&ops));
}
