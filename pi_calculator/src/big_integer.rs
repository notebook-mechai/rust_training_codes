
use rug::{Integer, ops::Pow};

pub fn decimal_scale(digits: u32) -> Integer {
    Integer::from(10).pow(digits)
}

pub fn integer_sqrt(value: &Integer) -> Integer {
    let mut result = value.clone();
    result.sqrt_mut();
    result
}

pub fn multiply(a: &Integer, b: &Integer) -> Integer {
    let mut result = a.clone();
    result *= b;
    result
}

pub fn divide(a: &Integer, b: &Integer) -> Integer {
    let mut result = a.clone();
    result /= b;
    result
}

pub fn scaled_sqrt_10005(n: &Integer) -> Integer {
    let mut result = n.clone();
    result *= n;
    result *= 10005;
    result.sqrt_mut();
    result
}

