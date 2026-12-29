
use rug::{Integer, ops::Pow};

use crate::parallel::parallel_binary_split;

pub fn calculate_pi(digits: u32) -> Integer {
    let terms = (digits as u64) / 14 + 2;

    println!("Number of terms: {}", terms);
    println!("Starting binary splitting...");

    let result = parallel_binary_split(0, terms);

    println!("Binary splitting completed.");

    let q = result.q;
    let t = result.t;

    drop(result.p);

    // Scale = 10^digits
    let scale = Integer::from(10).pow(digits);

    // N = 426880 * Q * 10^digits
    let mut n = q;
    n *= 426880;
    n *= scale;

    println!("Calculating integer square root...");

    // square = 10005 * N^2
    let mut square = n.clone();
    square *= n;
    square *= 10005;

    // Integer square root
    square.sqrt_mut();

    // pi_scaled = floor(sqrt(square) / T)
    square /= t;

    println!("Calculation completed.");

    square
}

