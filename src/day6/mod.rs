use std::ops::{Add, Mul, Sub};

use aoc_runner_derive::aoc;
use num_traits::Zero;
use petgraph::prelude::NodeIndex;
use petgraph::{Graph, Undirected};
use rustc_hash::FxHashMap;
// use smallvec::SmallVec;

type LightId = u16;
const MAX_NODE_ID: usize = 3000; // Probably 2026, but eh.

// struct Delta4Graph {
// adjacencies: [Option<SmallVec<[LightId; 4]>>; MAX_NODE_ID],
// }

fn parse_graph(
    input: &str,
) -> (
    Graph<LightId, (), Undirected>,
    FxHashMap<LightId, NodeIndex>,
) {
    let mut net = Graph::with_capacity(MAX_NODE_ID, const { MAX_NODE_ID * 4 });
    let mut nodes = FxHashMap::with_capacity_and_hasher(MAX_NODE_ID, Default::default());
    for line in input.lines() {
        let Some((source, targets)) = line.split_once('-') else {
            break;
        };
        let source: LightId = source.parse().unwrap();
        let source_node = *nodes.entry(source).or_insert_with(|| net.add_node(source));
        for target in targets.split(',') {
            let target: LightId = target.parse().unwrap();
            let target_node = *nodes.entry(target).or_insert_with(|| net.add_node(target));
            net.add_edge(source_node, target_node, ());
        }
    }
    (net, nodes)
}

#[aoc(day6, part1)]
pub fn part1(input: &str) -> LightId {
    let (graph, _) = parse_graph(input);
    let size = graph.node_count().isqrt();
    // 1. Find a corner:
    let corner = graph
        .node_indices()
        .find(|&node| graph.neighbors(node).count() == 2)
        .unwrap();
    // 2. Walk to the next corner:
    let mut path = Vec::with_capacity(size);
    path.push(corner);
    let mut neighbor = graph.neighbors(corner).next().unwrap();
    let next_corner = 'corner: loop {
        let prev = path.last();
        for next_neighbor in graph.neighbors(neighbor) {
            if Some(&next_neighbor) == prev {
                continue;
            }
            let next_neighbor_degree = graph.neighbors(next_neighbor).count();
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
    // let mut midwalk = vec![midway];
    // let mut leftwalk = vec![left];
    // let mut rightwalk = vec![right];
    let mut prev = midway;
    let mut head = midway;
    for _ in 0..size / 2 {
        let next = graph
            .neighbors(head)
            .find(|&n| n != left && n != right && n != prev)
            .unwrap();
        prev = head;
        head = next;
        // midwalk.push(next);
        left = graph
            .neighbors(head)
            .find(|&n| n != prev && graph.contains_edge(left, n))
            .unwrap();
        // leftwalk.push(left);
        right = graph
            .neighbors(head)
            .find(|&n| n != prev && graph.contains_edge(right, n))
            .unwrap();
        // rightwalk.push(right);
    }
    // let binding = |_, (idx, _)| {
    //     if midwalk.contains(&idx) {
    //         "fillcolor=\"#f782c2\", style=filled".to_owned()
    //     } else if leftwalk.contains(&idx) {
    //         "fillcolor=\"#d527b7\", style=filled".to_owned()
    //     } else if rightwalk.contains(&idx) {
    //         "fillcolor=\"#8a00d4\", style=filled".to_owned()
    //     } else {
    //         String::new()
    //     }
    // };
    // let fancy_dot = Dot::with_attr_getters(&graph, &[], &|_, _| String::new(), &binding);

    // println!("{:?}", fancy_dot);

    *graph.node_weight(head).unwrap()
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> String {
    let (graph, nodes) = parse_graph(input);
    let size = graph.node_count().isqrt();
    let mut positions = FxHashMap::with_capacity_and_hasher(graph.node_count(), Default::default());
    let corner = graph
        .node_indices()
        .find(|&node| graph.neighbors(node).count() == 2)
        .unwrap();
    positions.insert(corner, (0, 0));
    let mut head = corner;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let size = size as i16;
    for _ in 0..graph.node_count() - 1 {
        let next = graph
            .neighbors(head)
            .filter(|n| !positions.contains_key(n))
            .min_by_key(|n| {
                // Enforce snaking back and forth
                if graph
                    .neighbors(*n)
                    .any(|x| positions.contains_key(&x) && x != head)
                {
                    0
                } else {
                    graph.neighbors(*n).count()
                }
            })
            .unwrap();
        head = next;
        if y % 2 == 0 {
            if x < size - 1 {
                x += 1;
            } else {
                y += 1;
            }
        } else {
            if x > 0 {
                x -= 1;
            } else {
                y += 1;
            }
        }
        positions.insert(head, (x, y));
    }

    #[cfg(feature = "printdot6_2")]
    {
        use petgraph::dot::Dot;
        let grid_graph = graph.map(|n, _| positions.get(&n).unwrap().to_owned(), |_, _| ());
        let fancy_dot = Dot::with_attr_getters(&grid_graph, &[], &|_, _| String::new(), &|_, _| {
            Default::default()
        });
        println!("Grid:\n{:?}", fancy_dot);
    }
    let should_1 = Vec2(47.0, 30.0);
    let should_2 = Vec2(29.0, 59.0);
    let should_3 = Vec2(56.0, 35.0);

    let pos_1 = positions.get(nodes.get(&1).unwrap()).unwrap();
    let pos_2 = positions.get(nodes.get(&2).unwrap()).unwrap();
    let pos_3 = positions.get(nodes.get(&3).unwrap()).unwrap();
    let pos_2026 = positions.get(nodes.get(&2026).unwrap()).unwrap();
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
    let a = Vec2((pos_2.0 - pos_1.0) as f64, (pos_2.1 - pos_1.1) as f64);
    let b = Vec2((pos_3.0 - pos_1.0) as f64, (pos_3.1 - pos_1.1) as f64);
    let v = Vec2((pos_2026.0 - pos_1.0) as f64, (pos_2026.1 - pos_1.1) as f64);

    let Vec2(alpha, beta) = solve_2x2(a, b, v);

    let aa = should_2 - should_1;
    let bb = should_3 - should_1;

    let result = should_1 + aa * alpha + bb * beta;

    format!("{},{}", result.0 as usize, result.1 as usize)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2(f64, f64);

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

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f64) -> Self::Output {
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
