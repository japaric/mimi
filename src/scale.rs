use crate::degree::Degree;
use crate::note_name::NoteName;

#[derive(Clone, Copy)]
pub struct Scale {
    tonic: NoteName,
}

impl Scale {
    pub fn new(tonic: NoteName) -> Self {
        Self { tonic }
    }

    pub fn degree2name(&self, degree: Degree) -> NoteName {
        NoteName::from_u8_lossy(self.tonic as u8 + degree as u8)
    }

    pub fn name2degree(&self, name: NoteName) -> Degree {
        Degree::from_u8_lossy(12 + name as u8 - self.tonic as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degree2name() {
        use Degree::*;
        use NoteName::*;

        let scale = Scale::new(G);

        assert_eq!(G, scale.degree2name(One));
        assert_eq!(Ab, scale.degree2name(FlatTwo));
        assert_eq!(A, scale.degree2name(Two));
        assert_eq!(Bb, scale.degree2name(FlatThree));
        assert_eq!(B, scale.degree2name(Three));
        assert_eq!(C, scale.degree2name(Four));
        assert_eq!(Db, scale.degree2name(SharpFour));
        assert_eq!(D, scale.degree2name(Five));
        assert_eq!(Eb, scale.degree2name(FlatSix));
        assert_eq!(E, scale.degree2name(Six));
        assert_eq!(F, scale.degree2name(FlatSeven));
        assert_eq!(Gb, scale.degree2name(Seven));
    }

    #[test]
    fn name2degree() {
        use Degree::*;
        use NoteName::*;

        let scale = Scale::new(F);

        assert_eq!(One, scale.name2degree(F));
        assert_eq!(FlatTwo, scale.name2degree(Gb));
        assert_eq!(Two, scale.name2degree(G));
        assert_eq!(FlatThree, scale.name2degree(Ab));
        assert_eq!(Three, scale.name2degree(A));
        assert_eq!(Four, scale.name2degree(Bb));
        assert_eq!(SharpFour, scale.name2degree(B));
        assert_eq!(Five, scale.name2degree(C));
        assert_eq!(FlatSix, scale.name2degree(Db));
        assert_eq!(Six, scale.name2degree(D));
        assert_eq!(FlatSeven, scale.name2degree(Eb));
        assert_eq!(Seven, scale.name2degree(E));
    }
}
