fn solve(program: &[char]) -> i64 {
    let mut path = "roygbv".trim().chars().cycle();
    let mut dist = 0;
    _ = path.next();

    for target in program {
        // TODO: make this more mathy :)
        #[expect(clippy::while_let_on_iterator)]
        while let Some(next) = path.next() {
            dist += 1;
            if next == *target {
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
        .collect::<Vec<_>>();

    solve(&program)
}

fn c_to_i(c: &char) -> i64 {
    match *c {
        'r' => 1,
        'v' => 2,
        'b' => 3,
        'g' => 4,
        'y' => 5,
        _ => 6,
    }
}

pub fn part2() -> i64 {
    let mut program = include_str!("../inputs/2026/day2.input")
        .trim()
        .chars()
        .collect::<Vec<_>>();
    program.sort_by_key(c_to_i);
    solve(&program)
}
