use day_04::shortest_sequence_of_instructions;

lib::day!(04, part1,
    example => 16,
    test1 raw("rgbrgbrgbr") => 3,
    test2 raw("?rv") => 2,
    test3 raw("o??v???y") => 5,
    answer => 8039
);

fn part1(input: &str) -> usize {
    input.lines().map(shortest_sequence_of_instructions).sum()
}
