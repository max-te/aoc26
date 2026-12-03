use std::collections::{HashMap, HashSet};

use aoc_runner_derive::aoc;

type Output = usize;

#[aoc(day3, part1)]
pub fn part1(input: &str) -> Output {
    let input = input.as_bytes();

    let col_count = input
        .iter()
        .position(|x| *x == b'\n')
        .expect("input should have newline");
    let get_at = |line: usize, col: usize| input[col + line * (col_count + 1)] == b'#';

    let mut squares = 0;
    let mut line = 0;
    let mut col = 0;
    let mut in_this_line = Vec::new();
    for &x in input.iter() {
        if x == b'\n' {
            line += 1;
            col = 0;
            in_this_line.clear();
            continue;
        }
        if x != b'#' {
            col += 1;
            continue;
        }
        #[cfg(debug_assertions)]
        eprintln!("{line}:{col}");

        for &left in in_this_line.iter() {
            let size = col - left;
            #[cfg(debug_assertions)]
            eprintln!("{left}---{col} ({size})");
            if size <= line {
                #[cfg(debug_assertions)]
                eprintln!("TL: {}:{left} {:?}", line - size, get_at(line - size, left));
                #[cfg(debug_assertions)]
                eprintln!("TR: {}:{col} {:?}", line - size, get_at(line - size, col));
                if get_at(line - size, left) && get_at(line - size, col) {
                    squares += 1;
                }
            }
        }

        in_this_line.push(col);
        col += 1;
    }

    squares
}

// Wrong path I went.
pub fn count_rects(input: &str) -> Output {
    let input = input.as_bytes();

    let mut cols_to_lines = HashMap::new();
    let col_count = input
        .iter()
        .position(|x| *x == b'\n')
        .expect("input should have newline");
    for i in 0..col_count {
        cols_to_lines.insert(i, HashSet::new());
    }
    let mut rects = 0;
    let mut line = 0;
    let mut col = 0;
    let mut in_this_line = Vec::new();
    for &x in input.iter() {
        if x == b'\n' {
            line += 1;
            col = 0;
            in_this_line.clear();
            continue;
        }
        if x != b'#' {
            col += 1;
            continue;
        }

        let mut in_same_col = cols_to_lines.remove(&col).unwrap();

        for left in in_this_line.iter() {
            let in_left_col = cols_to_lines.get(left).unwrap();
            rects += in_left_col.intersection(&in_same_col).count();
        }

        in_same_col.insert(line);
        in_this_line.push(col);
        eprintln!("{line}:{col}");
        cols_to_lines.insert(col, in_same_col);

        col += 1;
    }

    rects
}

#[aoc(day3, part2)]
pub fn part2(input: &str) -> Output {
    let _input = input.as_bytes();
    0
}

#[cfg(test)]
mod examples {
    use super::*;

    fn assert_part1(input: &str, result: Output) {
        assert_eq!(part1(input), result, "\n{}\nhas {}", input, result);
    }

    #[test]
    fn example1() {
        assert_part1(
            "\
            #...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#\n\
            ",
            1,
        );
        assert_part1(
            "\
            .#..#\n\
            .....\n\
            .....\n\
            .#..#\n\
            .....\n\
            ",
            1,
        );
        assert_part1(
            "\
            .....\n\
            .....\n\
            .##..\n\
            .##..\n\
            .....\n\
            ",
            1,
        );
        assert_part1(
            "\
            #.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#\n\
            ",
            1,
        );
        assert_part1(
            "\
            #..#\n\
            .##.\n\
            .##.\n\
            #..#\n\
            ",
            2,
        );
        assert_part1(
            "\
            #...#\n\
            .....\n\
            ..#.#\n\
            .....\n\
            #.#.#\n\
            ",
            2,
        );
        assert_part1(
            "\
            .##..\n\
            .##.#\n\
            .....\n\
            #.##.\n\
            ..##.\n\
            ",
            2,
        );
        assert_part1(
            "\
            #.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#\n\
            ",
            5,
        );
    }

    // #[test]
    // fn example2() {
    //     assert_eq!(part2("rybryb"), 32);
    //     assert_eq!(part2("rrbbyy"), 32);
    // }
}
