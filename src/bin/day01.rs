use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

const INPUT: &str = include_str!("../../input/day01.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let mut counts = input.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        })
        .iter()
        .fold(BinaryHeap::new(), |mut acc, (&num, &count)| {
            acc.push((count, num));
            acc
        });
    
    std::iter::from_fn(|| counts.pop())
        .take(3)
        .map(|(_, num)| num)
        .product()
}

fn part2(input: &str) -> i32 {
    let mut counts = input.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        })
        .iter()
        .fold(BinaryHeap::new(), |mut acc, (&num, &count)| {
            acc.push(Reverse((count, num)));
            acc
        });
    
    std::iter::from_fn(|| counts.pop())
        .take(3)
        .map(|Reverse((_, num))| num)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276 as i32);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050 as i32);
    }
}
