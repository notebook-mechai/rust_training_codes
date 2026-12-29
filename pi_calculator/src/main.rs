
mod config;
mod binary_split;
mod chudnovsky;
mod big_integer;
mod parallel;
mod output;
mod verify;

use std::time::Instant;

use config::Config;
use chudnovsky::calculate_pi;
use output::save_pi;
use verify::verify_pi;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    let digits: u32 = match args.get(1) {
        Some(value) => value.parse()?,
        None => 1_000_000,
    };

    let config = Config::new(digits);

    config.validate().map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            e,
        )
    })?;

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);

    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()?;

    println!("==================================");
    println!("     RUST PI COMPUTATION ENGINE");
    println!("==================================");

    println!("Digits: {}", digits);
    println!("CPU threads: {}", threads);

    let start = Instant::now();

    let pi = calculate_pi(digits);

    save_pi(
        &pi,
        digits,
        &config.output_file,
    )?;

    let valid = verify_pi(&config.output_file)?;

    println!("==================================");
    println!("Execution time: {:.2?}", start.elapsed());
    println!("Verification: {}", valid);
    println!("Output: {}", config.output_file);
    println!("==================================");

    Ok(())
}

