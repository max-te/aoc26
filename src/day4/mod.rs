use aoc_runner_derive::aoc;

type Output = usize;

#[aoc(day4, part1)]
pub fn part1(input: &str) -> Output {
    fn trim_unknown_start(mut bytes: &[u8]) -> &[u8] {
        while let [b'?', rest @ ..] = bytes {
            bytes = rest;
        }
        bytes
    }
    let mut total = 0;

    for line in input.lines() {
        #[cfg(debug_assertions)]
        eprintln!("{line:?}");
        let line = line.as_bytes();
        let line = trim_unknown_start(line);
        #[cfg(debug_assertions)]
        eprintln!("trimmed={:?}", str::from_utf8(line).unwrap());
        total += 'needed_size: {
            if line.is_empty() {
                break 'needed_size 1;
            }
            'iter_size: for pattern_size in 1..line.len() {
                // eprintln!("try size {pattern_size}");
                for offset in 0..pattern_size {
                    let mut pat = b'?';
                    for pos in (offset..line.len()).step_by(pattern_size) {
                        let ch = line[pos];
                        if pat == b'?' {
                            pat = ch;
                        } else if ch == b'?' {
                            continue;
                        } else if pat != ch {
                            // eprintln!("{} != {}", pat as char, ch as char);
                            continue 'iter_size;
                        }
                    }
                    #[cfg(debug_assertions)]
                    eprintln!("{offset}:{}", char::from_u32(pat as u32).unwrap());
                }
                break 'needed_size pattern_size;
            }
            line.len()
        };
    }

    total
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> Output {
    let oneline: Vec<u8> = input.bytes().filter(|&c| c != b'\n').collect();

    part1(str::from_utf8(&oneline).unwrap())
}

#[cfg(test)]
mod examples {
    use super::*;

    fn assert_part1(input: &str, result: Output) {
        assert_eq!(part1(input), result, "{}", input);
    }

    #[test]
    fn part1_examples() {
        assert_part1("rgbrgbrgbr", 3);
        assert_part1("?rv", 2);
        assert_part1("o??v???y", 5);
        assert_part1("??bg?v??", 4);
        assert_part1("??b?????", 1);
        assert_part1("???", 1);
    }

    #[test]
    fn part1_full_example() {
        assert_part1(
            "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
            16,
        );
    }
    #[test]
    fn part2_full_example() {
        assert_eq!(
            part2(
                "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
            ),
            16,
        );
    }
}
