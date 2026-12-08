use std::ops::Neg;

use num_traits::{ConstZero, MulAddAssign, Num};

#[allow(unused)]
#[inline]
pub fn parse_initial_digits<
    N: Num + const From<u8> + MulAddAssign + ConstZero + Neg<Output = N> + Copy,
>(
    digits: &[u8],
) -> (N, usize) {
    let ten = const { N::from(10u8) };
    let mut len = 0;
    let mut res: N = N::ZERO;
    let mut negative = false;
    for (i, &digit) in digits.iter().enumerate() {
        match digit {
            b'-' if i == 0 => negative = true,
            b'+' if i == 0 => continue,
            b'0'..=b'9' => {
                let digit_value = N::from(digit - b'0');
                res.mul_add_assign(ten, digit_value);
            }
            _ => break,
        }
        len += 1;
    }
    if negative {
        res = -res;
    };
    (res, len)
}

#[test]
fn test_parse_digits() {
    let (num, len) = parse_initial_digits::<i64>(b"-1234122123A");
    assert_eq!(num, -1234122123);
    assert_eq!(len, 11);
}

#[allow(unused)]
#[inline]
pub fn parse_initial_digits_unsigned<U: Num + const From<u8> + MulAddAssign + ConstZero + Copy>(
    digits: &[u8],
) -> (U, usize) {
    let ten = const { U::from(10u8) };
    let mut len = 0;
    let mut res: U = U::ZERO;
    for &digit in digits {
        match digit {
            b'0'..=b'9' => {
                let digit_value = U::from(digit - b'0');
                res.mul_add_assign(ten, digit_value);
            }
            _ => break,
        }
        len += 1;
    }
    (res, len)
}

#[allow(unused)]
pub fn first_line_length(input: &[u8]) -> usize {
    input
        .iter()
        .position(|&byte| byte == b'\n')
        .unwrap_or(input.len())
}
