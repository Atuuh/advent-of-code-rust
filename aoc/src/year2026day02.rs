use std::{fmt::Display, iter::once};

use itertools::Itertools;

use crate::year2026day02::Waypoint::*;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl TryFrom<char> for Waypoint {
    type Error = u32;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::R),
            'o' => Ok(Waypoint::O),
            'y' => Ok(Waypoint::Y),
            'g' => Ok(Waypoint::G),
            'b' => Ok(Waypoint::B),
            'v' => Ok(Waypoint::V),
            _ => Result::Err(0),
        }
    }
}

pub fn parse(_input: &str) -> Vec<Waypoint> {
    _input.chars().map(|c| c.try_into().unwrap()).collect()
}

pub fn part1(program: &[Waypoint]) -> impl Display {
    once(&Waypoint::R)
        .chain(program.into_iter())
        .zip(program.iter())
        .fold(0, |acc, (prev, next)| acc + get_distance(prev, next))
}

const PRIORITY: &[Waypoint] = &[R, V, B, G, Y, O];

pub fn part2(program: &[Waypoint]) -> impl Display {
    let rearranged_program: Vec<Waypoint> = program
        .iter()
        .sorted_by_key(|a| PRIORITY.iter().position(|b| *a == b))
        .copied()
        .collect();
    once(&Waypoint::R)
        .chain(rearranged_program.iter())
        .zip(rearranged_program.iter())
        .fold(0, |acc, (prev, next)| acc + get_distance(prev, next))
}

fn get_distance(from: &Waypoint, to: &Waypoint) -> usize {
    let from_index = get_index(from);
    let to_index = get_index(to);
    if to_index > from_index {
        to_index - from_index
    } else {
        to_index + 6 - from_index
    }
}

fn get_index(waypoint: &Waypoint) -> usize {
    match waypoint {
        Waypoint::R => 0,
        Waypoint::O => 1,
        Waypoint::Y => 2,
        Waypoint::G => 3,
        Waypoint::B => 4,
        Waypoint::V => 5,
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&[O, B, B, V, B]).to_string(), "16");
        assert_eq!(part1(&[R, O, Y, G, B, V]).to_string(), "11");
        assert_eq!(part1(&[V, B, G, Y, O, R]).to_string(), "30");
        assert_eq!(part1(&[V, V, V, V, V, V]).to_string(), "35");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&[R, Y, B, R, Y, B]).to_string(), "32");
        assert_eq!(part2(&[V, R, V, B, V, G]).to_string(), "33");
        assert_eq!(part2(&[G, R, O, O, V, Y, Y, O, Y, O]).to_string(), "55");
        assert_eq!(
            part2(&[R, O, Y, G, B, V, R, O, Y, G, B, V, R, O, Y, G, B, V]).to_string(),
            "103"
        );
    }

    #[test]
    fn test_get_distance() {
        assert_eq!(get_distance(&R, &O), 1, "R => O distance is 1");
        assert_eq!(get_distance(&O, &Y), 1, "O => Y distance is 1");
        assert_eq!(get_distance(&Y, &G), 1, "Y => G distance is 1");
        assert_eq!(get_distance(&G, &B), 1, "G => B distance is 1");
        assert_eq!(get_distance(&B, &V), 1, "B => V distance is 1");
        assert_eq!(get_distance(&V, &R), 1, "V => R distance is 1");

        assert_eq!(get_distance(&R, &R), 6, "R => R distance is 6");
        assert_eq!(get_distance(&O, &O), 6, "O => O distance is 6");
        assert_eq!(get_distance(&Y, &Y), 6, "Y => Y distance is 6");
        assert_eq!(get_distance(&G, &G), 6, "G => G distance is 6");
        assert_eq!(get_distance(&B, &B), 6, "B => B distance is 6");
        assert_eq!(get_distance(&V, &V), 6, "V => V distance is 6");
    }
}
