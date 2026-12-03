#![allow(clippy::needless_range_loop)]

use std::collections::{BTreeSet, HashMap, HashSet};

pub fn part1() -> i64 {
    let map = include_str!("../inputs/2026/day3.input")
        .trim()
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut squares = 0;
    for y in 0..map.len() {
        for x in 0..map.len() {
            let '#' = map[y][x] else { continue };
            for nx in (x + 1)..map.len() {
                let '#' = map[y][nx] else { continue };

                let ny = y + (nx - x);

                let Some('#') = map.get(ny).and_then(|m| m.get(x)) else {
                    continue;
                };
                let Some('#') = map.get(ny).and_then(|m| m.get(nx)) else {
                    continue;
                };
                squares += 1;
            }
        }
    }

    squares
}
pub fn part2() -> i64 {
    let map = include_str!("../inputs/2026/day3.input")
        .trim()
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut squares = 0;
    let mut uniques = HashSet::new();
    for y in 0..map.len() {
        for x in 0..map.len() {
            let '#' = map[y][x] else { continue };

            for ny in y..map.len() {
                for nx in x..map[ny].len() {
                    if x == nx && y == ny {
                        continue;
                    };

                    let '#' = map[ny][nx] else { continue };
                    let yd = y.max(ny) - y.min(ny);
                    let xd = x.max(nx) - x.min(nx);

                    let Some('#') = map.get(y + xd).and_then(|m| m.get(x - yd)) else {
                        continue;
                    };

                    let Some('#') = map.get(ny + xd).and_then(|m| m.get(nx - yd)) else {
                        continue;
                    };

                    if !uniques.insert(BTreeSet::from([
                        (y, x),
                        (ny, nx),
                        (y + xd, x - yd),
                        (ny + xd, nx - yd),
                    ])) {
                        continue;
                    };

                    squares += 1;
                }
            }
        }
    }

    squares
}
