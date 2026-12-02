use std::fs;
use day2::{part1, part2};

fn main() {
    let input = fs::read_to_string("./input").unwrap();
    let result = part1(&input);
    println!("{}", result);
    let result = part2(&input);
    println!("{}", result);
}
