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

    const fn traced() -> [Self; 6] {
        [Self::EW, Self::NS, Self::NE, Self::NW, Self::SE, Self::SW]
    }

    fn other(self, direction: Direction) -> Direction {
        match (self, direction) {
            (Self::EW, Direction::E) => Direction::W,
            (Self::EW, Direction::W) => Direction::E,
            (Self::NS, Direction::N) => Direction::S,
            (Self::NS, Direction::S) => Direction::N,
            (Self::NE, Direction::N) => Direction::E,
            (Self::NE, Direction::E) => Direction::N,
            (Self::NW, Direction::N) => Direction::W,
            (Self::NW, Direction::W) => Direction::N,
            (Self::SE, Direction::E) => Direction::S,
            (Self::SE, Direction::S) => Direction::E,
            (Self::SW, Direction::S) => Direction::W,
            (Self::SW, Direction::W) => Direction::S,
            _ => panic!("No other {self:?} {direction:?}"),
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    N,
    E,
    S,
    W,
}

impl Direction {
    fn opposite(self) -> Self {
        match self {
            Self::N => Self::S,
            Self::E => Self::W,
            Self::S => Self::N,
            Self::W => Self::E,
        }
    }

    fn step(self, x: isize, y: isize) -> (isize, isize) {
        match self {
            Self::N => (x, y - 1),
            Self::E => (x + 1, y),
            Self::S => (x, y + 1),
            Self::W => (x - 1, y),
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    data: Vec<u8>,
    width: isize,
    height: isize,
    stride: isize,
    trace_count: usize,
}

impl Grid {
    fn from(input: Vec<u8>) -> Self {
        let line_length = input.iter().position(|&byte| byte == b'\n').unwrap() as isize;
        let height = input.len() as isize / (line_length + 1);
        let stride = line_length + 1;
        let trace_count = input.iter().filter(|&&b| b != b'\n' && b != b'#').count();

        Self {
            data: input,
            width: line_length,
            height,
            stride,
            trace_count,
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

    fn get_cost(&self) -> usize {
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

    fn fill(&mut self) -> Result<(), ()> {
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
                            if !self.allowed_at(x, y, forced) {
                                return Err(());
                            }
                            self.set_at(x, y, forced);
                            let loop_length = self.loop_length(x, y);
                            if loop_length > 0 {
                                if loop_length < self.trace_count {
                                    return Err(());
                                } else {
                                    return Ok(());
                                }
                            }
                            did_progress = true;
                        };
                    }
                }
            }
        }
        Ok(())
    }

    fn find_damaged(&self) -> Option<(isize, isize)> {
        self.data
            .iter()
            .position(|&x| x == b'.')
            .map(|pos| pos.div_rem_euclid(&(self.stride as usize)))
            .map(|(y, x)| (x as isize, y as isize))
    }

    fn allowed_at(&self, x: isize, y: isize, tile: Tile) -> bool {
        let present_tile = self.get_at(x, y).unwrap();
        if present_tile != Tile::Damaged {
            return present_tile == tile;
        }
        let n = self.get_at(x, y - 1).unwrap_or(Tile::Obstruction);
        let s = self.get_at(x, y + 1).unwrap_or(Tile::Obstruction);
        let w = self.get_at(x - 1, y).unwrap_or(Tile::Obstruction);
        let e = self.get_at(x + 1, y).unwrap_or(Tile::Obstruction);
        match tile {
            Tile::Damaged => false,
            Tile::Obstruction => false,
            Tile::EW => {
                matches!(e, any_w!() | Tile::Damaged)
                    && matches!(w, any_e!() | Tile::Damaged)
                    && !matches!(n, any_s!())
                    && !matches!(s, any_n!())
            }
            Tile::NS => {
                matches!(n, any_s!() | Tile::Damaged)
                    && matches!(s, any_n!() | Tile::Damaged)
                    && !matches!(e, any_w!())
                    && !matches!(w, any_e!())
            }
            Tile::NE => {
                matches!(n, any_s!() | Tile::Damaged)
                    && matches!(e, any_w!() | Tile::Damaged)
                    && !matches!(s, any_n!())
                    && !matches!(w, any_e!())
            }
            Tile::NW => {
                matches!(n, any_s!() | Tile::Damaged)
                    && matches!(w, any_e!() | Tile::Damaged)
                    && !matches!(s, any_n!())
                    && !matches!(e, any_w!())
            }
            Tile::SE => {
                matches!(s, any_n!() | Tile::Damaged)
                    && matches!(e, any_w!() | Tile::Damaged)
                    && !matches!(n, any_s!())
                    && !matches!(w, any_e!())
            }
            Tile::SW => {
                matches!(s, any_n!() | Tile::Damaged)
                    && matches!(w, any_e!() | Tile::Damaged)
                    && !matches!(n, any_s!())
                    && !matches!(e, any_w!())
            }
        }
    }

    fn loop_length(&self, x: isize, y: isize) -> usize {
        let mut len = 1;
        let tile = self.get_at(x, y).unwrap();
        let dir = match tile {
            Tile::Damaged | Tile::Obstruction => {
                return 0;
            }
            Tile::NS | Tile::NE | Tile::NW => Direction::N,
            Tile::SE | Tile::SW => Direction::S,
            Tile::EW => Direction::E,
        };
        let (mut cx, mut cy) = dir.step(x, y);
        let mut from = dir.opposite();
        while (cx, cy) != (x, y) {
            len += 1;
            let tile = self.get_at(cx, cy).unwrap();
            if tile == Tile::Damaged {
                return 0;
            }
            let dir = tile.other(from);
            (cx, cy) = dir.step(cx, cy);
            from = dir.opposite();
        }
        len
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
    grid.fill().unwrap();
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

fn backtracking_fill(grid: Grid) -> Option<Grid> {
    let Some((x, y)) = grid.find_damaged() else {
        panic!("Already solved");
    };
    // eprintln!("{grid}\n{x}:{y}");

    for tile in Tile::traced() {
        if grid.allowed_at(x, y, tile) {
            let mut grid = grid.clone();
            grid.set_at(x, y, tile);
            if grid.fill().is_err() {
                continue;
            };
            let loop_length = grid.loop_length(x, y);
            if loop_length > 0 {
                if loop_length < grid.trace_count {
                    continue;
                } else {
                    return Some(grid);
                }
            }
            if let Some(filled) = backtracking_fill(grid) {
                return Some(filled);
            }
        }
    }
    None
}

#[aoc(day9, part2)]
pub fn part2(input: &str) -> usize {
    let data = input.as_bytes().to_vec();
    let mut grid = Grid::from(data);
    grid.fill().unwrap();
    #[cfg(debug_assertions)]
    eprintln!("{grid}");
    let grid = backtracking_fill(grid).unwrap();
    #[cfg(debug_assertions)]
    eprintln!("{grid}");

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
    assert_eq!(
        part2(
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
        2663193
    );
}
