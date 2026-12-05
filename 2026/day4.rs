use std::collections::VecDeque;

fn verify(line: &[char], instruction: &[char]) -> bool {
    if instruction.is_empty() || instruction.len() > line.len() {
        return false;
    }
    for (c, i) in line.iter().zip(instruction.iter().cycle()) {
        if *c == '?' {
            continue;
        }
        if *c != *i {
            return false;
        }
    }
    true
}

const CHARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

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
    println!();

    for i in 1..line.len() {
        let ins: VecDeque<_> = line[0..i].to_vec().into();
        println!(
            "testing {:?} with {:?}",
            line.iter().copied().collect::<String>(),
            ins.iter().collect::<String>()
        );
        let len = ins.len();
        if solve(line, ins) {
            return len;
        }
    }

    // for i in 1..line.len() {
    //     println!(
    //         "testing {:?} with {:?}",
    //         line.iter().copied().collect::<String>(),
    //         line[0..i].iter().collect::<String>()
    //     );
    //     if solve(line, line[0..i].iter().copied().cycle()) {
    //         return i;
    //     }
    // }
    println!("none worked :(");
    line.len()
}

pub fn part1() -> usize {
    include_str!("../inputs/2026/day4.input")
        .trim()
        .lines()
        .map(|s| {
            let ans = solver(&s.chars().collect::<Vec<_>>());
            println!("{s}: {ans:?}");
            ans
        })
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

    // let window = [1, 2, 3, 4, 5, 6];
    // for i in 0..window.len() {
    //     for j in (i + 1)..(window.len() + 1) {
    //         println!("{:?}", &window[i..j]);
    //     }
    // }

    // 0
}
