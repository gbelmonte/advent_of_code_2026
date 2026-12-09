use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day02.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let program: Vec<_> = input
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("bad input"),
        })
        .collect();

    let mut distance = 0;
    let mut pos = 0;
    for &value in &program {
        if pos < value {
            distance += value - pos;
        } else {
            distance += 6 - (pos - value);
        }
        pos = value;
    }
    distance
}

fn part2(input: &str) -> i32 {
    let counts: HashMap<char, i32> = input.chars().fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    // Calculate the total distance if all colors were present
    let mut total = ['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .map(|c| {
            if let Some(count) = counts.get(&c) {
                if c == 'r' {
                    6 * count
                } else {
                    (6 * (count - 1)) + 5
                }
            } else {
                0
            }
        })
        .sum::<i32>();

    // Subtract the distance between the colors that are present in the input
    let mut prev = -1;
    ['r', 'v', 'b', 'g', 'y', 'o'].into_iter().for_each(|c| {
        let curr = match c {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("bad input"),
        };
        if counts.contains_key(&c) {
            total -= curr - prev - 1;
            prev = curr;
        }
    });
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part2(input), expected);
    }
}
