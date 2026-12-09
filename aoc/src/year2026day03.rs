use core::panic;
use std::{
    cmp::max,
    collections::{HashMap, HashSet},
    convert::identity,
    fmt::Display,
    ops::Div,
    todo,
};

/*
    Looking at the puzzle and thinking how it might change for p2 I'm thinking it might
    required a different _pattern_ rather than just 4 trees to make a square, so will
    start the solution with that in mind.

    Will create a struct with collections of trees and gaps (future proofing too),
    mapped by their (x,Y) positions for simple indexing.

    My thought is to use a mask - generate an exhaustive list of vectors to each corner of a square
    from the top left corner, then apply those to the tree locations. Any mask that comes back
    with all trees makes a square, thus satisfies the search criteria
*/

type Point = (usize, usize);

#[derive(Debug)]
pub struct Map {
    width: usize,
    height: usize,
    trees: HashSet<Point>,
    gaps: HashSet<Point>,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Map {
        Map {
            width,
            height,
            trees: HashSet::new(),
            gaps: HashSet::new(),
        }
    }
}

pub fn parse(_input: &str) -> Map {
    let height = _input.lines().count();
    let width = _input.lines().next().unwrap().chars().count();
    _input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars().enumerate().map(move |(x, item)| (x, y, item)))
        .fold(Map::new(width, height), |mut map, (x, y, item)| {
            match item {
                '#' => map.trees.insert((x, y)),
                '.' => map.gaps.insert((x, y)),
                _ => panic!("invalid input char"),
            };
            map
        })
}

pub fn part1(map: &Map) -> impl Display {
    let all_masks = generate_masks(max(map.width, map.height) - 1);
    let mut count = 0;
    for tree in map.trees.iter() {
        for mask in all_masks.iter() {
            if apply_mask(tree, map, &mask) {
                count += 1;
            }
        }
    }
    count
}

/*
    Ok, rotated masks, this kinda played out well for us!
    Now instead of just doing (0,i) (i,0) (i,i) we need to figure out the rotations too

    For example, at 5x5 square we have the full mask list:
        r = 0 => (4, 0) ( 0, 4) (4, 4) - Default
        r = 1 => (3, 1) (-1, 3) (2, 4) - Add (-1, 1) (-1, -1) (-2, 0)
        r = 2 => (2, 2) (-2, 2) (0, 4) - Add (-2, 2) (-2, -2) (-4, 0)

    We should only check <= 90 degrees rotation, as checking other trees will end up double counting,
    this lines up with r <= i / 2
*/

pub fn part2(map: &Map) -> impl Display {
    "part 2 not done"
}

type Mask = ((isize, isize), (isize, isize), (isize, isize));

fn generate_masks(max_size: isize) -> Vec<Mask> {
    (1..max_size).map(|i| ((0, i), (i, 0), (i, i))).collect()
}

fn generate_rotated_masks(max_size: isize) -> Vec<Mask> {
    (1..max_size)
        .flat_map(|i| {
            (0..i.div(2)).map(move |r| ((i - r, 0 + r), (0 - r, i - r), (i - (2 * r), i)))
        })
        .collect()
}

fn apply_mask((xt, yt): &Point, map: &Map, mask: &Mask) -> bool {
    let (a, b, c) = mask;
    [a, b, c]
        .iter()
        .map(|(xp, yp)| map.trees.contains(&(xt + xp, yt + yp)))
        .all(|b| b)
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, collections::HashSet};

    use crate::year2026day03::{Map, apply_mask, generate_masks, generate_rotated_masks};

    fn get_map() -> Map {
        Map {
            width: 4,
            height: 4,
            trees: HashSet::from([(2, 2), (2, 4), (4, 2), (4, 4)]),
            gaps: HashSet::new(),
        }
    }

    #[test]
    fn test_masks() {
        assert_eq!(generate_masks(2), vec![])
    }

    #[test]
    fn test_rotated_masks() {
        assert_eq!(generate_rotated_masks(5), []);
    }

    #[test]
    fn test_apply_mask() {
        let mask = ((0, 2), (2, 0), (2, 2));
        assert_eq!(apply_mask(&(2, 2), &get_map(), &mask), true);
    }
}
