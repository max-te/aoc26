# aoc26

[![CodSpeed](https://img.shields.io/endpoint?url=https://codspeed.io/badge.json)](https://app.codspeed.io/max-te/aoc26?utm_source=badge)

Puzzle solutions in Rust, run with [cargo-aoc](https://github.com/gobanos/cargo-aoc).

## Benchmarks

Each day's `part1` and `part2` are benchmarked with [divan](https://github.com/nvzqz/divan)
in `benches/codspeed.rs`. Puzzle inputs are read from `input/2026/dayN.txt`, or downloaded
when `AOC_SESSION` is set.

```sh
cargo bench --bench codspeed
```

CI measures them with [CodSpeed](https://codspeed.io) on every push to `main` and every pull request.
