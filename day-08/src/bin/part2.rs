use day_08::{generate_password, parse_input};

lib::day!(08, part2,);

fn part2(input: &str) -> String {
    let mut input = parse_input(input).expect("Input should be parsed");

    input.start += 100_000_000_000_000;

    generate_password(input)
}
