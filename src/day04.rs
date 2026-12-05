fn pattern_for_buffer(l: &str, pattern_size: usize) -> Option<String> {
    let mut instructions = "?".repeat(pattern_size);
    for (i, c) in l.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let pattern_offset = i % pattern_size;

        match instructions.as_bytes().get(pattern_offset) {
            Some(&b'?') => {
                instructions.replace_range(pattern_offset..=pattern_offset, &c.to_string());
            }
            Some(&existing) if existing == c as u8 => {
                continue;
            }
            Some(_) => return None,
            None => return None,
        }
    }
    Some(instructions)
}

fn instructions_for_line(l: &str) -> String {
    for pattern_size in 1..=l.len() {
        if let Some(instructions) = pattern_for_buffer(l, pattern_size) {
            return instructions;
        }
    }

    return "?".to_string();
}

pub fn part1(_input: &str) -> usize {
    let mut instruction_count = 0;
    for l in _input.lines() {
        let instructions = instructions_for_line(l);
        instruction_count += instructions.len();
    }

    instruction_count
}

pub fn part2(_input: &str) -> i32 {
    let mega_barcode: String = _input.lines().collect();

    instructions_for_line(&mega_barcode).len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_patterns() {
        assert_eq!("?", instructions_for_line("???"));
        assert_eq!("o?yv?", instructions_for_line("o??v???y"));
        assert_eq!("?vbg", instructions_for_line("??bg?v??"));
        assert_eq!("b", instructions_for_line("??b?????"));
        assert_eq!("rgb", instructions_for_line("rgbrgbrgbr"));
        assert_eq!("rv", instructions_for_line("rv"));
    }

    #[test]
    fn test_part1_example() {
        let input =
            std::fs::read_to_string("inputs/day04/example1.txt").expect("Example file not found");
        assert_eq!(16, part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part1_input() {
        let input =
            std::fs::read_to_string("inputs/day04/input.txt").expect("Input file not found");
        println!("Part 1: {}", part1(&input));
    }

    #[test]
    fn test_part2_pattern() {
        assert_eq!(
            "rrovbrgog?yy?vro",
            instructions_for_line(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            )
        );
    }

    #[test]
    fn test_part2_example() {
        let input =
            std::fs::read_to_string("inputs/day04/example2.txt").expect("Example file not found");
        assert_eq!(16, part2(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day04/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
