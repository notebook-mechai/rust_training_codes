
pub struct Config {
    pub digits: u32,
    pub output_file: String,
}

impl Config {
    pub fn new(digits: u32) -> Self {
        Self {
            digits,
            output_file: String::from("output/pi.txt"),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.digits == 0 {
            return Err("Number of digits must be greater than zero".into());
        }

        Ok(())
    }
}

