use std::{collections::{HashMap, HashSet}, sync::LazyLock};

const COLOR_INDICES: LazyLock<HashMap<u8, i32>> = LazyLock::new(|| {
    HashMap::from([
        (b'r', 6),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ])
});

pub fn part1(input: &str) -> i32 {
    let mut current_index = 0;
    let mut distance = 0;
    for b in input.as_bytes().iter() {
        let next_index = COLOR_INDICES[b];
        distance += 6 - (current_index - next_index).rem_euclid(6);
        current_index = next_index;
    }

    distance
}

pub fn part2(input: &str) -> i32 {
    let mut unique_colors: HashSet<u8> = HashSet::new();
    for b in input.as_bytes().iter() {
        unique_colors.insert(*b);
    }

    let mut distance = 6 * input.as_bytes().len() as i32;
    let mut current_color = b'r';
    for color in &[b'r', b'v', b'b', b'g', b'y', b'o'] {
        if unique_colors.contains(color) {
            distance -= (COLOR_INDICES[color] - COLOR_INDICES[&current_color]).abs();
            current_color = *color;
        }
    }
    
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART_1: &str = "vbgyor";

    #[test]
    fn test_part1() {
        let result = part1(EXAMPLE_PART_1);
        assert_eq!(result, 30);
    }

    const EXAMPLE_PART_2: &str = "rybryb";
    #[test]
    fn test_part2() {
        let result = part2(EXAMPLE_PART_2);
        assert_eq!(result, 32);
    }

}
