use std::{
    ops::{Add, Div, Mul, Neg, Sub},
    str::FromStr,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Offset {
    pub x: isize,
    pub y: isize,
}

impl Offset {
    #[must_use]
    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn x(x: isize) -> Self {
        Self { x, y: 0 }
    }

    #[must_use]
    pub const fn y(y: isize) -> Self {
        Self { x: 0, y }
    }

    #[must_use]
    pub const fn abs_distance(&self) -> usize {
        self.x.unsigned_abs() + self.y.unsigned_abs()
    }

    #[must_use]
    pub fn midway(&self, other: Self) -> Self {
        let diff = other - self;

        (diff / 2) + self
    }
}

impl Neg for Offset {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Add<&Self> for Offset {
    type Output = Self;

    fn add(self, rhs: &Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub<&Self> for Offset {
    type Output = Self;

    fn sub(self, rhs: &Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul<isize> for Offset {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<isize> for Offset {
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl FromStr for Offset {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((x, y)) = s.split_once(',') else {
            return Err(());
        };

        Ok(Self {
            x: x.parse().map_err(|_| ())?,
            y: y.parse().map_err(|_| ())?,
        })
    }
}

#[cfg(test)]
mod offset_tests {
    use super::*;

    #[test]
    fn test_offset_negation() {
        let offset = Offset { x: 1, y: -2 };

        let result = -offset;

        assert_eq!(result, Offset { x: -1, y: 2 });
    }

    #[test]
    fn test_offset_addition() {
        let offset1 = Offset { x: 1, y: 2 };
        let offset2 = Offset { x: 3, y: 4 };

        let result = offset1 + &offset2;

        assert_eq!(result, Offset { x: 4, y: 6 });
    }

    #[test]
    fn div_rounds_down() {
        assert_eq!(Offset::new(5, 10) / 2, Offset::new(2, 5));
    }

    #[test]
    fn midway_point() {
        assert_eq!(
            Offset::new(12, 3).midway(Offset::new(10, 10)),
            Offset::new(11, 6)
        );
    }
}
