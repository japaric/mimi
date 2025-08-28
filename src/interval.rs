use core::fmt;
use core::fmt::Write as _;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug)]
pub enum Interval {
    P0 = 0,
    m2,
    M2,
    m3,
    M3,
    P4,
    TT,
    P5,
    m6,
    M6,
    m7,
    M7,
    P8,
    m9,
    M9,
    m10,
    M10,
}

impl Interval {
    pub fn half_steps(self, direction: Direction) -> i8 {
        let half_steps = self as i8;
        match direction {
            Direction::Ascending => half_steps,
            Direction::Descending => -half_steps,
        }
    }
}

impl TryFrom<u8> for Interval {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Interval::*;

        Ok(match value {
            0 => P0,
            1 => m2,
            2 => M2,
            3 => m3,
            4 => M3,
            5 => P4,
            6 => TT,
            7 => P5,
            8 => m6,
            9 => M6,
            10 => m7,
            11 => M7,
            12 => P8,
            13 => m9,
            14 => M9,
            15 => m10,
            16 => M10,
            _ => return Err(()),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Ascending,
    Descending,
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Direction::Ascending => '↑',
            Direction::Descending => '↓',
        };
        f.write_char(c)
    }
}
