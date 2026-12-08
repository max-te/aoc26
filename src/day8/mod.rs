use aoc_runner_derive::aoc;

fn parse_input(input: &str) -> (&[u8], usize, usize) {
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
    (seed, start, length)
}

#[aoc(day8, part1)]
pub fn part1(input: &str) -> String {
    let (seed, start, length) = parse_input(input);
    let mut result = Vec::with_capacity(length);

    for p in start..start + length {
        let i = seed_index_at_position(seed.len(), p);
        result.push(seed[i]);
    }

    str::from_utf8(&result).unwrap().to_owned()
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

#[aoc(day8, part2)]
pub fn part2(input: &str) -> String {
    let (seed, start, length) = parse_input(input);
    let mut result = Vec::with_capacity(length);

    for p in start..start + length {
        let i = seed_index_at_position(seed.len(), p + 100_000_000_000_000);
        result.push(seed[i]);
    }

    str::from_utf8(&result).unwrap().to_owned()
}

#[test]
fn test_example2() {
    assert_eq!(
        part2(
            "Seed: abcde
Password start: 60
Password length: 8"
        ),
        "edebcaac"
    );
}

fn seed_index_at_position(seed_length: usize, mut position: usize) -> usize {
    while position >= seed_length {
        let next = origin_position(position + 1 - seed_length); // FIXME: origin_position switches counting base
        assert!(next < position, "{next} < {position}, {seed_length}");
        position = next;
    }
    position
}

fn generation_index(advance: usize) -> usize {
    // want: advance.isqrt(...)
    (((advance * 2) as f64 + 0.25).sqrt() - 0.5).ceil() as usize
}

#[test]
fn test_generation_index() {
    assert_eq!(generation_index(1), 1);
    assert_eq!(generation_index(2), 2);
    assert_eq!(generation_index(3), 2);
    assert_eq!(generation_index(4), 3);
    assert_eq!(generation_index(5), 3);
    assert_eq!(generation_index(6), 3);
    assert_eq!(generation_index(7), 4);
    assert_eq!(generation_index(8), 4);
    assert_eq!(generation_index(9), 4);
    assert_eq!(generation_index(10), 4);
    assert_eq!(generation_index(11), 5);
}

fn generation_offset(advance: usize) -> usize {
    let generation = generation_index(advance);
    let base = generation * (generation + 1) / 2;
    base - advance
}
#[test]
fn test_generation_offset() {
    assert_eq!(generation_offset(1), 0);
    assert_eq!(generation_offset(2), 1);
    assert_eq!(generation_offset(3), 0);
    assert_eq!(generation_offset(4), 2);
    assert_eq!(generation_offset(5), 1);
    assert_eq!(generation_offset(6), 0);
    assert_eq!(generation_offset(7), 3);
    assert_eq!(generation_offset(8), 2);
    assert_eq!(generation_offset(9), 1);
    assert_eq!(generation_offset(10), 0);
    assert_eq!(generation_offset(11), 4);
}

fn origin_position(advance: usize) -> usize {
    let generation = generation_index(advance);
    let offset = generation_offset(advance);
    let base = generation - 1;
    base + offset
}

#[test]
fn test_origin_position() {
    assert_eq!(origin_position(1), 0);
    assert_eq!(origin_position(2), 2);
    assert_eq!(origin_position(3), 1);
    assert_eq!(origin_position(4), 4);
    assert_eq!(origin_position(5), 3);
    assert_eq!(origin_position(6), 2);
    assert_eq!(origin_position(7), 6);
    assert_eq!(origin_position(8), 5);
    assert_eq!(origin_position(9), 4);
    assert_eq!(origin_position(10), 3);
}

#[test]
fn test_seed_index_at_position() {
    assert_eq!(seed_index_at_position(5, 3), 3);
    assert_eq!(seed_index_at_position(5, 5), 0);
    assert_eq!(seed_index_at_position(5, 59), 3); // the "d" at the start of the example password
}
