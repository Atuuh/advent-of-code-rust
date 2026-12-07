use std::{cmp::Reverse, fmt::Display};

use itertools::Itertools;

pub fn parse(input: &str) -> Vec<i32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn part1(ids: &Vec<i32>) -> impl Display {
    let counts = ids.iter().counts();
    let sorted: Vec<_> = counts
        .iter()
        .sorted_by_key(|&(_, &count)| Reverse(count))
        .collect();
    let most_common = sorted.iter().take(3);
    let result = most_common.fold(1, |acc, &(&id, _)| acc * id);
    result
}

pub fn part2(ids: &Vec<i32>) -> impl Display {
    let counts = ids.iter().counts();
    let sorted: Vec<_> = counts.iter().sorted_by_key(|&(_, &count)| count).collect();
    let least_common = sorted.iter().take(3);
    let result = least_common.fold(1, |acc, &(&id, _)| acc * id);
    result
}

#[cfg(test)]
mod tests {

    #[test]
    fn test() {}
}
