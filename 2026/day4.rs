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

fn solve(line: &[char], curr_ins: Vec<char>, max_len: usize) -> Option<usize> {
    let mut to_check = Vec::new();
    // println!("{}", curr_ins.len());
    for s in CHARS {
        let mut ins = curr_ins.clone();
        let len = ins.len();
        ins.push(s);

        let next_char = line.get(len);
        if next_char != Some(&'?') && Some(&s) != line.get(len) {
            continue;
        }
        if ins.len() > line.len() {
            return None;
        }
        if verify(line, &ins) {
            return Some(ins.len());
        }
        if curr_ins.len() != max_len {
            to_check.push(ins)
        }
    }

    let mut solution: Option<usize> = None;
    for ins in to_check {
        if let Some(sol) = solve(line, ins, max_len) {
            if let Some(sol2) = solution {
                if sol < sol2 {
                    solution = Some(sol);
                } else {
                    solution = Some(sol2)
                }
            } else {
                solution = Some(sol)
            }
        }
    }
    solution
}

fn solver(line: &[char]) -> usize {
    for i in (1..).step_by(1) {
        println!("max depth {i}");
        if let Some(solution) = solve(line, Vec::new(), i) {
            return solution;
        }
    }
    100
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
