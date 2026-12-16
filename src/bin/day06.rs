use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

const INPUT: &str = include_str!("../../input/day06.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!(
        "Part 2: {:?}",
        part2(
            INPUT,
            &HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]),
            2026
        )
    );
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

fn part2(input: &str, coordinates: &HashMap<i32, (i32, i32)>, find: i32) -> (i32, i32) {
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
    let left_mid = left_side[left_side.len() / 2];
    let right_mid = right_side[right_side.len() / 2];

    // Find coordinates to two of the sides mid points for extra filtering
    let dist_1_to_left_middle = dijkstra(&edges, 1, left_mid).len() as i32 - 1;
    let dist_2_to_left_middle = dijkstra(&edges, 2, left_mid).len() as i32 - 1;
    let left: Vec<_> = build_possible_coordinates(coordinates[&1], dist_1_to_left_middle)
        .into_iter()
        .filter(|(x, y)| {
            ((x - coordinates[&2].0).abs() + (y - coordinates[&2].1).abs()) == dist_2_to_left_middle
        })
        .collect();
    let dist_1_to_right_middle = dijkstra(&edges, 1, right_mid).len() as i32 - 1;
    let dist_2_to_right_middle = dijkstra(&edges, 2, right_mid).len() as i32 - 1;
    let right: Vec<_> = build_possible_coordinates(coordinates[&1], dist_1_to_right_middle)
        .into_iter()
        .filter(|(x, y)| {
            ((x - coordinates[&2].0).abs() + (y - coordinates[&2].1).abs())
                == dist_2_to_right_middle
        })
        .collect();

    // Choose the coordinates that have either matching x or y
    let left_coordinates = left
        .iter()
        .find(|(x, y)| right.iter().any(|(x2, y2)| x2 == x || y2 == y))
        .unwrap();
    let right_coordinates = right
        .iter()
        .find(|(x, y)| left.iter().any(|(x2, y2)| x2 == x || y2 == y))
        .unwrap();

    let dist_1 = dijkstra(&edges, 1, find).len() as i32 - 1;
    let dist_2 = dijkstra(&edges, 2, find).len() as i32 - 1;
    let dist_3 = dijkstra(&edges, 3, find).len() as i32 - 1;
    let dist_left_mid = dijkstra(&edges, left_mid, find).len() as i32 - 1;
    let dist_right_mid = dijkstra(&edges, right_mid, find).len() as i32 - 1;
    build_possible_coordinates(coordinates[&1], dist_1)
        .into_iter()
        .filter(|(x, y)| ((x - coordinates[&2].0).abs() + (y - coordinates[&2].1).abs()) == dist_2)
        .filter(|(x, y)| ((x - coordinates[&3].0).abs() + (y - coordinates[&3].1).abs()) == dist_3)
        .filter(|(x, y)| {
            ((x - left_coordinates.0).abs() + (y - left_coordinates.1).abs()) == dist_left_mid
        })
        .find(|(x, y)| {
            ((x - right_coordinates.0).abs() + (y - right_coordinates.1).abs()) == dist_right_mid
        })
        .unwrap()
}

fn build_possible_coordinates(point: (i32, i32), distance: i32) -> Vec<(i32, i32)> {
    let mut possible_locations: Vec<(i32, i32)> = Vec::new();
    for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        for i in 0..=distance {
            possible_locations.push((point.0 + (dx * (distance - i)), point.1 + (dy * i)));
        }
    }
    possible_locations
}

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

    #[rstest]
    #[case(r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", HashMap::from([(1, (11,20)), (2, (10,22)), (3, (12,20))]), 7, (12,22))]
    fn test_part2(
        #[case] input: &str,
        #[case] coordinates: HashMap<i32, (i32, i32)>,
        #[case] find: i32,
        #[case] expected: (i32, i32),
    ) {
        assert_eq!(part2(input, &coordinates, find), expected);
    }
}
