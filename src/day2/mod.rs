use aoc_runner_derive::aoc;

type Output = u64;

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

#[aoc(day2, part1)]
pub fn part1(input: &str) -> Output {
    let input = input.as_bytes();

    let mut travelled: u64 = 0;
    let mut prev = 0;
    for x in input.iter() {
        let Some(color) = encode_color(*x) else { break };
        if color <= prev {
            travelled += (6 - prev + color) as u64;
        } else {
            travelled += (color - prev) as u64;
        }
        #[cfg(debug_assertions)]
        eprintln!("{color}: {travelled}");
        prev = color;
    }

    travelled
}

// #[aoc(day2, part2)]
// pub fn part2(input: &str) -> Output {
//     let input = input.as_bytes();

//     0
// }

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

    // #[test]
    // fn example2() {
    //     assert_eq!(part2("rrbbyy"), 32);
    // }
}
