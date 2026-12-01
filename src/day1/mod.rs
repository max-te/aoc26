use std::collections::HashMap;

use aoc_runner_derive::aoc;

type Output = u64;

#[aoc(day1, part1)]
fn part1(input: &str) -> Output {
    let mut counts = HashMap::with_capacity(1000);

    for line in input.lines() {
        let num = line.parse::<Output>().unwrap();
        counts
            .entry(num)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let max1 = *counts.iter().max_by_key(|(_k, v)| *v).unwrap().0;
    counts.remove(&max1);
    let max2 = *counts.iter().max_by_key(|(_k, v)| *v).unwrap().0;
    counts.remove(&max2);
    let max3 = *counts.iter().max_by_key(|(_k, v)| *v).unwrap().0;

    max1 * max2 * max3
}

#[cfg(test)]
mod examples {
    use super::*;

    #[test]
    fn example1() {
        let res = part1(include_str!("test.txt"));
        assert_eq!(res, 186276);
    }
}
