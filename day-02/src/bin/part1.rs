use std::{iter, str::FromStr};

use lib::ToVec;

lib::day!(0, part1,
    example => 16,
    test1 raw("roygbv") => 11,
    test2 raw("vbgyor") => 30,
    test3 raw("vvvvvv") => 35
);

enum Waypoints {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Waypoints {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "r" => Self::Red,
            "o" => Self::Orange,
            "y" => Self::Yellow,
            "g" => Self::Green,
            "b" => Self::Blue,
            "v" => Self::Violet,
            _ => panic!("Invalid input Waypoint"),
        })
    }
}

fn part1(input: &str) -> usize {
    let program = input;

    let chars = iter::repeat("roygbv".chars()).flatten();

    // initial position
    chars.next();
    let mut steps = 0;

    for next_waypoint in program {
        chars.
    }

    0
}
