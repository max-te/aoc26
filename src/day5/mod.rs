use num_traits::{Euclid, Zero};
use rustc_hash::FxHashSet;
use std::fmt::Display;

use aoc_runner_derive::aoc;

type Output = usize;
type Number = usize;

#[derive(Clone, Copy, Debug)]
enum Button {
    Digit(Number),
    Multiply(Number),
    Divide(Number),
    Substitute(Number, Number),
    Octal,
    Backspace,
}

fn subst(mut in_number: Number, from_digit: Number, to_digit: Number) -> Number {
    if in_number == from_digit {
        // Handles from_digit == 0 case
        return to_digit;
    }
    let mut result = 0;
    let mut magnitude = 1;

    while !in_number.is_zero() {
        let (rem, mut digit) = in_number.div_rem_euclid(&10);
        if digit == from_digit {
            digit = to_digit;
        }
        result += digit * magnitude;
        magnitude *= 10;
        in_number = rem;
    }

    result
}

#[test]
fn test_subst() {
    assert_eq!(subst(12345, 2, 7), 17345);
}

fn oct(mut in_number: Number) -> Number {
    let mut result = 0;
    let mut magnitude = 1;

    while !in_number.is_zero() {
        let tertet = in_number & 0o7;
        result += tertet * magnitude;
        in_number >>= 3;
        magnitude *= 10;
    }

    result
}

#[test]
fn test_oct() {
    assert_eq!(oct(123), 173);
    assert_eq!(oct(173), 255);
}

impl Button {
    fn act_on(&self, timer_state: Number) -> Number {
        match self {
            Self::Digit(d) => timer_state * 10 + d,
            Self::Multiply(d) => timer_state * d,
            Self::Divide(d) => timer_state / d,
            Self::Substitute(a, b) => subst(timer_state, *a, *b),
            Self::Octal => oct(timer_state),
            Self::Backspace => timer_state / 10,
        }
    }

    fn act_bounded(&self, timer_state: Number) -> Number {
        let would_be = self.act_on(timer_state);
        if would_be > 9999 {
            timer_state
        } else {
            would_be
        }
    }

    fn parse_from(input: &[u8]) -> (Self, usize) {
        debug_assert_eq!(input[0], b'[');
        match input[1] {
            b'*' => (Button::Multiply(digit(input[2])), 4),
            b'/' => (Button::Divide(digit(input[2])), 4),
            b'o' => (Button::Octal, 5),
            b'b' => (Button::Backspace, 6),
            x if input[2] == b']' => (Button::Digit(digit(x)), 3),
            x if input[2] == b'-' => (Button::Substitute(digit(x), digit(input[4])), 6),
            _ => unreachable!("invalid input: {:?}", str::from_utf8(input)),
        }
    }

    fn parse_all(input: &[u8]) -> Vec<Self> {
        let mut buttons = Vec::with_capacity(input.len() / 2);
        let mut cursor = 0;
        while cursor < input.len() {
            let (button, len) = Self::parse_from(&input[cursor..]);
            cursor += len + 1;
            buttons.push(button);
        }
        buttons
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Digit(d) => write!(f, "[{d}]"),
            Self::Multiply(d) => write!(f, "[*{d}]"),
            Self::Divide(d) => write!(f, "[/{d}]"),
            Self::Substitute(a, b) => write!(f, "[{a}->{b}]"),
            Self::Octal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

#[inline]
fn digit(digit: u8) -> Number {
    (digit - b'0') as Number
}

#[aoc(day5, part1)]
pub fn part1(input: &str) -> Output {
    let buttons = Button::parse_all(input.as_bytes());
    let mut reachable =
        FxHashSet::<Number>::with_capacity_and_hasher(buttons.len().pow(3), Default::default());
    for button in &buttons {
        reachable.insert(button.act_on(0));
    }
    let mut reachable2 = FxHashSet::<Number>::with_capacity_and_hasher(
        reachable.len() * buttons.len(),
        Default::default(),
    );
    for &initial in &reachable {
        for button in &buttons {
            reachable2.insert(button.act_on(initial));
        }
    }

    for &initial in &reachable2 {
        for button in &buttons {
            reachable.insert(button.act_on(initial));
        }
    }

    reachable.insert(0);
    reachable.union(&reachable2).sum()
}

#[aoc(day5, part2)]
pub fn part2(input: &str) -> Output {
    let buttons = Button::parse_all(input.as_bytes());
    let mut reachable = FxHashSet::with_capacity_and_hasher(9999, Default::default());
    let mut new_reachable = vec![0];
    let mut next_reachable = FxHashSet::with_capacity_and_hasher(buttons.len(), Default::default());
    while !new_reachable.is_empty() {
        reachable.extend(&new_reachable);
        next_reachable.clear();
        for &prev in &new_reachable {
            for button in &buttons {
                next_reachable.insert(button.act_bounded(prev));
            }
        }
        new_reachable.clear();
        new_reachable.extend(next_reachable.difference(&reachable))
    }

    reachable.iter().sum()
}

#[cfg(test)]
mod examples {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]\n"), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]\n"), 35332647);
    }
}
