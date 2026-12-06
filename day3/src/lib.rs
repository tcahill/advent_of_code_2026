use std::collections::{HashSet};

fn parse(input: &str) -> HashSet<(isize, isize)> {
    let mut set: HashSet<(isize, isize)> = HashSet::new();
    for (row, line) in input.lines().enumerate() {
        for (column, b) in line.as_bytes().iter().enumerate() {
            if *b == b'#' {
                set.insert((row as isize, column as isize));
            }
        }
    }

    set
}

fn valid_square(
    top_left: &(isize, isize),
    top_right: &(isize, isize),
    positions: &HashSet<(isize, isize)>
) -> bool {
    let x_distance = top_right.1 - top_left.1;
    let y_distance = top_right.0 - top_left.0;

    let bottom_right = (top_right.0 + x_distance, top_right.1 - y_distance);

    if !positions.contains(&bottom_right) {
        return false;
    }

    let bottom_left = (bottom_right.0 - y_distance, bottom_right.1 - x_distance);
    positions.contains(&bottom_left)
}

pub fn part1(input: &str) -> i32 {
    let tree_positions = parse(input);
    let mut count = 0;
    
    for top_left in tree_positions.iter() {
        for top_right in tree_positions.iter() {
            if top_right == top_left || top_right.1 < top_left.1 || top_right.0 != top_left.0 {
                continue;
            }
            
            if valid_square(top_left, top_right, &tree_positions) {
                count += 1;
            }
        }
    }

    count
}

pub fn part2(input: &str) -> i32 {
    let tree_positions = parse(input);
    let mut count = 0;
    
    for top_left in tree_positions.iter() {
        for top_right in tree_positions.iter() {
            if top_right == top_left || top_right.0 < top_left.0 || top_right.1 <= top_left.1 {
                continue;
            }
            
            if valid_square(top_left, top_right, &tree_positions) {
                count += 1;
            }
        }
    }
    
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART_1: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    #[test]
    fn test_part1() {
        let result = part1(EXAMPLE_PART_1);
        assert_eq!(result, 5);
    }

    const EXAMPLE_PART_2: &str = "#######
#######
#######
#######
#######
#######
#######";
    #[test]
    fn test_part2() {
        let result = part2(EXAMPLE_PART_2);
        assert_eq!(result, 196);
    }

}
