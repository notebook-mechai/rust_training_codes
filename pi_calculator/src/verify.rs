
use std::fs;

pub fn verify_pi(filename: &str) -> Result<bool, std::io::Error> {

    let content = fs::read_to_string(filename)?;

    let expected = "3.14159265358979323846264338327950288419716939937510";

    let valid = content.starts_with(expected);

    if valid {
        println!("Initial digits verification: PASSED");
    } else {
        println!("Initial digits verification: FAILED");
    }

    Ok(valid)
}

