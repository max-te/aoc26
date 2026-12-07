use aoc_runner_derive::aoc;
use good_lp::{ProblemVariables, Solution, SolverModel, constraint, microlp, variable};
use rustc_hash::FxHashMap;

type Coordinate = i16;
type Node<'a> = &'a str;
type Positions<'a> = FxHashMap<&'a str, Position<'a>>;

#[derive(Copy, Clone, Debug)]
enum Position<'inp> {
    Literal((Coordinate, Coordinate)),
    Midpoint(Node<'inp>, Node<'inp>),
    Offset(Node<'inp>, Coordinate, Coordinate),
}

fn parse_positions<'i>(input: &'i str) -> Positions<'i> {
    let mut positions = Positions::default();
    for line in input.lines() {
        let (node, instruction) = line.split_once(" is ").unwrap();
        let pos = parse_position(instruction);
        positions.insert(node, pos);
    }
    positions
}

fn parse_position(instruction: &str) -> Position<'_> {
    match instruction.as_bytes()[0] {
        b'a' => instruction
            .strip_prefix("at ")
            .unwrap()
            .split_once(',')
            .map(|(x, y)| Position::Literal((x.parse().unwrap(), y.parse().unwrap())))
            .unwrap(),
        b'b' => instruction
            .strip_prefix("between ")
            .unwrap()
            .split_once(" and ")
            .map(|(a, b)| Position::Midpoint(a, b))
            .unwrap(),
        b'+' | b'-' => {
            let (offset, refnode) = instruction.split_once(" from ").unwrap();
            let (x, y) = offset.split_once(',').unwrap();
            Position::Offset(
                refnode,
                x.trim_prefix("+").parse().unwrap(),
                y.trim_prefix("+").parse().unwrap(),
            )
        }
        _ => {
            panic!("unknown instruction {instruction}")
        }
    }
}

fn resolve<'i>(positions: &mut Positions<'i>, node: &'i str) -> (Coordinate, Coordinate) {
    let instruction = *positions.get(node).unwrap();
    match instruction {
        Position::Literal(pos) => pos,
        Position::Midpoint(a, b) => {
            let a_pos = resolve(positions, a);
            let b_pos = resolve(positions, b);
            let midpoint = (a_pos.0.midpoint(b_pos.0), a_pos.1.midpoint(b_pos.1));
            positions.insert(node, Position::Literal(midpoint));
            midpoint
        }
        Position::Offset(refnode, dx, dy) => {
            let refpos = resolve(positions, refnode);
            let pos = (refpos.0 + dx, refpos.1 + dy);
            positions.insert(node, Position::Literal(pos));
            pos
        }
    }
}

#[aoc(day7, part1)]
pub fn part1(input: &str) -> String {
    let mut positions = parse_positions(input);
    let shovel = resolve(&mut positions, "SHOVEL");
    format!("{},{}", shovel.0, shovel.1)
}

#[test]
fn part1_exapmle() {
    assert_eq!(
        part1(
            "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
        ),
        "10185,13797"
    );
}

#[aoc(day7, part2)]
pub fn part2(input: &str) -> String {
    part2_inner(input, "X")
}

fn part2_inner(input: &str, target: &str) -> String {
    let lines = input
        .lines()
        .map(|line| {
            let (node, instruction) = line.split_once(" is ").unwrap();
            let pos = parse_position(instruction);
            (node, pos)
        })
        .collect::<Vec<_>>();

    let mut problem = ProblemVariables::new();
    let mut nodes = FxHashMap::default();

    macro_rules! get_vars {
        ($node:tt) => {
            *nodes.entry($node).or_insert_with(|| {
                (
                    problem.add(variable().min(0)),
                    problem.add(variable().min(0)),
                )
            })
        };
    }

    let mut constraints = Vec::with_capacity(lines.len());
    for (node, instruction) in lines {
        let node_var = get_vars!(node);
        match instruction {
            Position::Literal((x, y)) => {
                constraints.push(constraint!(node_var.0 == x));
                constraints.push(constraint!(node_var.1 == y));
            }
            Position::Midpoint(a, b) => {
                let a_var = get_vars!(a);
                let b_var = get_vars!(b);
                constraints.push(constraint!(2 * node_var.0 == a_var.0 + b_var.0));
                constraints.push(constraint!(2 * node_var.1 == a_var.1 + b_var.1));
            }
            Position::Offset(a, dx, dy) => {
                let a_var = get_vars!(a);
                constraints.push(constraint!(node_var.0 == a_var.0 + dx));
                constraints.push(constraint!(node_var.1 == a_var.1 + dy));
            }
        }
    }
    let x_vars = get_vars!(target);
    let result = problem
        .minimise(x_vars.0 + x_vars.1)
        .using(microlp)
        .with_all(constraints)
        .solve()
        .unwrap();
    let x_x = result.value(x_vars.0);
    let x_y = result.value(x_vars.1);
    format!("{x_x},{x_y}")
}

#[test]
fn part2_exapmle() {
    assert_eq!(
        part2_inner(
            "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
            "SHOVEL"
        ),
        "10185,13797"
    );
}
