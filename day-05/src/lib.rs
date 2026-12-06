use std::str::FromStr;

use lib::ToVec;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
    Append(u32),
    /// [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
    Mul(u32),
    /// [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
    Div(u32),
    /// [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
    Replace(char, char),
    /// [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
    Oct,
    /// [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
    Bksp,
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn to_digit(c: char) -> Result<u32, ()> {
            c.to_digit(10).ok_or(())
        }

        Ok(
            match s
                .trim_start_matches('[')
                .trim_end_matches(']')
                .chars()
                .to_vec()
                .as_slice()
            {
                [a] => Self::Append(to_digit(*a)?),
                ['*', a] => Self::Mul(to_digit(*a)?),
                ['/', a] => Self::Div(to_digit(*a)?),
                [a, '-', '>', b] => Self::Replace(*a, *b),
                ['o', ..] => Self::Oct,
                ['b', ..] => Self::Bksp,
                _ => return Err(()),
            },
        )
    }
}

impl Button {
    pub fn press(&self, previous: u32) -> Result<u32, std::num::ParseIntError> {
        match self {
            Self::Append(a) => format!("{previous}{a}").parse(),
            Self::Mul(a) => Ok(previous * a),
            Self::Div(a) => Ok(previous / a),
            Self::Replace(a, b) => previous.to_string().replace(*a, &b.to_string()).parse(),
            Self::Oct => format!("{previous:o}").parse(),
            Self::Bksp => Ok(previous / 10),
        }
    }
}
