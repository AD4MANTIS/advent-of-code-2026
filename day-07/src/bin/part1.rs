use std::collections::HashMap;

use day_07::parse_location_instruction;
use lib::maps::offset::Offset;

lib::day!(07, part1,
    example => Offset::new(10185, 13797),
    answer => Offset { x: 11331, y: 11094 }
);

fn part1(input: &str) -> Offset {
    day_07::find_location(
        "SHOVEL",
        &HashMap::from_iter(
            input
                .lines()
                .filter_map(|line| parse_location_instruction(line)),
        ),
    )
}
