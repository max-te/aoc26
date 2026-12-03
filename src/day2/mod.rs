use aoc_runner_derive::aoc;

type Output = u64;

#[inline(always)]
fn encode_color(char: u8) -> Option<u8> {
    match char {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

#[cfg(debug_assertions)]
fn decode_color(color: u8) -> char {
    match color {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => '?',
    }
}

#[inline(always)]
fn travel_cost(start: u8, target: u8) -> Output {
    (if target <= start {
        6 - start + target
    } else {
        target - start
    }) as Output
}

#[aoc(day2, part1)]
pub fn part1(input: &str) -> Output {
    let input = input.as_bytes();

    let mut travelled: u64 = 0;
    let mut prev = 0;
    for x in input.iter() {
        let Some(color) = encode_color(*x) else { break };
        travelled += travel_cost(prev, color);
        #[cfg(debug_assertions)]
        eprintln!("{color}: {travelled}");
        prev = color;
    }

    travelled
}

#[aoc(day2, part2)]
pub fn part2(input: &str) -> Output {
    let input = input.as_bytes();
    let mut counts = [0; 6];
    for x in input.iter() {
        let Some(color) = encode_color(*x) else { break };
        counts[color as usize] += 1;
    }

    let mut prev = 0;
    let mut travel = 0;
    for color in [0u8, 5, 4, 3, 2, 1] {
        let count = counts[color as usize];
        if count > 0 {
            #[cfg(debug_assertions)]
            eprintln!(
                "{} -> {} | {count}",
                decode_color(prev),
                decode_color(color)
            );
            travel += travel_cost(prev, color);
            #[cfg(debug_assertions)]
            eprintln!("After getting there: {travel}");
            travel += 6 * (count - 1);
            #[cfg(debug_assertions)]
            eprintln!("After cycling there: {travel}");
            prev = color;
        }
    }

    travel
}

#[cfg(test)]
mod examples {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn example1_1() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn example1_2() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn example1_3() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("rrbbyy"), 32);
    }

    #[test]
    fn example2_1() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("rvvvbg"), 33);
    }

    #[test]
    fn example2_2() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn example2_3() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
