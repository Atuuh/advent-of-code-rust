use std::{fmt::Display, todo};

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

pub fn parse(_input: &str) -> Vec<i32> {
    todo!("parsing not done")
}

pub fn part1(_: &[i32]) -> impl Display {
    "part 1 not done"
}

pub fn part2(_: &[i32]) -> impl Display {
    "part 2 not done"
}

#[cfg(test)]
mod tests {}
