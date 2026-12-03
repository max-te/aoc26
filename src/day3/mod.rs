use aoc_runner_derive::aoc;

type Output = usize;

#[aoc(day3, part1)]
pub fn part1(input: &str) -> Output {
    let input = input.as_bytes();

    let col_count = input
        .iter()
        .position(|x| *x == b'\n')
        .expect("input should have newline");
    macro_rules! get_at {
        ($line:expr, $col:expr) => {
            (input[($col) + ($line) as usize * (col_count + 1)] == b'#')
        };
    }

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
                eprintln!(
                    "TL: {}:{left} {:?}",
                    line - size,
                    get_at!(line - size, left)
                );
                #[cfg(debug_assertions)]
                eprintln!("TR: {}:{col} {:?}", line - size, get_at!(line - size, col));
                if get_at!(line - size, left) && get_at!(line - size, col) {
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

    let col_count = input
        .iter()
        .position(|x| *x == b'\n')
        .expect("input should have newline");
    let mut cols_to_lines: Vec<Vec<usize>> = Vec::with_capacity(col_count);

    macro_rules! get_at {
        ($line:expr, $col:expr) => {
            (*input.get_unchecked(($col) + ($line) * (col_count + 1)) == b'#')
        };
    }

    for i in 0..col_count {
        cols_to_lines.insert(i, Vec::new());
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

        for (left_col, left_lines) in cols_to_lines
            .iter()
            .enumerate()
            .take(col)
            .skip(col.saturating_sub(line))
        {
            for &left_line in left_lines.iter() {
                let dx = col - left_col;
                if dx > left_line {
                    continue;
                }

                let dy = line - left_line;

                let top_line = left_line - dx;
                let top_col = left_col + dy;
                if top_col >= col_count {
                    continue;
                };

                let right_line = line - dx;
                let right_col = col + dy;
                if right_col >= col_count {
                    continue;
                }
                if unsafe { get_at!(top_line, top_col) && get_at!(right_line, right_col) } {
                    squares += 1;
                }
            }
        }

        cols_to_lines[col].push(line);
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
