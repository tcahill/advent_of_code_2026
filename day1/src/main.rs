use std::fs;

use day1::{part1, part2};

pub fn main() {
    let input = fs::read_to_string("./input").unwrap();
    let result = part1(&input);
    println!("{}", result);
    let result = part2(&input);
    println!("{}", result);
}
