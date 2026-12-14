use cspuz_rs_puzzles::puzzles::yajilin::{deserialize_problem, solve_yajilin};

#[test]
fn sparse_multiple_solutions() {
    check_board(
        "https://pzprxs.vercel.app/p?yajilin/6/6/n41u",
        "???????????00?????????????????????????0?????0????????????????0??0?0????0??0?????????0????0?0??0?",
    );
}

#[test]
#[ignore = "large sparse boards, run in release mode"]
fn large_sparse_boards() {
    for case in include_str!("yajilin.txt").lines() {
        let (url, expected) = case.split_once(' ').unwrap();
        check_board(url, expected);
    }
}

fn check_board(url: &str, expected: &str) {
    // Reference model (90e6252), row-major within each answer key.
    let (outside, clues) = deserialize_problem(url).unwrap();
    let (lines, black) = solve_yajilin(outside, &clues).expect(url);
    let answer: String = lines
        .horizontal
        .iter()
        .chain(&lines.vertical)
        .chain(&black)
        .flatten()
        .map(|value| match value {
            Some(true) => '1',
            Some(false) => '0',
            None => '?',
        })
        .collect();
    assert_eq!(answer, expected, "{url}");
}
