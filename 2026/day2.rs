use std::{arch::naked_asm, collections::VecDeque};

fn solve(mut program: VecDeque<char>) -> i64 {
    let mut path = "roygbv".trim().chars().cycle();
    let mut dist = 0;
    _ = path.next();

    while let Some(target) = program.pop_front() {
        #[expect(clippy::while_let_on_iterator)]
        while let Some(next) = path.next() {
            dist += 1;
            if next == target {
                break;
            }
        }
    }

    dist
}

pub fn part1() -> i64 {
    let program = include_str!("../inputs/2026/day2.input")
        .trim()
        .chars()
        .collect::<VecDeque<_>>();

    solve(program)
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

fn max(iter: impl Iterator<Item = usize>, check: impl Fn(usize) -> i64) -> usize {
    let mut max = (0, 0);
    for i in iter {
        let result = check(i);
        if result == 6 {
            return i;
        } else if max.1 < result {
            max = (i, result)
        }
    }
    max.0
}

fn maximize(curr: char, rest: &mut [char], answer: &mut [char]) {
    if rest.is_empty() {
        return;
    }
    answer[0] = curr;
    let most_expensive = max(0..rest.len(), |i| dist(curr, rest[i]));
    rest.rotate_left(most_expensive);

    maximize(rest[0], &mut rest[1..], &mut answer[1..]);
}

pub fn part2() -> i64 {
    let mut program = include_str!("../inputs/2026/day2.input")
        .trim()
        .chars()
        .collect::<Vec<_>>();
    let mut answer = vec![' '; program.len()];
    maximize('r', &mut program, &mut answer);
    solve(answer.into())
}
