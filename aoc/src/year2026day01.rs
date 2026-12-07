use std::{cmp::Reverse, collections::HashMap, fmt::Display, hash::Hash};

use itertools::Itertools;

pub fn parse(input: &str) -> Vec<i32> {
    input
        .split('\n')
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

pub fn part1(ids: &Vec<i32>) -> impl Display {
    let counts = get_counts(ids);
    let sorted: Vec<_> = counts
        .iter()
        .sorted_by_key(|&(_, &count)| Reverse(count))
        .collect();
    let most_common = sorted.iter().take(3);
    let result = most_common.fold(1, |acc, &(&id, _)| acc * id);
    result
}

pub fn part2(ids: &Vec<i32>) -> impl Display {
    let counts = get_counts(ids);
    let sorted: Vec<_> = counts.iter().sorted_by_key(|&(_, &count)| count).collect();
    let least_common = sorted.iter().take(3);
    let result = least_common.fold(1, |acc, &(&id, _)| acc * id);
    result
}

fn get_counts<T: Eq + Hash + Clone>(items: &[T]) -> HashMap<T, usize> {
    let mut map: HashMap<T, usize> = HashMap::new();
    for item in items {
        *map.entry(item.clone()).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {

    #[test]
    fn test() {}
}
