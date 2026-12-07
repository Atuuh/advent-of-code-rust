use std::{cmp::Reverse, fmt::Display, hash::Hash};

use itertools::{Itertools, rev};

type ItemId = i32;

pub fn parse(input: &str) -> Vec<ItemId> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn part1(ids: &[ItemId]) -> impl Display {
    sorted_counts(ids)
        .take(3)
        .map(|(&id, _)| id)
        .product::<i32>()
}

pub fn part2(ids: &[ItemId]) -> impl Display {
    sorted_counts(ids)
        .rev()
        .take(3)
        .map(|(&id, _)| id)
        .product::<i32>()
}

/// Counts occurances of each item in `items` giving a tuple of `(item, count)` sorted by decreasing count.
fn sorted_counts<T: Eq + Hash + Ord>(items: &[T]) -> std::vec::IntoIter<(&T, usize)> {
    items
        .iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(item, count)| (Reverse(count), item))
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
