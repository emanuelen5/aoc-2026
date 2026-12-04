use std::collections::HashMap;

pub fn part1(_input: &str) -> i32 {
    let nums = _input.lines().map(|l| l.parse::<i32>().unwrap());
    let mut map = HashMap::<i32, i32>::new();

    for n in nums.clone() {
        *map.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, i32)> = map.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    
    let top_3_values = pairs.iter().take(3).map(|(k, _)| *k).collect::<Vec<i32>>();
    top_3_values.iter().product()
}

pub fn part2(_input: &str) -> i32 {
    todo!("Part 2 not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input =
            std::fs::read_to_string("inputs/day01/example1.txt").expect("Example file not found");
        assert_eq!(186276, part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part1_input() {
        let input =
            std::fs::read_to_string("inputs/day01/input.txt").expect("Input file not found");
        println!("Part 1: {}", part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_example() {
        let input =
            std::fs::read_to_string("inputs/day01/example1.txt").expect("Example file not found");
        assert_eq!(3, part2(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day01/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
