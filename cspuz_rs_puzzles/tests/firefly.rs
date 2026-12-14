//! Run with cargo test --release -p cspuz_rs_puzzles --test firefly -- --ignored --nocapture
use cspuz_rs_puzzles::puzzles::firefly::{deserialize_problem, solve_firefly};
use std::time::Instant;

#[test]
#[ignore = "includes long-running uniqueness proofs"]
fn firefly_unique_boards() {
    check_boards(include_str!("firefly.txt"));
}

#[test]
#[ignore = "includes long-running multiple-solution proofs"]
fn firefly_multiple_boards() {
    check_boards(include_str!("firefly_multiple.txt"));
}

fn check_boards(cases: &str) {
    // Reference answers from the rank model (90e6252), horizontal then
    // vertical edges, each in row-major order. Check every edge, not just
    // the number of confirmed lines.
    for (index, case) in cases.lines().enumerate() {
        let (url, expected) = case.split_once(' ').unwrap();
        let clues = deserialize_problem(url).unwrap();
        let start = Instant::now();
        let facts = solve_firefly(&clues).expect(url);
        let elapsed = start.elapsed();
        let answer: String = facts
            .horizontal
            .iter()
            .chain(&facts.vertical)
            .flatten()
            .map(|edge| match edge {
                Some(true) => '1',
                Some(false) => '0',
                None => '?',
            })
            .collect();
        assert_eq!(answer, expected, "{url}");
        eprintln!("{} {elapsed:?} {url}", index + 1);
    }
}
