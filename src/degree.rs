use core::fmt;

#[derive(Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(test, derive(Debug))]
pub enum Degree {
    One,
    FlatTwo,
    Two,
    FlatThree,
    Three,
    Four,
    SharpFour,
    Five,
    FlatSix,
    Six,
    FlatSeven,
    Seven,
}

impl Degree {
    pub const IONIAN: [Self; 7] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
        Self::Seven,
    ];

    pub fn from_u8_lossy(value: u8) -> Self {
        use Degree::*;

        match value % 12 {
            0 => One,
            1 => FlatTwo,
            2 => Two,
            3 => FlatThree,
            4 => Three,
            5 => Four,
            6 => SharpFour,
            7 => Five,
            8 => FlatSix,
            9 => Six,
            10 => FlatSeven,
            _ => Seven,
        }
    }
}

impl fmt::Display for Degree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Degree::*;

        let s = match self {
            One => "1",
            FlatTwo => todo!(),
            Two => "2",
            FlatThree => todo!(),
            Three => "3",
            Four => "4",
            SharpFour => todo!(),
            Five => "5",
            FlatSix => todo!(),
            Six => "6",
            FlatSeven => todo!(),
            Seven => "7",
        };
        f.write_str(s)
    }
}
