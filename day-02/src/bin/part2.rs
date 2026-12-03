use std::iter;

use lib::ToVec;

lib::day!(0, part2,
    test1 raw("rybryb")=> 32,
    test2 raw("vrvbvg")=> 33,
    test3 raw("groovyyoyo")=> 55,
    test4 raw("roygbvroygbvroygbv")=> 103,
    answer => 6013
);

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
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

fn part2(input: &str) -> usize {
    let mut program = input.chars().map(Waypoint::from).to_vec();
    program.sort();

    let mut waypoints = Waypoints::new();

    for next_waypoint in program.into_iter() {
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
