use std::collections::HashSet;

const INPUT: &str = include_str!("../../input/day05.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let buttons: Vec<_> = input.split(' ').map(parse_button).collect();

    let mut outputs = HashSet::new();
    for i in 0..buttons.len() {
        let first = buttons[i](0);
        outputs.insert(first);
        for j in 0..buttons.len() {
            let second = buttons[j](first);
            outputs.insert(second);
            for button in &buttons {
                outputs.insert(button(second));
            }
        }
    }

    outputs.into_iter().sum()
}

fn parse_button(s: &str) -> Box<dyn Fn(i32) -> i32> {
    let trimmed = s.trim();
    let inner = trimmed[1..trimmed.len() - 1].to_string();
    if inner == "oct" {
        return Box::new(oct());
    } else if inner == "bksp" {
        return Box::new(bksp());
    }

    let op = inner.chars().next().unwrap();

    match op {
        '*' => {
            let n = inner[1..].parse::<i32>().unwrap();
            Box::new(a_multiply(n))
        }
        '/' => {
            let n = inner[1..].parse::<i32>().unwrap();
            Box::new(a_divide(n))
        }
        _ => {
            let parts: Vec<_> = inner.split("->").collect();
            if parts.len() == 2 {
                let a = parts[0].parse::<i32>().unwrap();
                let b = parts[1].parse::<i32>().unwrap();
                Box::new(a_to_b(a, b))
            } else {
                let n = inner.parse::<i32>().unwrap();
                Box::new(a(n))
            }
        }
    }
}

fn a(a: i32) -> impl Fn(i32) -> i32 {
    move |input| {
        if input == 0 {
            return a;
        } else if input >= 1000 {
            return input;
        }

        let mut input_string = input.to_string();
        input_string.push_str(&a.to_string());
        input_string.parse::<i32>().unwrap()
    }
}

fn a_multiply(a: i32) -> impl Fn(i32) -> i32 {
    move |input| {
        let result = input * a;
        if result >= 10000 {
            return input;
        }
        result
    }
}

fn a_divide(a: i32) -> impl Fn(i32) -> i32 {
    move |input| input / a
}

fn a_to_b(a: i32, b: i32) -> impl Fn(i32) -> i32 {
    move |input| {
        input
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<i32>()
            .unwrap()
    }
}

fn bksp() -> impl Fn(i32) -> i32 {
    let remove_single_digit = a_divide(10);
    move |input| {
        if input == 0 {
            return 0;
        }

        remove_single_digit(input)
    }
}

fn oct() -> impl Fn(i32) -> i32 {
    move |input| {
        let result = format!("{:o}", input).to_string().parse::<i32>().unwrap();
        if result >= 10000 {
            return input;
        }
        result
    }
}

fn part2(input: &str) -> i32 {
    let buttons: Vec<_> = input.split(' ').map(parse_button).collect();

    let mut visited = HashSet::new();
    dfs(0, &buttons, &mut visited);

    visited.into_iter().sum()
}

fn dfs(current: i32, buttons: &[Box<dyn Fn(i32) -> i32>], visited: &mut HashSet<i32>) {
    if visited.contains(&current) {
        return;
    }

    visited.insert(current);

    for button in buttons {
        let next = button(current);
        dfs(next, buttons, visited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    fn test_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]
    fn test_part2(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part2(input), expected);
    }
}
