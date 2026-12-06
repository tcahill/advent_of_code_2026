fn min_sequence(line: &str) -> i32 {
    (1..=line.len()).find(|len| valid_sequence(line, *len)).unwrap() as i32
}

fn valid_sequence(line: &str, length: usize) -> bool {
    let mut seq = line[0..length].as_bytes().to_vec();
    for next_copy in line[length..].as_bytes().chunks(length) {
        for (seq_byte, copy_byte) in seq.iter_mut().zip(next_copy.iter()) {
            if *seq_byte == b'?' && *copy_byte != b'?' {
                *seq_byte = *copy_byte;
            }
 
            if *copy_byte != b'?' && seq_byte != copy_byte {
                return false;
            }
        }
    }

    true
}

pub fn part1(input: &str) -> i32 {
    input.lines().fold(0, |sum, line| {
        sum + min_sequence(&line)
    })
}

pub fn part2(input: &str) -> i32 {
    let barcode: String = input.lines().collect();
    min_sequence(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part1() {
        let result = part1(EXAMPLE_PART_1);
        assert_eq!(result, 16);
    }

    const EXAMPLE_PART_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn test_part2() {
        let result = part2(EXAMPLE_PART_2);
        assert_eq!(result, 16);
    }

}
