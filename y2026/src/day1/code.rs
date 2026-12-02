use std::collections::HashMap;

use itertools::Itertools;

#[allow(dead_code)]
fn load_data() -> Vec<usize> {
    std::fs::read_to_string(file!().replace("/code.rs", "/data.txt"))
        .unwrap()
        .lines()
        .filter_map(|s| s.parse::<usize>().ok())
        .collect()
}

pub fn part1() -> Option<usize> {
    let data = load_data();

    let mut map: HashMap<usize, usize> = HashMap::new();

    for num in data {
        *map.entry(num).or_insert(1) += 1;
    }

    Some(
        map.into_iter()
            .sorted_by(|a, b| b.1.cmp(&a.1))
            .map(|(k, _v)| k)
            .take(3)
            .product(),
    )
}

pub fn part2() -> Option<usize> {
    let data = load_data();

    let mut map: HashMap<usize, usize> = HashMap::new();

    for num in data {
        *map.entry(num).or_insert(1) += 1;
    }

    Some(
        map.into_iter()
            .sorted_by(|a, b| b.1.cmp(&a.1))
            .map(|(k, _v)| k)
            .rev()
            .take(3)
            .product(),
    )
}
