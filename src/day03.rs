use std::collections::HashSet;
use std::str::Lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: usize,
    y: usize,
}

fn positions_of_trees(lines: Lines) -> HashSet<Position> {
    let mut positions = HashSet::new();
    for (y, line) in lines.enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                positions.insert(Position { x, y });
            }
        }
    }
    positions
}

pub fn part1(_input: &str) -> i32 {
    let positions = positions_of_trees(_input.lines());

    let mut rectangles = 0;

    for top_left in positions.iter() {
        for bottom_right in positions.iter() {
            if bottom_right.x <= top_left.x || bottom_right.y <= top_left.y {
                continue;
            }

            let is_square = bottom_right.x - top_left.x == bottom_right.y - top_left.y;

            let corners_exist = positions.contains(&Position {
                x: bottom_right.x,
                y: top_left.y,
            }) && positions.contains(&Position {
                x: top_left.x,
                y: bottom_right.y,
            });

            if corners_exist && is_square {
                rectangles += 1;
                println!(
                    "Found rectangle with top_left: {:?}, bottom_right: {:?}",
                    top_left, bottom_right
                );
            }
        }
    }

    rectangles
}

pub fn part2(_input: &str) -> i32 {
    todo!("Part 2 not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_part1_one_square() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        assert_eq!(
            HashSet::from([
                Position { x: 0, y: 0 },
                Position { x: 4, y: 0 },
                Position { x: 0, y: 4 },
                Position { x: 4, y: 4 }
            ]),
            positions_of_trees(input.lines())
        );
        assert_eq!(1, part1(&input));

        let input = indoc! {"
            .#..#
            .....
            .....
            .#..#
            .....
        "};
        assert_eq!(1, part1(&input));

        let input = indoc! {"
            .....
            .....
            .##..
            .##..
            .....
        "};
        assert_eq!(1, part1(&input));

        let input = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};
        assert_eq!(1, part1(&input));
    }

    #[test]
    fn test_part1_two_squares() {
        let input = indoc! {"
            #..#
            .##.
            .##.
            #..#
        "};
        assert_eq!(2, part1(&input));

        let input = indoc! {"
            #...#
            .....
            ..#.#
            .....
            #.#.#
        "};
        assert_eq!(2, part1(&input));

        let input = indoc! {"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        "};
        assert_eq!(2, part1(&input));

        let input = indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "};
        assert_eq!(2, part1(&input));
    }

    #[test]
    fn test_part1_example() {
        let input = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};
        assert_eq!(5, part1(&input));

        let input = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};
        assert_eq!(30, part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part1_input() {
        let input =
            std::fs::read_to_string("inputs/day03/input.txt").expect("Input file not found");
        println!("Part 1: {}", part1(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_example() {
        let input =
            std::fs::read_to_string("inputs/day03/example1.txt").expect("Example file not found");
        assert_eq!(3, part2(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day03/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
