use crate::cell::{Cell, Neighbourhood};


pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    fn next_state(&self, current: &C, neighbours: &[C]) -> C;
}
