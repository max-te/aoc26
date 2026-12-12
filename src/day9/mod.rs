use std::fmt::{Display, Write};

use aoc_runner_derive::aoc;
use num_traits::Euclid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Damaged,
    Obstruction,
    EW,
    NS,
    NE,
    NW,
    SE,
    SW,
}

impl Tile {
    fn parse(char: u8) -> Option<Self> {
        match char {
            b'#' => Some(Self::Obstruction),
            b'.' => Some(Self::Damaged),
            b'-' => Some(Self::EW),
            b'|' => Some(Self::NS),
            b'L' => Some(Self::NE),
            b'J' => Some(Self::NW),
            b'F' => Some(Self::SE),
            b'7' => Some(Self::SW),
            _ => None,
        }
    }

    fn to_char(self) -> u8 {
        match self {
            Self::Damaged => b'.',
            Self::Obstruction => b'#',
            Self::EW => b'-',
            Self::NS => b'|',
            Self::NE => b'L',
            Self::NW => b'J',
            Self::SE => b'F',
            Self::SW => b'7',
        }
    }

    fn display_char(self) -> char {
        match self {
            Self::Damaged => '░',
            Self::Obstruction => '𜱃',
            Self::EW => '─',
            Self::NS => '│',
            Self::NE => '└',
            Self::NW => '┘',
            Self::SE => '┌',
            Self::SW => '┐',
        }
    }

    fn print_time(&self) -> usize {
        match self {
            Self::Damaged => 0,
            Self::Obstruction => 0,
            Self::EW => 3,
            Self::NS => 2,
            Self::NE => 11,
            Self::NW => 13,
            Self::SE => 5,
            Self::SW => 7,
        }
    }
}

macro_rules! any_s {
    () => {
        Tile::SE | Tile::SW | Tile::NS
    };
}

macro_rules! not_s {
    () => {
        Tile::NE | Tile::NW | Tile::EW | Tile::Obstruction
    };
}
macro_rules! any_n {
    () => {
        Tile::NE | Tile::NW | Tile::NS
    };
}

macro_rules! not_n {
    () => {
        Tile::SE | Tile::SW | Tile::EW | Tile::Obstruction
    };
}
macro_rules! any_e {
    () => {
        Tile::NE | Tile::SE | Tile::EW
    };
}

macro_rules! not_e {
    () => {
        Tile::NS | Tile::SW | Tile::NW | Tile::Obstruction
    };
}
macro_rules! any_w {
    () => {
        Tile::NW | Tile::SW | Tile::EW
    };
}
macro_rules! not_w {
    () => {
        Tile::NS | Tile::SE | Tile::NE | Tile::Obstruction
    };
}

#[derive(Debug, Clone)]
struct Grid {
    data: Vec<u8>,
    width: isize,
    height: isize,
    stride: isize,
}

impl Grid {
    fn from(input: Vec<u8>) -> Self {
        let line_length = input.iter().position(|&byte| byte == b'\n').unwrap() as isize;
        let height = input.len() as isize / line_length;
        let stride = line_length + 1;

        Self {
            data: input,
            width: line_length,
            height,
            stride,
        }
    }

    fn get_at(&self, x: isize, y: isize) -> Option<Tile> {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            Tile::parse(self.data[(x + self.stride * y) as usize])
        } else {
            None
        }
    }

    fn set_at(&mut self, x: isize, y: isize, tile: Tile) {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            self.data[(x + self.stride * y) as usize] = tile.to_char();
        } else {
            panic!("Out of bound set_at({x}, {y}, {tile:?})")
        }
    }

    fn get_cost(&mut self) -> usize {
        let mut cost = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let tile = self.get_at(x, y).unwrap();
                let position_factor = 1 + (x * 1000 + y) as usize;
                cost += position_factor * tile.print_time();
            }
        }
        cost
    }

    fn fill(&mut self) {
        let mut did_progress = true;
        while did_progress {
            did_progress = false;
            for y in 0..self.width {
                for x in 0..self.height {
                    let center = self.get_at(x, y);
                    if center == Some(Tile::Damaged) {
                        let n = self.get_at(x, y - 1).unwrap_or(Tile::Obstruction);
                        let s = self.get_at(x, y + 1).unwrap_or(Tile::Obstruction);
                        let w = self.get_at(x - 1, y).unwrap_or(Tile::Obstruction);
                        let e = self.get_at(x + 1, y).unwrap_or(Tile::Obstruction);

                        if let Some(forced) = match (n, s, w, e) {
                            (any_s!(), any_n!(), _, _) => Some(Tile::NS),
                            (any_s!(), _, any_e!(), _) => Some(Tile::NW),
                            (any_s!(), _, _, any_w!()) => Some(Tile::NE),
                            (_, any_n!(), any_e!(), _) => Some(Tile::SW),
                            (_, any_n!(), _, any_w!()) => Some(Tile::SE),
                            (_, _, any_e!(), any_w!()) => Some(Tile::EW),
                            (not_s!(), not_n!(), _, _) => Some(Tile::EW),
                            (not_s!(), _, not_e!(), _) => Some(Tile::SE),
                            (not_s!(), _, _, not_w!()) => Some(Tile::SW),
                            (_, not_n!(), not_e!(), _) => Some(Tile::NE),
                            (_, not_n!(), _, not_w!()) => Some(Tile::NW),
                            (_, _, not_e!(), not_w!()) => Some(Tile::NS),
                            _ => None,
                        } {
                            self.set_at(x, y, forced);
                            did_progress = true;
                        };
                    }
                }
            }
        }
    }

    fn find_damaged(&self) -> Option<(isize, isize)> {
        self.data
            .iter()
            .position(|&x| x == b'.')
            .map(|pos| pos.div_rem_euclid(&(self.stride as usize)))
            .map(|(y, x)| (x as isize, y as isize))
    }

    fn allowed_at(&self, x: isize, y: isize) {
        todo!("{x}:{y}")
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for _ in 0..self.width {
            f.write_char('▁')?;
        }
        f.write_char('\n')?;
        for x in self.data.iter() {
            f.write_char(Tile::parse(*x).map(Tile::display_char).unwrap_or('\n'))?;
        }
        f.write_char('\n')?;
        for _ in 0..self.width {
            f.write_char('▔')?;
        }
        f.write_char('\n')
    }
}

#[aoc(day9, part1)]
pub fn part1(input: &str) -> usize {
    let data = input.as_bytes().to_vec();
    let mut grid = Grid::from(data);
    grid.fill();
    grid.get_cost()
}

#[test]
fn part1_example() {
    assert_eq!(
        part1(
            "\
...#..
......
F...F.
L..7..
......
...#.."
        ),
        290521
    );
    assert_eq!(
        part1(
            "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
        ),
        1853455
    );
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> usize {
    let data = input.as_bytes().to_vec();
    let mut grid = Grid::from(data);
    grid.fill();
    eprintln!("{grid}");
    if let Some(pos) = grid.find_damaged() {
        grid.set_at(pos.0, pos.1, Tile::SE);
        dbg!(&pos);
        eprintln!("{grid}");
    }

    grid.get_cost()
}

#[test]
fn part2_example() {
    assert_eq!(
        part2(
            "\
...#..
......
F...F.
L..7..
......
...#.."
        ),
        662985
    );
}
