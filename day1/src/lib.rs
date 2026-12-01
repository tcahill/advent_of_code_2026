use std::{cmp::Reverse, collections::HashMap};

pub fn part1(input: &str) -> i32 {
    let mut freq_map: HashMap<&str, i32> = HashMap::new();
    for line in input.lines() {
        *freq_map.entry(line).or_default() += 1;
    }

    let mut sorted_freqs: Vec<_> = freq_map.iter().collect();
    sorted_freqs.sort_unstable_by_key(|f| Reverse(f.1));
    sorted_freqs.iter().take(3).map(|f| f.0.parse::<i32>().unwrap()).product()
}

pub fn part2(input: &str) -> i32 {
    let mut freq_map: HashMap<&str, i32> = HashMap::new();
    for line in input.lines() {
        *freq_map.entry(line).or_default() += 1;
    }

    let mut sorted_freqs: Vec<_> = freq_map.iter().collect();
    sorted_freqs.sort_unstable_by_key(|f| f.1);
    sorted_freqs.iter().take(3).map(|f| f.0.parse::<i32>().unwrap()).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART_1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let result = part1(EXAMPLE_PART_1);
        assert_eq!(result, 186276);
    }
}
