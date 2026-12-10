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
    let trees: Vec<(i32, i32)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &c)| {
                if c == '#' {
                    Some((x as i32, y as i32))
                } else {
                    None
                }
            })
        })
        .collect();
    let max_y = grid.len() as i32;

    // Brute-force approach to count the number of rectangles formed by trees
    let mut count = 0;
    for (x1, y1) in &trees {
        for (x2, y2) in &trees {
            if x1 < x2 && y1 <= y2 {
                let dx = x2 - x1;
                let dy = y2 - y1;
                let bottom_left_corner = (x1 - dy, y1 + dx);
                let bottom_right_corner = (x2 - dy, y2 + dx);
                if bottom_left_corner.0 < 0
                    || bottom_left_corner.1 >= max_y
                    || bottom_right_corner.0 < 0
                    || bottom_right_corner.1 >= max_y
                {
                    continue;
                }
                if grid[bottom_left_corner.1 as usize][bottom_left_corner.0 as usize] == '#'
                    && grid[bottom_right_corner.1 as usize][bottom_right_corner.0 as usize] == '#'
                {
                    count += 1;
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
