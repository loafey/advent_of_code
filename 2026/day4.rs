use std::collections::VecDeque;

fn solve(mut line: &[char], mut instructions: VecDeque<char>) -> bool {
    while !line.is_empty() {
        let instruction = instructions.pop_front().unwrap();

        if instruction == '?' || line[0] == instruction {
            instructions.push_back(line[0]);
            line = &line[1..];
        } else if line[0] == '?' {
            instructions.push_back(instruction);
            line = &line[1..];
        } else if line[0] != instruction {
            return false;
        }
    }
    true
}

fn solver(line: &[char]) -> usize {
    for i in 1..line.len() {
        let ins: VecDeque<_> = line[0..i].to_vec().into();
        let len = ins.len();
        if solve(line, ins) {
            return len;
        }
    }

    line.len()
}

pub fn part1() -> usize {
    include_str!("../inputs/2026/day4.input")
        .trim()
        .lines()
        .map(|s| solver(&s.chars().collect::<Vec<_>>()))
        .sum()
}

pub fn part2() -> usize {
    let code = include_str!("../inputs/2026/day4.input")
        .trim()
        .lines()
        .collect::<String>()
        .chars()
        .collect::<Vec<_>>();
    solver(&code)
}
