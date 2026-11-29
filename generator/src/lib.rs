use std::error::Error;

pub enum GenerationError {
    InvalidInput,
    ParseError
}

/// Creates the next number in sequence given the current number in sequence.
pub fn next_sequential_number(previous: u64) -> u64 {
    return previous+1;
}

pub fn next_base36_number(previous: &str) -> Result<String, GenerationError> {
    if previous.len() != 4 {
        return Err(GenerationError::InvalidInput);
    }

    let number_result = u64::from_str_radix(previous, 36);

    let number = match number_result {
        Ok(num) => num,
        Err(_) => return Err(GenerationError::ParseError),
    };

    let next = number+1;
    Ok(format!("{:0>4}", to_base36(next)))

}

fn to_base36(mut number: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    if number == 0 {
        return String::from("0");
    }

    let mut result = Vec::new();

    while number > 0 {
        result.push(DIGITS[(number % 36) as usize]);
        number /= 36;
    }

    result.reverse();

    String::from_utf8(result).unwrap()
}
