use aoc_runner_derive::aoc;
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
        let pos = match instruction.as_bytes()[0] {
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
        };

        positions.insert(node, pos);
    }
    positions
}

fn calculate<'i>(positions: &mut Positions<'i>, node: &'i str) -> (Coordinate, Coordinate) {
    let instruction = *positions.get(node).unwrap();
    match instruction {
        Position::Literal(pos) => pos,
        Position::Midpoint(a, b) => {
            let a_pos = calculate(positions, a);
            let b_pos = calculate(positions, b);
            let midpoint = (a_pos.0.midpoint(b_pos.0), a_pos.1.midpoint(b_pos.1));
            positions.insert(node, Position::Literal(midpoint));
            midpoint
        }
        Position::Offset(refnode, dx, dy) => {
            let refpos = calculate(positions, refnode);
            let pos = (refpos.0 + dx, refpos.1 + dy);
            positions.insert(node, Position::Literal(pos));
            pos
        }
    }
}

#[aoc(day7, part1)]
pub fn part1(input: &str) -> String {
    let mut positions = parse_positions(input);
    let shovel = calculate(&mut positions, "SHOVEL");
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
