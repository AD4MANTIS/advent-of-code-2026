use std::iter;

lib::day!(02, part1,
    example => 16,
    test1 raw("roygbv") => 11,
    test2 raw("vbgyor") => 30,
    test3 raw("vvvvvv") => 35,
    answer => 3485
);

#[derive(PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Waypoint {
    fn from(s: char) -> Self {
        match s {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Invalid input Waypoint"),
        }
    }
}

fn part1(input: &str) -> usize {
    let program = input.chars().map(Waypoint::from);

    let mut waypoints = Waypoints::new();

    for next_waypoint in program {
        while next_waypoint != waypoints.next() {}
    }

    waypoints.steps
}

struct Waypoints {
    waypoints: Box<dyn std::iter::Iterator<Item = Waypoint>>,
    steps: usize,
}

impl Waypoints {
    fn new() -> Self {
        Self {
            waypoints: Box::new(
                iter::repeat("roygbv".chars().map(Waypoint::from))
                    .flatten()
                    .skip(1),
            ),
            steps: 0,
        }
    }
}

impl Waypoints {
    fn next(&mut self) -> Waypoint {
        self.steps += 1;

        self.waypoints.next().expect("repeat iterator never ends")
    }
}
