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
    let mut pw = input.seed;

    for n in 0.. {
        pw += &pw[n..=(n + n)].chars().rev().collect::<String>();

        if pw.len() > input.start + input.length {
            break;
        }
    }

    pw[input.start..(input.start + input.length)].to_string()
}
