use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day03.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '#' {
                let min_side_length = std::cmp::min(grid[y].len() - x, grid.len() - y);
                for dx in x + 1..x + min_side_length {
                    if grid[y][dx] == '#'
                        && grid[y + (dx - x)][x] == '#'
                        && grid[y + (dx - x)][dx] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn part2(input: &str) -> i32 {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '#' {
                let min_side_length = std::cmp::min(grid[y].len() - x, grid.len() - y);
                for dx in x + 1..x + min_side_length {
                    if grid[y][dx] == '#'
                        && grid[y + (dx - x)][x] == '#'
                        && grid[y + (dx - x)][dx] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        r".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        r".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        r"#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        r"#...#
.....
..#.#
.....
#.#.#",
        2
    )]
    #[case(
        r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        2
    )]
    #[case(
        r".##..
.##.#
.....
#.##.
..##.",
        2
    )]
    #[case(
        r"#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        r"#####
#####
#####
#####
#####",
        30
    )]
    fn test_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        r".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        r"..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        r"....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        6
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        r"#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_part2(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part2(input), expected);
    }
}
