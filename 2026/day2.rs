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
fn c_to_i(c: char) -> i64 {
    match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => unreachable!(),
    }
}

fn dist(a: char, b: char) -> i64 {
    if a == b {
        return 6;
    }
    match a {
        'r' => c_to_i(b),
        'o' => (c_to_i(b) + 1) % 6,
        'y' => (c_to_i(b) + 2) % 6,
        'g' => (c_to_i(b) + 3) % 6,
        'b' => (c_to_i(b) + 4) % 6,
        'v' => (c_to_i(b) + 5) % 6,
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
