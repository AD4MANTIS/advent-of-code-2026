use std::fmt::Write;

use lib::ToVec;

pub struct Input {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

#[must_use]
pub fn parse_input(input: &str) -> Option<Input> {
    let input: [&str; 3] = input.lines().to_vec().try_into().ok()?;

    Some(Input {
        seed: input[0].trim_start_matches("Seed: ").to_string(),
        start: input[1]
            .trim_start_matches("Password start: ")
            .parse()
            .ok()?,
        length: input[2]
            .trim_start_matches("Password length: ")
            .parse()
            .ok()?,
    })
}

#[must_use]
pub fn generate_password(mut input: Input) -> String {
    input.start -= 1;

    let min_seed_length = input.start + input.length;
    let mut seed = input.seed;
    seed.reserve(min_seed_length);

    extend_seed(&mut seed, min_seed_length);

    seed[input.start..min_seed_length].to_string()
}

fn extend_seed(seed: &mut String, length: usize) {
    for n in 0.. {
        let new = seed[n..=(n + n)].chars().rev().collect::<String>();

        let _ = write!(seed, "{new}");

        if seed.len() > length {
            break;
        }
    }
}
