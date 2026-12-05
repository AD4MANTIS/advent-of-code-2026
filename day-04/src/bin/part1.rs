use std::str::FromStr;

lib::day!(0, part1,
    example => 16,
    test1 raw("rgbrgbrgbr") => 3,
    test2 raw("?rv") => 2,
    test3 raw("o??v???y") => 5,
    answer => 8039
);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum BarcodePart {
    Illegible,
    Color(Color),
}

#[derive(Debug, Clone)]
struct Barcode(Vec<BarcodePart>);

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => return Err(()),
        })
    }
}

impl TryFrom<char> for BarcodePart {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '?' => Self::Illegible,
            _ => Self::Color(Color::try_from(value)?),
        })
    }
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let barcode: Result<Vec<_>, _> = s.chars().map(BarcodePart::try_from).collect();
        Ok(Self(barcode?))
    }
}

fn part1(input: &str) -> usize {
    input.lines().map(shortest_sequence_of_instructions).sum()
}

fn shortest_sequence_of_instructions(line: &str) -> usize {
    let barcode = Barcode::from_str(line).expect("should parse Barcode");

    for index in 0..barcode.0.len() {
        let mut instructions = barcode.0[0..=index].to_vec();

        if instruction_prints_barcode(&mut instructions, &barcode) {
            return instructions.len();
        }
    }

    barcode.0.len()
}

fn instruction_prints_barcode(instructions: &mut [BarcodePart], barcode: &Barcode) -> bool {
    for (part, instruction_index) in barcode
        .0
        .iter()
        .zip(std::iter::repeat(0..instructions.len()).flatten())
    {
        let instruction = instructions[instruction_index];

        if *part == instruction || *part == BarcodePart::Illegible {
            continue;
        }

        if matches!(instruction, BarcodePart::Illegible) {
            instructions[instruction_index] = *part;
            continue;
        }

        return false;
    }

    true
}
