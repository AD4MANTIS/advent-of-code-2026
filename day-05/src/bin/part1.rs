use std::{collections::HashSet, str::FromStr};

use lib::{ToVec, combinations::CombinationsIter};

use day_05::Button;

lib::day!(05, part1,
    example => 4268,
    answer => 26802
);

fn part1(input: &str) -> usize {
    let buttons = input.split(' ').flat_map(Button::from_str).to_vec();

    let combinations = (1..=3).flat_map(|length| buttons.iter().combinations(length));

    let mut reachable_numbers = HashSet::new();

    for combination in combinations {
        let mut current_number = 0;

        for button in combination {
            current_number = button.press(current_number).expect("Should parsre number");
        }

        reachable_numbers.insert(current_number);
    }

    reachable_numbers.iter().sum::<u32>() as usize
}
