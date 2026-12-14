use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

const INPUT: &str = include_str!("../../input/day06.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    // println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> i32 {
    let edges: HashMap<i32, HashSet<i32>> = input
        .lines()
        .flat_map(|line| {
            let parts: Vec<_> = line.split("-").collect();
            let node1 = parts[0].parse::<i32>().unwrap();
            parts[1]
                .split(",")
                .map(|x| x.trim().parse::<i32>().unwrap())
                .flat_map(|x| [(node1, x), (x, node1)])
                .collect::<Vec<_>>()
        })
        .fold(HashMap::new(), |mut acc, (n1, n2)| {
            acc.entry(n1).or_insert(HashSet::new()).insert(n2);
            acc
        });

    // Find corners by finding nodes with only 2 edges
    let corners: HashSet<i32> = edges
        .iter()
        .filter_map(
            |(&key, value)| {
                if value.len() == 2 { Some(key) } else { None }
            },
        )
        .collect();

    // Build left and right sides by walking the corners and visiting only nodes with 3 edges
    let left_corner = corners.iter().min().unwrap();
    let left_side = build_side(
        *left_corner,
        *edges[left_corner].iter().min().unwrap(),
        &corners,
        &edges,
    );
    let top_side = build_side(
        *left_corner,
        *edges[left_corner].iter().max().unwrap(),
        &corners,
        &edges,
    );
    let right_corner = top_side[top_side.len() - 1];
    let right_direction = edges[&right_corner]
        .iter()
        .find(|&&x| x != top_side[top_side.len() - 2])
        .unwrap();
    let right_side = build_side(right_corner, *right_direction, &corners, &edges);

    // The middle of the grid will be on the shortest path between the left and right side midpoints
    let a = left_side[left_side.len() / 2];
    let b = right_side[right_side.len() / 2];
    let path = dijkstra(&edges, a, b);
    path[path.len() / 2]
}

fn build_side(
    corner: i32,
    direction: i32,
    corners: &HashSet<i32>,
    edges: &HashMap<i32, HashSet<i32>>,
) -> Vec<i32> {
    let mut side: Vec<i32> = Vec::new();
    side.push(corner);
    let mut next = &direction;
    while !corners.contains(next) {
        side.push(*next);
        next = edges[next]
            .iter()
            .find(|&&e| edges[&e].len() <= 3 && e != side[side.len() - 2])
            .unwrap();
    }
    side.push(*next);
    side
}

fn dijkstra(edges: &HashMap<i32, HashSet<i32>>, src: i32, dest: i32) -> Vec<i32> {
    let mut parents: HashMap<i32, i32> = HashMap::new();
    let mut distances: HashMap<i32, i32> = HashMap::new();
    distances.insert(src, 0);
    let mut queue = VecDeque::from([(0, src)]);

    while !queue.is_empty() {
        let (distance, curr) = queue.pop_front().unwrap();
        if curr == dest {
            break;
        }
        if distance > *distances.get(&curr).unwrap_or(&i32::MAX) {
            continue;
        }

        for &e in &edges[&curr] {
            if distance + 1 < *distances.get(&e).unwrap_or(&i32::MAX) {
                distances.insert(e, distance + 1);
                parents.insert(e, curr);
                queue.push_back((distance + 1, e));
            }
        }
    }

    if !distances.contains_key(&dest) {
        return Vec::new();
    }

    let mut path = Vec::new();
    let mut curr = Some(dest);
    while let Some(val) = curr {
        path.push(val);
        curr = parents.get(&val).copied();
    }

    path
}

// fn part2(input: &str) -> i32 {

// }

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        6
    )]
    fn test_part1(#[case] input: &str, #[case] expected: i32) {
        assert_eq!(part1(input), expected);
    }

    //     #[rstest]
    //     #[case(r"7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3", 6)]
    //     fn test_part2(#[case] input: &str, #[case] expected: i32) {
    //         assert_eq!(part2(input), expected);
    //     }
}
