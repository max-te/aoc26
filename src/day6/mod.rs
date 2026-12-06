use std::ops::{Add, Mul, Sub};

use aoc_runner_derive::aoc;
use heapless::Vec as SVec;
use num_traits::Zero;

use crate::util::parse_initial_digits_unsigned;

type LightId = u16;
const MAX_NODE_ID: usize = 3000; // Probably 2026, but eh.

struct Delta4Graph {
    adjacencies: Vec<Option<SVec<LightId, 4, u8>>>,
    node_count: usize,
}

impl Delta4Graph {
    fn with_capacity(capacity: usize) -> Self {
        Delta4Graph {
            adjacencies: vec![None; capacity],
            node_count: 0,
        }
    }

    fn add_node_if_not_exists(&mut self, idx: LightId) {
        let slot = &mut self.adjacencies[idx as usize];
        if slot.is_none() {
            *slot = Some(SVec::new());
            self.node_count += 1;
        }
    }

    fn neighbors(&self, idx: LightId) -> &SVec<LightId, 4, u8> {
        self.adjacencies[idx as usize]
            .as_ref()
            .expect("node should exist")
    }

    fn add_edge(&mut self, from: LightId, to: LightId) {
        self.adjacencies[from as usize]
            .as_mut()
            .unwrap()
            .push(to)
            .expect("should no more than 4 neighbors");
        self.adjacencies[to as usize]
            .as_mut()
            .unwrap()
            .push(from)
            .expect("should no more than 4 neighbors");
    }

    fn nodes(&self) -> impl Iterator<Item = LightId> {
        self.adjacencies
            .iter()
            .enumerate()
            .filter_map(|(i, adj)| adj.as_ref().map(|_| i as LightId))
            .take(self.node_count) // Short-circuits empty slots at the end
    }

    fn node_count(&self) -> usize {
        self.node_count
    }

    fn contains_edge(&self, from: LightId, to: LightId) -> bool {
        self.adjacencies[from as usize]
            .as_ref()
            .is_some_and(|adj| adj.contains(&to))
    }
}

fn parse_graph(input: &str) -> Delta4Graph {
    let input = input.as_bytes();
    let mut cursor = 0;
    let mut net = Delta4Graph::with_capacity(MAX_NODE_ID);
    while cursor < input.len() {
        let (source, source_digits) = parse_initial_digits_unsigned(&input[cursor..]);
        net.add_node_if_not_exists(source);

        cursor += source_digits;
        while cursor < input.len() && input[cursor] != b'\n' {
            cursor += 1;
            let (target, target_digits) = parse_initial_digits_unsigned(&input[cursor..]);
            net.add_node_if_not_exists(target);
            net.add_edge(source, target);
            cursor += target_digits;
        }
        cursor += 1;
    }
    net
}

#[aoc(day6, part1)]
pub fn part1(input: &str) -> LightId {
    let graph = parse_graph(input);
    let size = graph.node_count().isqrt();
    // 1. Find a corner:
    let corner = graph
        .nodes()
        .find(|&node| graph.neighbors(node).len() == 2)
        .unwrap();
    // 2. Walk to the next corner:
    let mut path = Vec::with_capacity(size);
    path.push(corner);
    let mut neighbor = graph.neighbors(corner)[0];
    let next_corner = 'corner: loop {
        let prev = path.last();
        for &next_neighbor in graph.neighbors(neighbor) {
            if Some(&next_neighbor) == prev {
                continue;
            }
            let next_neighbor_degree = graph.neighbors(next_neighbor).len();
            if next_neighbor_degree == 2 {
                path.push(neighbor);
                break 'corner next_neighbor;
            }
            if next_neighbor_degree == 3 {
                path.push(neighbor);
                neighbor = next_neighbor;
                continue 'corner;
            }
        }
        unreachable!("Walk to next corner should progress at {neighbor:?}");
    };
    path.push(next_corner);
    // 3. Take the midway node, and its neighbors
    let midway = path[size / 2];
    let mut left = path[size / 2 - 1];
    let mut right = path[size / 2 + 1];
    // 4. Walk across the grid from midway, guarded by left and right
    let mut prev = midway;
    let mut head = midway;
    for _ in 0..size / 2 {
        let next = *graph
            .neighbors(head)
            .iter()
            .find(|&&n| n != left && n != right && n != prev)
            .unwrap();
        prev = head;
        head = next;
        left = *graph
            .neighbors(head)
            .into_iter()
            .find(|&&n| n != prev && graph.contains_edge(left, n))
            .unwrap();
        right = *graph
            .neighbors(head)
            .into_iter()
            .find(|&&n| n != prev && graph.contains_edge(right, n))
            .unwrap();
    }
    head
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> String {
    let graph = parse_graph(input);
    let size = graph.node_count().isqrt();
    let mut positions = vec![None; MAX_NODE_ID];
    let corner = graph
        .nodes()
        .find(|&node| graph.neighbors(node).len() == 2)
        .unwrap();
    positions[corner as usize] = Some((0, 0));
    let mut path = Vec::with_capacity(graph.node_count());
    path.push(corner);
    let mut x: i8 = 0;
    let mut y: i8 = 0;
    let isize = size as i8;
    // Walk the first border
    for _ in 1..size {
        x += 1;
        let head = *path.last().unwrap();
        let prev = if path.len() > 1 {
            path[path.len() - 2]
        } else {
            head
        };
        let next = *graph
            .neighbors(head)
            .iter()
            .find(|&&n| n != prev && graph.neighbors(n).len() <= 3)
            .unwrap();
        positions[next as usize] = Some((x, y));
        path.push(next);
    }
    // Expand out from the last line, to the unique uncovered neigbhor
    for i in 0..graph.node_count() - size {
        if x == isize - 1 {
            x = 0;
            y += 1;
        } else {
            x += 1;
        }
        let next = *graph
            .neighbors(path[i])
            .iter()
            .find(|&&n| positions[n as usize].is_none())
            .unwrap();
        positions[next as usize] = Some((x, y));
        path.push(next);
    }

    // nodes are swapped vs puzzle definition for numeric stability
    let pos_2 = positions[1].unwrap();
    let pos_3 = positions[2].unwrap();
    let pos_1 = positions[3].unwrap();
    let pos_2026 = positions[2026].unwrap();

    let should_2 = Vec2(47.0, 30.0);
    let should_3 = Vec2(29.0, 59.0);
    let should_1 = Vec2(56.0, 35.0);
    /*
        a = pos_2 - pos_1
        b = pos_3 - pos_1
        v = pos_2026 - pos_1

        solve for alpha, beta: alpha*a + beta*b = v
        then

        a' = (should_2 - should_1)
        b' = (should_3 - should_1)
        should_2026 = should_1 + alpha * a' + beta * b'
    */
    let a = Vec2((pos_2.0 - pos_1.0) as f32, (pos_2.1 - pos_1.1) as f32);
    let b = Vec2((pos_3.0 - pos_1.0) as f32, (pos_3.1 - pos_1.1) as f32);
    let v = Vec2((pos_2026.0 - pos_1.0) as f32, (pos_2026.1 - pos_1.1) as f32);

    let Vec2(alpha, beta) = solve_2x2(a, b, v);

    let aa = should_2 - should_1;
    let bb = should_3 - should_1;

    let result = should_1 + aa * alpha + bb * beta;

    format!("{},{}", result.0 as usize, result.1 as usize)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2(f32, f32);

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Vec2(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec2(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f32) -> Self::Output {
        Vec2(self.0 * rhs, self.1 * rhs)
    }
}

fn solve_2x2(a: Vec2, b: Vec2, v: Vec2) -> Vec2 {
    let det = a.0 * b.1 - a.1 * b.0;
    assert!(!det.is_zero());
    let alpha = (b.1 * v.0 - b.0 * v.1) / det;
    let beta = (v.1 * a.0 - v.0 * a.1) / det;
    Vec2(alpha, beta)
}

#[test]
fn test_solve_2x2() {
    let a = Vec2(2., 1.);
    let b = Vec2(1., 2.);
    assert_eq!(solve_2x2(a, b, Vec2(3., 3.)), Vec2(1., 1.));
    assert_eq!(solve_2x2(a, b, a * 33. - b * 17.), Vec2(33., -17.));
}

#[cfg(test)]
mod examples {
    use super::*;

    /*
    1---2---3---4---5
    |   |   |   |   |
    6---7---8---9--10
    |   |   |   |   |
    11-12--13--14--15
    |   |   |   |   |
    16-17--18--19--20
    |   |   |   |   |
    21-22--23--24--25
    */
    #[test]
    fn part1_example() {
        assert_eq!(
            part1(
                "\
1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
24-25"
            ),
            13
        );
    }
}
