use std::collections::BTreeMap;

pub fn part1() -> i64 {
    let input = include_str!("../inputs/2026/day1.input");
    let mut bunch: BTreeMap<i64, i64> = BTreeMap::new();
    for num in input.lines().map(|s| s.parse::<i64>().unwrap()) {
        *bunch.entry(num).or_default() += 1;
    }
    let mut data = bunch.into_iter().collect::<Vec<_>>();
    data.sort_by_key(|d| -d.1);
    data[0].0 * data[1].0 * data[2].0
}
pub fn part2() -> i64 {
    let input = include_str!("../inputs/2026/day1.input");
    let mut bunch: BTreeMap<i64, i64> = BTreeMap::new();
    for num in input.lines().map(|s| s.parse::<i64>().unwrap()) {
        *bunch.entry(num).or_default() += 1;
    }
    let mut data = bunch.into_iter().collect::<Vec<_>>();
    data.sort_by_key(|d| d.1);
    data[0].0 * data[1].0 * data[2].0
}
