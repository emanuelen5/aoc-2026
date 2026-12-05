use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            Color::Red => "r",
            Color::Orange => "o",
            Color::Yellow => "y",
            Color::Green => "g",
            Color::Blue => "b",
            Color::Violet => "v",
            Color::End => "",
        };
        f.write_str(s)
    }
}

fn travel_length(current: Color, target: Color) -> i32 {
    let d = target.value() - current.value();
    if d == 0 {
        return Color::End.value();
    }
    (d + Color::End.value()) % Color::End.value()
}

fn line_as_colors(input: &str) -> Vec<Color> {
    input
        .chars()
        .map(|c| c.to_string().parse::<Color>().unwrap())
        .collect()
}

const STARTING_COLOR: Color = Color::Red;

fn calculate_travel_distance(colors: Vec<Color>) -> i32 {
    let mut distance = 0;
    let mut color = STARTING_COLOR;
    for instruction in colors {
        let t = travel_length(color, instruction);
        distance += t;
        color = instruction;
    }
    distance
}

pub fn part1(_input: &str) -> i32 {
    let instructions = line_as_colors(_input.lines().nth(0).unwrap());

    calculate_travel_distance(instructions)
}

pub fn part2(_input: &str) -> i32 {
    let instructions = line_as_colors(_input.lines().nth(0).unwrap());
    let sorted_instructions = sort_to_max_distance(instructions.clone());

    calculate_travel_distance(sorted_instructions)
}

fn furthest_color(color: Color, available_colors: Vec<Color>) -> Color {
    let mut max_distance = 0;
    let mut furthest = Color::Red;
    for c in &available_colors {
        let d = travel_length(color, *c);
        if d > max_distance {
            max_distance = d;
            furthest = *c;
        }
    }
    furthest
}

fn sort_to_max_distance(colors: Vec<Color>) -> Vec<Color> {
    let mut available_color_counts = HashMap::<Color, i32>::new();
    for c in &colors {
        *available_color_counts.entry(*c).or_insert(0) += 1;
    }

    let mut sorted_colors = Vec::new();
    let mut current_color = STARTING_COLOR;
    while !available_color_counts.is_empty() {
        let available_colors: Vec<Color> = available_color_counts.keys().cloned().collect();
        let next_color = furthest_color(current_color, available_colors);
        if let Some(count) = available_color_counts.get_mut(&next_color) {
            // The current color is always furthest from itself
            for _ in 0..*count {
                sorted_colors.push(next_color);
            }
            available_color_counts.remove(&next_color);
        }
        current_color = next_color;
    }
    sorted_colors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors_to_string(colors: Vec<Color>) -> String {
        colors.into_iter().map(|c| c.to_string()).collect()
    }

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
    fn test_part2_example() {
        // Sorted variants
        assert_eq!(32, part2("rrbbyy"));
        assert_eq!(33, part2("rvvvbg"));
        // Unsorted variants
        assert_eq!(32, part2("rybryb"));
        assert_eq!(33, part2("vrvbvg"));
        assert_eq!(55, part2("groovyyoyo"));
        assert_eq!(103, part2("roygbvroygbvroygbv"));
    }

    #[test]
    fn test_sort() {
        assert_eq!(
            "rrbbyy",
            colors_to_string(sort_to_max_distance(line_as_colors("rybryb")))
        );
        assert_eq!(
            "rvvvbg",
            colors_to_string(sort_to_max_distance(line_as_colors("vrvbvg")))
        );
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day02/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
