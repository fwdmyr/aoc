use crate::common::Error;
use std::cmp::Reverse;
use std::collections::HashMap;

fn parse_lines(lines: Vec<&str>) -> Vec<u64> {
    lines
        .into_iter()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

fn solve_impl<K, F>(lines: Vec<&str>, key_fn: F) -> Result<u64, Error>
where
    K: Ord,
    F: Fn(&(u64, u64)) -> K,
{
    let ids = parse_lines(lines);
    let mut counts_map = HashMap::new();
    for id in ids {
        *counts_map.entry(id).or_insert(0) += 1;
    }
    let mut counts_tuples = counts_map.into_iter().collect::<Vec<(u64, u64)>>();
    counts_tuples.sort_by_key(key_fn);
    debug_assert!(counts_tuples.len() >= 3);
    let res = counts_tuples
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product();
    Ok(res)
}

pub fn part1(lines: Vec<&str>) -> Result<u64, Error> {
    solve_impl(lines, |(_, count)| Reverse(*count))
}

pub fn part2(lines: Vec<&str>) -> Result<u64, Error> {
    solve_impl(lines, |(_, count)| *count)
}
