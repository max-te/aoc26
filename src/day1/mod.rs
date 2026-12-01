use rustc_hash::FxHashMap;

use aoc_runner_derive::aoc;

use crate::util::parse_initial_digits_unsigned_u64;

type Output = u64;

#[aoc(day1, part1)]
pub fn part1(input: &str) -> Output {
    let input = input.as_bytes();
    let mut counts = FxHashMap::default();

    let mut cursor = 0;
    while cursor < input.len() {
        let (num, digit_count) = parse_initial_digits_unsigned_u64(&input[cursor..]);
        cursor += digit_count + 1;
        counts
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut maxes = [(&0, &0); 3];
    for entry in counts.iter() {
        let pp = maxes.partition_point(|max| max.1 < entry.1);
        if pp > 0 {
            maxes[..pp].shift_left([entry]);
        }
    }

    maxes[0].0 * maxes[1].0 * maxes[2].0
}

#[aoc(day1, part2)]
pub fn part2(input: &str) -> Output {
    let input = input.as_bytes();
    let mut counts = FxHashMap::default();

    let mut cursor = 0;
    while cursor < input.len() {
        let (num, digit_count) = parse_initial_digits_unsigned_u64(&input[cursor..]);
        cursor += digit_count + 1;
        counts
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut mins = [(&0, &Output::MAX); 3];
    for entry in counts.iter() {
        let pp = mins.partition_point(|min| min.1 > entry.1);
        if pp > 0 {
            mins[..pp].shift_left([entry]);
        }
    }

    mins[0].0 * mins[1].0 * mins[2].0
}

#[cfg(test)]
mod examples {
    use super::*;

    #[test]
    fn example1() {
        let res = part1(include_str!("test.txt"));
        assert_eq!(res, 186276);
    }

    #[test]
    fn example2() {
        let res = part2(include_str!("test.txt"));
        assert_eq!(res, 193050);
    }
}
