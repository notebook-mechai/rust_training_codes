
use rug::Integer;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn save_pi(
    value: &Integer,
    digits: u32,
    filename: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    let path = Path::new(filename);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    println!("Converting result to decimal...");

    let decimal = value.to_string();

    let required = digits as usize + 1;

    let padded;

    let text = if decimal.len() < required {
        padded = format!(
            "{}{}",
            "0".repeat(required - decimal.len()),
            decimal
        );
        &padded
    } else {
        &decimal
    };

    let split = text.len() - digits as usize;

    let file = File::create(path)?;

    let mut writer =
        BufWriter::with_capacity(1024 * 1024, file);

    writer.write_all(text[..split].as_bytes())?;
    writer.write_all(b".")?;

    for chunk in text[split..].as_bytes().chunks(1024 * 1024) {
        writer.write_all(chunk)?;
    }

    writer.flush()?;

    println!("Output saved: {}", filename);

    Ok(())
}

