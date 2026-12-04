use crate::error::Error;
pub trait Cell: Clone + PartialEq + Default {
    fn to_char(&self) -> char;
    fn from_char(c: char) -> Result<Self, Error>;
    fn random() -> Self;
    fn colour(&self) -> &'static str;
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood{
    Moore,
    VonNeumann,
}

impl Neighbourhood{
    pub fn offsets(&self) -> &[(isize, isize)]{
        match self{
            Neighbourhood::VonNeumann => &[(0,-1), (1,0), (0,1), (-1,0)],
            Neighbourhood::Moore => &[(-1, -1), (0, -1), (1, -1),(-1, 0),(1, 0),(-1, 1),(0, 1), (1, 1)],
        }
        
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moore_has_8_neighbours() {
        assert_eq!(Neighbourhood::Moore.offsets().len(), 8);
    }

    #[test]
    fn von_neumann_has_4_neighbours() {
        assert_eq!(Neighbourhood::VonNeumann.offsets().len(), 4);
    }

    #[test]
    fn von_neumann_order_is_up_right_down_left() {
        assert_eq!(
            Neighbourhood::VonNeumann.offsets(),
            &[(0, -1), (1, 0), (0, 1), (-1, 0)]
        );
    }
}
