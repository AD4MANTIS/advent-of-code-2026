use std::{collections::HashMap, str::FromStr};

use lib::maps::offset::Offset;

#[derive(Clone)]
pub enum LocationInstruction {
    At(Offset),
    From { location: String, offset: Offset },
    Between { x: String, y: String },
}

#[must_use]
pub fn parse_location_instruction(s: &str) -> Option<(&str, LocationInstruction)> {
    let (location, instruction) = s.split_once(" is ")?;

    Some((location, instruction.parse().ok()?))
}

impl FromStr for LocationInstruction {
    type Err = ();

    fn from_str(instruction: &str) -> Result<Self, Self::Err> {
        Ok(if let Some((_, offset)) = instruction.split_once("at ") {
            Self::At(offset.parse()?)
        } else if let Some((_, locations)) = instruction.split_once("between ") {
            let Some((x, y)) = locations.split_once(" and ") else {
                return Err(());
            };

            Self::Between {
                x: x.to_owned(),
                y: y.to_owned(),
            }
        } else if let Some((offset, location)) = instruction.split_once(" from ") {
            Self::From {
                location: location.to_owned(),
                offset: offset.parse()?,
            }
        } else {
            return Err(());
        })
    }
}

#[must_use]
pub fn find_location(location: &str, locations: &HashMap<&str, LocationInstruction>) -> Offset {
    let instruction = locations
        .get(location)
        .expect("Location should be available");

    match instruction {
        LocationInstruction::At(offset) => offset.clone(),
        LocationInstruction::From { location, offset } => {
            find_location(location, locations) + offset
        }
        LocationInstruction::Between { x, y } => {
            find_location(x, locations).midway(find_location(y, locations))
        }
    }
}
