use std::{cmp::Reverse, fmt::Display};

use itertools::Itertools;

type ItemId = i32;

pub fn parse(input: &str) -> Vec<ItemId> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn part1(ids: &[ItemId]) -> impl Display {
    ids.iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| Reverse(count))
        .take(3)
        .map(|(&id, _)| id)
        .product::<i32>()
}

pub fn part2(ids: &[ItemId]) -> impl Display {
    ids.iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| count)
        .take(3)
        .map(|(&id, _)| id)
        .product::<i32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &[i32] = &[3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 123, 234, 456];

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).to_string(), "60")
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).to_string(), "13124592")
    }
}
