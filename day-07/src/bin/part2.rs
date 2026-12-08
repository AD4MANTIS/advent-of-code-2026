use std::collections::HashMap;

use day_07::{LocationInstruction, parse_location_instruction};
use lib::maps::offset::Offset;

lib::day!(07, part2,);

fn part2(input: &str) -> Offset {
    //     let (x_instruction, locations): (Vec<_>, Vec<_>)= input
    //         .lines()
    //         .filter_map(|line| parse_location_instruction(line))
    //         .partition(|instruction| matches!(instruction.1, LocationInstruction::Between { ref x, ref y } if x == "X"));
    //
    //     let x_instruction = &x_instruction[0];
    //     let LocationInstruction::Between { x: _, y } = &x_instruction.1 else {
    //         panic!("Found X in an unsupported custome instruction")
    //     };
    //
    //     let locations = HashMap::from_iter(locations);
    //
    //     find_location(x_instruction.0, &locations).midway(find_location(y, &locations))
    //

    find_location_part2_temp(
        "X",
        &mut HashMap::from_iter(
            input
                .lines()
                .filter_map(|line| parse_location_instruction(line)),
        ),
    )
    .unwrap_or_default()
}

pub fn find_location_part2_temp(
    location: &str,
    locations: &mut HashMap<&str, LocationInstruction>,
) -> Option<Offset> {
    let instruction = locations.get(location).cloned().or_else(|| {
        // println!("Searching for {location}");
        let new_instruction = locations.iter().find_map(|(location_key, instruction)| {
            let LocationInstruction::Between { x, y } = instruction else {
                return None;
            };

            if x == location {
                // println!("found {location} in x. Now searching {location_key} and {y}");
                Some(((*location_key).to_owned(), y.to_owned()))
            } else if y == location {
                Some(((*location_key).to_owned(), x.to_owned()))
            } else {
                None
            }
        })?;

        locations.remove(new_instruction.0.as_str());

        Some(LocationInstruction::Between {
            x: new_instruction.0,
            y: new_instruction.1,
        })
    })?;

    Some(match &instruction {
        LocationInstruction::At(offset) => offset.clone(),
        LocationInstruction::From { location, offset } => {
            find_location_part2_temp(location, locations)? + offset
        }
        LocationInstruction::Between { x, y } => {
            find_location_part2_temp(x, locations)?.midway(find_location_part2_temp(y, locations)?)
        }
    })
}
