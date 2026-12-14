use crate::util;
use cspuz_core::sat::Backend;
use cspuz_rs::graph;
use cspuz_rs::items::{Arrow, NumberedArrow};
use cspuz_rs::serializer::{
    problem_to_url, url_to_problem, Choice, Combinator, Grid, MaybeSkip, NumberedArrowCombinator,
    Optionalize, Spaces,
};
use cspuz_rs::solver::{count_true, BoolVar, Config, IntVar, Solver};

pub fn solve_firefly(
    clues: &[Vec<Option<NumberedArrow>>],
) -> Option<graph::BoolGridEdgesIrrefutableFacts> {
    let (h, w) = util::infer_shape(clues);

    // With no fireflies the empty drawing is feasible, and every edge
    // belongs to a possible directed 2x2 loop. Thus no edge is fixed.
    if h >= 2 && w >= 2 && clues.iter().flatten().all(Option::is_none) {
        return Some(graph::BoolGridEdgesIrrefutableFacts {
            horizontal: vec![vec![None; w - 1]; h],
            vertical: vec![vec![None; w]; h - 1],
        });
    }

    // Prefer counterexamples that refute many undecided edges at once.
    // Keep Solver::new's encoding and leave other backends unchanged.
    let mut config = Config {
        use_log_encoding: false,
        ..Config::default()
    };
    if matches!(config.backend, Backend::Glucose) {
        config.optimize_polarity = true;
    }
    let mut solver = Solver::with_config(config);
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);

    let line_ul = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    let line_dr = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    solver.add_expr(
        is_line
            .as_sequence()
            .iff(line_ul.as_sequence() | line_dr.as_sequence()),
    );
    solver.add_expr(!(line_ul.as_sequence() & line_dr.as_sequence()));

    // Every used vertex has outdegree one, so each weak component has
    // exactly one directed cycle. Connect the used edges directly, allowing
    // several beams to end at the same firefly.
    let (edges, grid) = is_line.representation();
    if edges.is_empty() {
        // The old model required exactly one edge to be exempt from ranking.
        return None;
    }
    graph::active_vertices_connected(&mut solver, &edges, &grid.line_graph());

    let mut arrivals = vec![];
    let mut n_fireflies = 0;
    let mut max_n_turn = 0;
    for y in 0..h {
        for x in 0..w {
            if let Some((_, n)) = clues[y][x] {
                n_fireflies += 1;
                max_n_turn = max_n_turn.max(n);
            }
        }
    }
    let n_turn_unknown = max_n_turn + 1;
    let n_turn_horizontal = &solver.int_var_2d((h, w - 1), 0, max_n_turn + 1);
    let n_turn_vertical = &solver.int_var_2d((h - 1, w), 0, max_n_turn + 1);

    for y in 0..h {
        for x in 0..w {
            let mut adj: [Option<(BoolVar, BoolVar, IntVar)>; 4] = [None, None, None, None];

            if y > 0 {
                adj[0] = Some((
                    line_dr.vertical.at((y - 1, x)),
                    line_ul.vertical.at((y - 1, x)),
                    n_turn_vertical.at((y - 1, x)),
                ));
            }
            if y < h - 1 {
                adj[1] = Some((
                    line_ul.vertical.at((y, x)),
                    line_dr.vertical.at((y, x)),
                    n_turn_vertical.at((y, x)),
                ));
            }
            if x > 0 {
                adj[2] = Some((
                    line_dr.horizontal.at((y, x - 1)),
                    line_ul.horizontal.at((y, x - 1)),
                    n_turn_horizontal.at((y, x - 1)),
                ));
            }
            if x < w - 1 {
                adj[3] = Some((
                    line_ul.horizontal.at((y, x)),
                    line_dr.horizontal.at((y, x)),
                    n_turn_horizontal.at((y, x)),
                ));
            }

            if let Some((dir, n)) = clues[y][x] {
                let out_idx = match dir {
                    Arrow::Unspecified => panic!(),
                    Arrow::Up => 0,
                    Arrow::Down => 1,
                    Arrow::Left => 2,
                    Arrow::Right => 3,
                };
                if adj[out_idx].is_none() {
                    return None;
                }
                let (_, out_edge, n_turn) = adj[out_idx].as_ref().unwrap();
                solver.add_expr(out_edge);
                solver.add_expr(n_turn.eq(if n < 0 { n_turn_unknown } else { n }));

                for i in 0..4 {
                    if i == out_idx {
                        continue;
                    }
                    if let Some((in_edge_i, out_edge_i, n_turn_i)) = adj[i].as_ref() {
                        if n_fireflies == 1 {
                            arrivals.push(in_edge_i.clone());
                        }
                        solver.add_expr(!out_edge_i);
                        solver
                            .add_expr(in_edge_i.imp(n_turn_i.eq(0) | n_turn_i.eq(n_turn_unknown)));
                    }
                }
            } else {
                let mut in_edges = vec![];
                let mut out_edges = vec![];
                for elm in &adj {
                    if let Some((in_edge, out_edge, _)) = elm {
                        in_edges.push(in_edge);
                        out_edges.push(out_edge);
                    }
                }
                solver.add_expr(count_true(&in_edges).le(1));
                solver.add_expr(count_true(&in_edges).eq(count_true(&out_edges)));

                for i in 0..4 {
                    for j in 0..4 {
                        if i != j {
                            if let (
                                Some((in_edge_i, _, n_turn_i)),
                                Some((_, out_edge_j, n_turn_j)),
                            ) = (&adj[i], &adj[j])
                            {
                                if i / 2 == j / 2 {
                                    solver.add_expr(
                                        (in_edge_i & out_edge_j).imp(n_turn_i.eq(n_turn_j)),
                                    );
                                } else {
                                    solver.add_expr((in_edge_i & out_edge_j).imp(
                                        (n_turn_i.eq(n_turn_unknown) & n_turn_j.eq(n_turn_unknown))
                                            | (n_turn_i.eq(n_turn_j + 1)),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // With a single firefly its beam must return to it. Stating this
    // explicitly helps on sparse boards. With several fireflies the global
    // incoming count can slow down search, and individual counts may vary.
    if n_fireflies == 1 {
        solver.add_expr(count_true(&arrivals).eq(1));
    }

    solver.irrefutable_facts().map(|f| f.get(is_line))
}

type Problem = Vec<Vec<Option<NumberedArrow>>>;

fn combinator() -> impl Combinator<Problem> {
    MaybeSkip::new(
        "b/",
        Grid::new(Choice::new(vec![
            Box::new(Optionalize::new(NumberedArrowCombinator)),
            Box::new(Spaces::new(None, 'a')),
        ])),
    )
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    problem_to_url(combinator(), "firefly", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["firefly"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        let mut problem = vec![vec![None; 5]; 6];
        problem[1][1] = Some((Arrow::Up, -1));
        problem[1][3] = Some((Arrow::Right, 3));
        problem[2][1] = Some((Arrow::Right, -1));
        problem[2][3] = Some((Arrow::Right, 2));
        problem[3][1] = Some((Arrow::Down, -1));
        problem[3][3] = Some((Arrow::Left, 2));
        problem[5][1] = Some((Arrow::Left, -1));
        problem
    }

    #[test]
    fn test_firefly_problem() {
        let problem = problem_for_tests();
        let ans = solve_firefly(&problem);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [0, 1, 0, 1],
                [1, 0, 1, 1],
                [0, 1, 1, 1],
                [0, 0, 1, 1],
                [0, 0, 0, 0],
                [1, 1, 0, 0],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 1, 1, 1, 1],
                [1, 0, 0, 0, 0],
                [1, 0, 0, 0, 1],
                [1, 1, 1, 0, 0],
                [1, 1, 1, 0, 0],
            ]),
        };
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_firefly_empty_board() {
        for (h, w) in [(2, 2), (2, 5), (4, 2), (8, 8), (10, 10)] {
            let facts = solve_firefly(&vec![vec![None; w]; h]).unwrap();
            assert_eq!(facts.horizontal, vec![vec![None; w - 1]; h]);
            assert_eq!(facts.vertical, vec![vec![None; w]; h - 1]);
        }

        // A single row or column cannot contain a cycle.
        let row = solve_firefly(&[vec![None; 3]]).unwrap();
        assert_eq!(row.horizontal, vec![vec![Some(false); 2]]);
        let column = solve_firefly(&vec![vec![None]; 3]).unwrap();
        assert_eq!(column.vertical, vec![vec![Some(false)]; 2]);
        assert!(solve_firefly(&[vec![None]]).is_none());
    }

    #[test]
    fn test_firefly_single_return() {
        // The only possible route is the perimeter, with three turns.
        let mut clues = vec![vec![None; 2]; 2];
        clues[0][0] = Some((Arrow::Down, 3));
        let facts = solve_firefly(&clues).unwrap();
        assert_eq!(facts.horizontal, vec![vec![Some(true)]; 2]);
        assert_eq!(facts.vertical, vec![vec![Some(true); 2]]);
        clues[0][0] = Some((Arrow::Down, 2));
        assert!(solve_firefly(&clues).is_none());
    }

    #[test]
    fn test_firefly_separate_cycles() {
        use Arrow::*;
        // Two forced 2x2 cycles cannot belong to one connected solution.
        let row = |a, b| vec![Some((a, 0)), Some((b, 0)), Some((a, 0)), Some((b, 0))];
        assert!(solve_firefly(&[row(Right, Down), row(Up, Left)]).is_none());
    }

    #[test]
    fn test_firefly_two_arrivals() {
        // A square with a fifth firefly feeding into its top-right corner.
        use Arrow::*;
        let clues = [
            vec![Some((Right, 0)), Some((Down, 0)), Some((Left, 0))],
            vec![Some((Up, 0)), Some((Left, 0)), None],
        ];
        let facts = solve_firefly(&clues).unwrap();
        assert_eq!(facts.horizontal[0], [Some(true), Some(true)]);
        assert_eq!(facts.horizontal[1], [Some(true), Some(false)]);
        assert_eq!(facts.vertical[0], [Some(true), Some(true), Some(false)]);
    }

    #[test]
    fn test_firefly_multiple_routes() {
        use Arrow::*;
        let mut clues = vec![vec![None; 4]; 4];
        for (y, x, dir) in [(0, 0, Right), (0, 3, Down), (3, 3, Left), (3, 0, Up)] {
            clues[y][x] = Some((dir, -1));
        }
        let facts = solve_firefly(&clues).unwrap();
        assert_eq!(facts.horizontal[0][0], Some(true));
        assert_eq!(facts.vertical[0][0], Some(true));
        assert_eq!(facts.horizontal[0][1], None);
    }

    #[test]
    fn test_firefly_serializer() {
        let problem = problem_for_tests();
        let url = "https://puzz.link/p?firefly/5/6/f1.a43b4.a42b2.a32g3.c";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
