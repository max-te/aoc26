use std::path::PathBuf;

use divan::{Bencher, black_box};

fn load_input(day: u8) -> String {
    let input_file_path = PathBuf::from(format!("input/2026/day{day}.txt"));
    if let Ok(input) = std::fs::read_to_string(&input_file_path) {
        return input;
    }

    let session = std::env::var("AOC_SESSION")
        .expect("AOC_SESSION should be set when inputs are not stored locally");
    let client = ureq::Agent::new_with_defaults();
    let url = format!("https://adventofcode.com/2026/day/{day}/input");

    let mut response = client
        .get(&url)
        .header("Cookie", &format!("session={}", session))
        .call()
        .expect("should be able to send request");
    assert_eq!(response.status(), 200);
    let input = response
        .body_mut()
        .read_to_string()
        .expect("should be able to read response body");
    std::fs::create_dir_all(
        input_file_path
            .parent()
            .expect("input file path should have depth > 0"),
    )
    .expect("should be able to create inputs folder");
    std::fs::write(input_file_path, &input).expect("should be able to write input file");
    input
}

macro_rules! benchmark_days {
    ($($day:literal),*) => {
        paste::paste! {
            $(
            #[divan::bench]
            fn [<day_ $day _part_1>](bencher: Bencher) {
                use aoc26::[<day $day>]::{part1};
                bencher.with_inputs(|| {
                    load_input($day)
                })
                .bench_refs(|input|
                    part1(black_box(&input))
                );
            }

            #[divan::bench]
            fn [<day_ $day _part_2>](bencher: Bencher) {
                use aoc26::[<day $day>]::{part2};
                bencher.with_inputs(|| {
                    load_input($day)
                })
                .bench_refs(|input|
                    part2(black_box(&input))
                );
            }
            )*

        }
    };
}

benchmark_days!(1, 2, 3, 4, 5, 6, 7, 8, 9);

fn main() {
    divan::main();
}
