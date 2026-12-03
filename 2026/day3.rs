#![allow(clippy::needless_range_loop)]

use std::collections::BTreeSet;

use utils::MatrixGet;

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

                let Some('#') = map.mget(ny, x, 0, 0) else {
                    continue;
                };
                let Some('#') = map.mget(ny, nx, 0, 0) else {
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
    let mut uniques = BTreeSet::new();
    for y in 0..map.len() {
        uniques.clear();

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

                    let Some('#') = map.mget(y, x, xd as isize, -(yd as isize)) else {
                        continue;
                    };

                    let Some('#') = map.mget(ny, nx, xd as isize, -(yd as isize)) else {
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
