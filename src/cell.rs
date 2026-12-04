use crate::error::Error;
pub trait Cell: Clone + PartialEq + Default {
    fn to_char(&self) -> char;
    fn from_char(c: char) -> Result<Self, Error>;
    fn random() -> Self;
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


