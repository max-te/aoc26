use aoc_runner_derive::aoc;

use crate::util::parse_initial_digits_unsigned;

fn parse_input(input: &str) -> (&[u8], usize, usize) {
    let input = input.as_bytes();
    let (first, rest) = input.split_once(|&x| x == b'\n').unwrap();
    let seed = &first["Seed: ".len()..];
    let rest = &rest["Password start: ".len()..];
    let (start, start_digits) = parse_initial_digits_unsigned::<usize>(rest);
    let start = start - 1;
    let rest = &rest[start_digits + "\nPassword length: ".len()..];
    let (length, _) = parse_initial_digits_unsigned(rest);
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

    String::from_utf8(result).unwrap()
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

    String::from_utf8(result).unwrap()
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
        debug_assert!(next < position, "{next} < {position}, {seed_length}");
        position = next;
    }
    position
}

fn generation_index(advance: usize) -> usize {
    ((advance * 2) as f64 + 0.25).sqrt().next_down().round() as usize

    // ((advance * 2_00_00 + 25_00).isqrt() + 49) / 100
    // sufficiently accurate approximation of
    // (((advance * 2) as f64 + 0.25).sqrt() - 0.5).ceil() as usize
}

#[test]
fn test_generation_index() {
    assert_eq!(
        (1..=32).map(generation_index).collect::<Vec<_>>(),
        [
            1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 8,
            8, 8, 8
        ]
    );

    for i in 0..1000 {
        assert_eq!(
            generation_index(i),
            (((i * 2) as f64 + 0.25).sqrt() - 0.5).ceil() as usize,
            "@{i}"
        );
    }
}

fn generation_index_offset(advance: usize) -> (usize, usize) {
    let generation = generation_index(advance);
    let base = generation * (generation + 1) / 2;
    (generation, base - advance)
}
#[test]
fn test_generation_offset() {
    assert_eq!(
        (1..12).map(generation_index_offset).collect::<Vec<_>>(),
        [
            (1, 0),
            (2, 1),
            (2, 0),
            (3, 2),
            (3, 1),
            (3, 0),
            (4, 3),
            (4, 2),
            (4, 1),
            (4, 0),
            (5, 4)
        ]
    );
}

fn origin_position(advance: usize) -> usize {
    let (generation, offset) = generation_index_offset(advance);
    let base = generation - 1;
    base + offset
}

#[test]
fn test_origin_position() {
    assert_eq!(
        (1..12).map(origin_position).collect::<Vec<_>>(),
        [0, 2, 1, 4, 3, 2, 6, 5, 4, 3, 8]
    );
}

#[test]
fn test_seed_index_at_position() {
    assert_eq!(seed_index_at_position(5, 3), 3);
    assert_eq!(seed_index_at_position(5, 5), 0);
    assert_eq!(seed_index_at_position(5, 59), 3); // the "d" at the start of the example password
}
