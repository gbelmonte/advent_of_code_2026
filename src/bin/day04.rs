use std::collections::HashSet;

const INPUT: &str = include_str!("../../input/day04.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    // println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let barcodes: Vec<_> = input.lines().collect();

    let mut total = 0;
    for barcode in barcodes {
        let length = barcode.len();
        let barcode_characters: Vec<char> = barcode.chars().collect();
        let mut subset_found = false;
        for i in 1..barcode.len() {
            let subset = &barcode_characters[..i];
            let mut full_barcode: Vec<char> = Vec::new();
            while full_barcode.len() < length {
                full_barcode.extend_from_slice(&subset);
            }

            for (i, &c) in subset.into_iter().enumerate() {
                if c == '?' {
                    let mut curr = i;
                    let mut chars = HashSet::new();
                    while curr < barcode.len() {
                        chars.insert(barcode_characters[curr]);
                        curr += subset.len();
                    }

                    if chars.len() < 3 {
                        let mut index = i;
                        let changed = chars.iter().find(|&&c| c != '?').unwrap_or(&'?');
                        while index < barcode_characters.len() {
                            full_barcode[index] = *changed;
                            index += subset.len();
                        }
                    }
                }
            }

            if barcode_characters
                .clone()
                .into_iter()
                .zip(full_barcode.clone().into_iter().take(length))
                .all(|(a, b)| a == '?' || a == b)
            {
                total += subset.len() as i32;
                subset_found = true;
                break;
            }
        }

        if !subset_found {
            total += length as i32;
        }
    }

    total
}

// fn part2(input: &str) -> i32 {
// }

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    // #[rstest]
    // #[case("rgbrgbrgbr", 3)]
    // #[case("?rv", 2)]
    // #[case("o??v???y", 5)]
    // #[case("??bg?v??", 4)]
    // #[case("??b?????", 1)]
    // #[case("???", 1)]
    // fn test_part2(#[case] input: &str, #[case] expected: i32) {
    //     assert_eq!(part2(input), expected);
    // }
}
