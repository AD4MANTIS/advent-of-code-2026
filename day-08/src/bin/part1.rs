use day_08::{generate_password, parse_input};

lib::day!(08, part1,
    example => "dceacbed",
    answer => "qckhtgkcntgrrkhh"
);

fn part1(input: &str) -> String {
    let input = parse_input(input).expect("Input should be parsed");

    generate_password(input)
}
