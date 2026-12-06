use aoc_runner_derive::aoc;
use petgraph::dot::Dot;
use petgraph::{Graph, Undirected};
use rustc_hash::FxHashMap;

type LightId = u32;

fn parse_graph(input: &str) -> Graph<LightId, (), Undirected> {
    let mut net = Graph::new_undirected();
    let mut nodes = FxHashMap::default();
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
    net
}

#[aoc(day6, part1)]
pub fn part1(input: &str) -> LightId {
    let graph = parse_graph(input);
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

    // println!("Enhanced DOT format:\n{:?}", fancy_dot);

    *graph.node_weight(head).unwrap()
}

#[aoc(day6, part2)]
pub fn part2(input: &str) -> usize {
    input.len()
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

    #[test]
    fn part2_example() {
        assert_eq!(part2(""), 0);
    }
}
