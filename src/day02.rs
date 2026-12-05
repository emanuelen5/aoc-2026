use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    End = 6,
}

impl Color {
    fn value(&self) -> i32 {
        *self as i32
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Color::Red),
            "o" => Ok(Color::Orange),
            "y" => Ok(Color::Yellow),
            "g" => Ok(Color::Green),
            "b" => Ok(Color::Blue),
            "v" => Ok(Color::Violet),
            _ => Err(format!("Invalid color: {}", s)),
        }
    }
}

fn travel_length(current: Color, target: Color) -> i32 {
    let d = target.value() - current.value();
    if d == 0 {
        return Color::End.value();
    }
    (d + Color::End.value()) % Color::End.value()
}

pub fn part1(_input: &str) -> i32 {
    let instructions = _input.lines().nth(0).unwrap().chars().map(|c| c.to_string().parse::<Color>().unwrap());

    let mut distance = 0;
    let mut color = Color::Red;
    for instruction in instructions {
        let t = travel_length(color, instruction);
        distance += t;
        color = instruction;
    }
    distance
}

pub fn part2(_input: &str) -> i32 {
    todo!("Part 2 not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        assert_eq!(16, part1("obbvb"));
        assert_eq!(11, part1("roygbv"));
        assert_eq!(30, part1("vbgyor"));
        assert_eq!(35, part1("vvvvvv"));
    }

    #[test]
    #[ignore]
    fn test_part1_input() {
        let input =
            std::fs::read_to_string("inputs/day02/input.txt").expect("Input file not found");
        println!("Part 1: {}", part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_example() {
        let input =
            std::fs::read_to_string("inputs/day02/example1.txt").expect("Example file not found");
        assert_eq!(3, part2(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day02/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
