#[derive(Debug, Clone, Copy)]
enum Instruction {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Bksp,
}
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use Instruction::*;
use memoize::lazy_static::LazyStatic;

fn parse() -> Vec<Instruction> {
    include_str!("../inputs/2026/day5.input")
        .split_whitespace()
        .map(|s| &s[1..s.len() - 1])
        .map(|s| {
            if s == "bksp" {
                Bksp
            } else if s == "oct" {
                Octal
            } else if let Some((a, b)) = s.split_once("->") {
                Replace(a.parse().unwrap(), b.parse().unwrap())
            } else if let Some(s) = s.strip_prefix("/") {
                Divide(s.parse().unwrap())
            } else if let Some(s) = s.strip_prefix("*") {
                Multiply(s.parse().unwrap())
            } else {
                Append(s.parse().unwrap())
            }
        })
        .collect()
}
static INS: LazyLock<Vec<Instruction>> = LazyLock::new(parse);

fn eval(mut num: i64, ins: &[Instruction]) -> i64 {
    for instruction in ins {
        let new_num: i64 = match *instruction {
            Append(a) => format!("{num}{a}").parse().unwrap(),
            Multiply(a) => num * a,
            Divide(a) => num / a,
            Replace(a, b) => format!("{num}")
                .replace(&format!("{a}"), &format!("{b}"))
                .parse()
                .unwrap(),
            Octal => {
                let mut queue = Vec::new();
                let mut qoutient = num;
                loop {
                    queue.push(qoutient % 8);
                    qoutient /= 8;
                    if qoutient == 0 {
                        break;
                    }
                }
                let mut new_num = 0;
                for (i, val) in queue.into_iter().enumerate() {
                    new_num += val * 10i64.pow(i as u32)
                }
                new_num
            }
            Bksp => {
                let mut fmt = format!("{num}");
                fmt.pop();
                if fmt.is_empty() {
                    0
                } else {
                    fmt.parse().unwrap()
                }
            }
        };
        if new_num <= 9999 {
            num = new_num
        }
    }
    num
}

pub fn part1() -> i64 {
    let parsed = parse();
    let mut nums = BTreeSet::new();
    for a in &parsed {
        for b in &parsed {
            for c in &parsed {
                let ins = [*a, *b, *c];
                let result = eval(0, &ins);
                nums.insert(result);
            }
        }
    }
    nums.into_iter().sum()
}

fn recurse(num: i64, cache: &mut BTreeSet<i64>) {
    for ins in &*INS {
        let num = eval(num, &[*ins]);
        if cache.insert(num) {
            recurse(num, cache);
        }
    }
}

pub fn part2() -> i64 {
    let mut cache = BTreeSet::new();
    recurse(0, &mut cache);
    cache.into_iter().sum()
}
