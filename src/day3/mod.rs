use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;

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

#[aoc(day3, part2)]
pub fn part2(input: &str) -> Output {
    let mut squares = 0;
    let input = input.as_bytes();

    let mut cols_to_lines: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();
    let col_count = input
        .iter()
        .position(|x| *x == b'\n')
        .expect("input should have newline");
    #[cfg(debug_assertions)]
    eprintln!("==== {col_count} ====");
    let get_at = |line: usize, col: usize| input[col + line * (col_count + 1)] == b'#';

    for i in 0..col_count {
        cols_to_lines.insert(i, FxHashSet::default());
    }
    let mut line = 0;
    let mut col = 0;

    for &x in input.iter() {
        if x == b'\n' {
            line += 1;
            col = 0;
            continue;
        }
        if x != b'#' {
            col += 1;
            continue;
        }

        for left_col in 0..col {
            for &left_line in cols_to_lines.get(&left_col).unwrap() {
                let dx = col - left_col;
                let dy = line - left_line;

                #[cfg(debug_assertions)]
                eprintln!("B {line}:{col} L {left_line}:{left_col} DELTA {dx}:{dy}");
                let Some(top_line) = left_line.checked_sub(dx) else {
                    continue;
                };
                let top_col = left_col + dy;
                if top_col >= col_count {
                    continue;
                };
                #[cfg(debug_assertions)]
                eprintln!("B {line}:{col} L {left_line}:{left_col} T {top_line}:{top_col}");
                if !get_at(top_line, top_col) {
                    continue;
                }

                let Some(right_line) = line.checked_sub(dx) else {
                    continue;
                };

                let right_col = col + dy;
                if right_col >= col_count {
                    continue;
                }
                if !get_at(right_line, right_col) {
                    continue;
                }
                #[cfg(debug_assertions)]
                eprintln!("Found");

                squares += 1;
            }
        }

        cols_to_lines.get_mut(&col).unwrap().insert(line);
        col += 1;
    }

    squares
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

    #[test]
    fn example2() {
        [
            "\
            #...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#\n\
            ",
            "\
            .#...\n\
            ....#\n\
            .....\n\
            #....\n\
            ...#.\n\
            ",
            "\
            ..#..\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..\n\
            ",
            "\
            ....#..\n\
            .......\n\
            #......\n\
            .......\n\
            ......#\n\
            .......\n\
            ..#....\n\
            ",
        ]
        .iter()
        .for_each(|ex| assert_eq!(part2(ex), 1, "\n{ex}"));
        [
            "\
            #...#\n\
            .....\n\
            .....\n\
            .....\n\
            #....\n\
            ",
            "\
            .#...\n\
            ....#\n\
            .....\n\
            .....\n\
            ...#.\n\
            ",
            "\
            .....\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..\n\
            ",
            "\
            ....#..\n\
            .......\n\
            #......\n\
            .......\n\
            .......\n\
            .......\n\
            ..#....\n\
            ",
        ]
        .iter()
        .for_each(|ex| assert_eq!(part2(ex), 0, "\n{ex}"));
    }
}
