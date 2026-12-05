use std::collections::HashSet;
use std::str::Lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: isize,
    y: isize,
}

fn positions_of_trees(lines: Lines) -> HashSet<Position> {
    let mut positions = HashSet::new();
    for (y, line) in lines.enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                positions.insert(Position {
                    x: x as isize,
                    y: y as isize,
                });
            }
        }
    }
    positions
}

fn find_squares(positions: HashSet<Position>) -> i32 {
    let mut squares = 0;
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
                squares += 1;
            }
        }
    }
    squares
}

fn find_slanted_squares(positions: HashSet<Position>) -> i32 {
    let mut squares = 0;
    for top_left in positions.iter() {
        for top_right in positions.iter() {
            // Only count slanted with non-positive rotations in range (-90,0]
            // degrees. When it's rotated more, it's going to be counted in
            // another iteration.
            if top_right.x <= top_left.x || top_right.y > top_left.y {
                continue;
            }

            let dx = top_right.x as isize - top_left.x as isize;
            let dy = top_right.y as isize - top_left.y as isize;

            let bottom_right = Position {
                x: top_right.x - dy,
                y: top_right.y + dx,
            };
            let bottom_left = Position {
                x: top_left.x - dy,
                y: top_left.y + dx,
            };

            let square_corners_exist =
                positions.contains(&bottom_right) && positions.contains(&bottom_left);

            if square_corners_exist {
                squares += 1;
            }
        }
    }
    squares
}

pub fn part1(_input: &str) -> i32 {
    let positions = positions_of_trees(_input.lines());

    find_squares(positions)
}

pub fn part2(_input: &str) -> i32 {
    let positions = positions_of_trees(_input.lines());

    find_slanted_squares(positions)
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
    fn test_part2_single_square() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "};
        assert_eq!(1, part2(&input));

        let input = indoc! {"
            .#...
            ....#
            .....
            #....
            ...#.
        "};
        assert_eq!(1, part2(&input));

        let input = indoc! {"
            ..#..
            .....
            #...#
            .....
            ..#..
        "};
        assert_eq!(1, part2(&input));

        let input = indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "};
        assert_eq!(1, part2(&input));
    }

    #[test]
    fn test_part2_six_squares() {
        let input = indoc! {"
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        "};
        assert_eq!(6, part2(&input));

        let input = indoc! {"
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        "};
        assert_eq!(6, part2(&input));
    }

    #[test]
    fn test_part2_complex() {
        let input = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};
        assert_eq!(5, part2(&input));

        let input = indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};
        assert_eq!(196, part2(&input));
    }

    #[test]
    #[ignore]
    fn test_part2_input() {
        let input =
            std::fs::read_to_string("inputs/day03/input.txt").expect("Input file not found");
        println!("Part 2: {}", part2(&input));
    }
}
