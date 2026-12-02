use std::{cmp::Ordering, collections::VecDeque};

pub fn part1() -> i64 {
    let mut path = "roygbv".trim().chars().cycle();
    let mut program = include_str!("../inputs/2026/day2.input")
        .trim()
        .chars()
        .collect::<VecDeque<_>>();
    let mut dist = 0;
    _ = path.next();
    while let Some(target) = program.pop_front() {
        while let Some(next) = path.next() {
            dist += 1;
            if next == target {
                break;
            }
        }
    }

    dist
}

fn dist(a: char, b: char) -> i64 {
    if a == b {
        return 6;
    }
    match a {
        'r' => match b {
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        },
        'o' => match b {
            'r' => 5,
            'y' => 1,
            'g' => 2,
            'b' => 3,
            'v' => 4,
            _ => unreachable!(),
        },
        'y' => match b {
            'r' => 4,
            'o' => 5,
            'g' => 1,
            'b' => 2,
            'v' => 3,
            _ => unreachable!(),
        },
        'g' => match b {
            'r' => 3,
            'o' => 4,
            'y' => 5,
            'b' => 1,
            'v' => 2,
            _ => unreachable!(),
        },
        'b' => match b {
            'r' => 2,
            'o' => 3,
            'y' => 4,
            'g' => 5,
            'v' => 1,
            _ => unreachable!(),
        },
        'v' => match b {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}

fn maximize(curr: char, rest: &[char]) -> Vec<char> {
    if rest.is_empty() {
        return Vec::new();
    }
    let most_expensive = (0..rest.len())
        .max_by_key(|i| {
            let mut rest_c = rest.to_vec();
            rest_c.rotate_left(*i);
            dist(curr, rest_c[0])
        })
        .unwrap();
    let mut rest = rest.to_vec();
    rest.rotate_left(most_expensive);

    let mut next_part = maximize(rest[0], &rest[1..]);
    next_part.insert(0, curr);
    next_part
}

fn path() -> impl Iterator<Item = char> + Clone {
    "roygbv".chars().cycle()
}

pub fn part2() -> i64 {
    let mut path = path();
    let program = include_str!("../inputs/2026/day2.input")
        .trim()
        .chars()
        .collect::<Vec<_>>();

    let mut program: VecDeque<_> = maximize('r', &program).into();
    println!("{:?}", program);

    let mut dist = 0;
    _ = path.next();
    while let Some(target) = program.pop_front() {
        while let Some(next) = path.next() {
            dist += 1;
            if next == target {
                break;
            }
        }
    }

    dist
}
