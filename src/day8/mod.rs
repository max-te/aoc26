use aoc_runner_derive::aoc;

#[aoc(day8, part1)]
pub fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .unwrap()
        .strip_prefix("Seed: ")
        .unwrap()
        .as_bytes();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let length = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let mut extension = Vec::with_capacity(start + length);
    extension.extend_from_slice(seed);
    for i in 1.. {
        if extension.len() > start + length {
            break;
        }
        for j in (i..2 * i).rev() {
            let char = extension[j - 1];
            extension.push(char);
        }
    }

    str::from_utf8(&extension[start..start + length])
        .unwrap()
        .to_owned()
}

#[test]
fn test_example1() {
    assert_eq!(
        part1(
            "Seed: abcde
Password start: 60
Password length: 8"
        ),
        "dceacbed"
    );
}
