use std::collections::{HashMap, hash_map::Entry};

use tap::Tap;

pub fn part_one(input: impl AsRef<str>) -> i64 {
    let nums = parse_input(input);

    let cntr: HashMap<_, _> = nums.into_iter().fold(HashMap::new(), |mut prv, n| {
        prv.entry(n).or_insert(0i64).tap_deref_mut(|e| *e += 1);
        prv
    });

    let mut list = cntr
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<_>>()
        .tap_mut(|list| list.sort());

    list.into_iter()
        .rev()
        .take(3)
        .fold(1, |acc, (_freq, n)| acc * n)
}

pub fn part_two(input: impl AsRef<str>) -> i64 {
    let nums = parse_input(input);

    let cntr: HashMap<_, _> = nums.into_iter().fold(HashMap::new(), |mut prv, n| {
        prv.entry(n).or_insert(0i64).tap_deref_mut(|e| *e += 1);
        prv
    });

    let mut list = cntr
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<_>>()
        .tap_mut(|list| list.sort());

    list.into_iter().take(3).fold(1, |acc, (_freq, n)| acc * n)
}

fn parse_input(input: impl AsRef<str>) -> Vec<i64> {
    input
        .as_ref()
        .lines()
        .map(|l| l.parse::<i64>().ok())
        .collect::<Option<_>>()
        .unwrap()
}
