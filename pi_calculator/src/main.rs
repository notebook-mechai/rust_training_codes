
use rug::Integer;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};

const A: i64 = 13_591_409;
const B: i64 = 545_140_134;
const C3_OVER_24: i64 = 10_939_058_860_032_000;

/// Chudnovsky Binary Splitting
///
/// Returns P, Q, T such that:
/// Sum = T / Q
fn binary_split(a: u64, b: u64) -> (Integer, Integer, Integer) {
    if b - a == 1 {
        if a == 0 {
            return (
                Integer::from(1),
                Integer::from(1),
                Integer::from(A),
            );
        }

        let k = a as i64;

        let p = Integer::from(6 * k - 5)
            * Integer::from(2 * k - 1)
            * Integer::from(6 * k - 1);

        let q = Integer::from(k)
            * Integer::from(k)
            * Integer::from(k)
            * Integer::from(C3_OVER_24);

        let mut t = &p * Integer::from(A + B * k);

        if k % 2 == 1 {
            t = -t;
        }

        return (p, q, t);
    }

    let m = a + (b - a) / 2;

    let (p1, q1, t1) = binary_split(a, m);
    let (p2, q2, t2) = binary_split(m, b);

    let p = &p1 * &p2;
    let q = &q1 * &q2;

    let t = &t1 * &q2 + &p1 * &t2;

    (p, q, t)
}

/// Compute pi * 10^digits using integer arithmetic.
/// Extra guard digits are used before truncation.
fn compute_pi(digits: u32) -> Integer {
    let guard_digits = 20u32;
    let total_digits = digits + guard_digits;

    // Chudnovsky gives approximately 14.18 digits per term.
    let terms = (total_digits as u64) / 14 + 2;

    println!("Terms: {}", terms);

    let (p, q, t) = binary_split(0, terms);

    drop(p);

    println!("Binary splitting finished.");

    // scale = 10^(requested digits + guard digits)
    let scale = Integer::from(10).pow(total_digits);

    // N = 426880 * Q * scale
    let n = Integer::from(426880) * &q * &scale;

    // pi * scale = sqrt(10005 * N^2) / T
    //
    // All operations below use integers.
    let mut square = &n * &n;
    square *= 10005;

    square.sqrt_mut();

    let mut result = square / t;

    // Remove the guard digits.
    let guard_scale = Integer::from(10).pow(guard_digits);
    result /= guard_scale;

    result
}

fn write_pi(
    result: &Integer,
    digits: u32,
    filename: &str,
) -> std::io::Result<()> {
    let mut decimal = result.to_string();

    let required = digits as usize + 1;

    if decimal.len() < required {
        decimal = format!(
            "{}{}",
            "0".repeat(required - decimal.len()),
            decimal
        );
    }

    let split = decimal.len() - digits as usize;

    let file = File::create(filename)?;
    let mut writer = BufWriter::with_capacity(1024 * 1024, file);

    writer.write_all(decimal[..split].as_bytes())?;
    writer.write_all(b".")?;

    for chunk in decimal[split..].as_bytes().chunks(1000) {
        writer.write_all(chunk)?;
    }

    writer.flush()?;

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let digits: u32 = match args.get(1) {
        Some(value) => value.parse()?,
        None => 1_000_000,
    };

    if digits == 0 {
        return Err("Digits must be greater than zero".into());
    }

    println!("Calculating pi...");
    println!("Requested decimal digits: {}", digits);

    let result = compute_pi(digits);

    println!("Calculation completed.");
    println!("Writing output...");

    write_pi(&result, digits, "pi.txt")?;

    println!("Finished!");
    println!("Output file: pi.txt");

    Ok(())
}

