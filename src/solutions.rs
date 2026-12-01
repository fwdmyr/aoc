use crate::common::{Error, Identifier, Part, SolutionFn};

pub mod year2026;

#[rustfmt::skip]
pub fn get_solution(id: Identifier) -> Result<SolutionFn, Error> {
    match id {
        Identifier { year: 2026, day: 01, part: Part::One, } => Ok(year2026::day01::part1),
        _ => Err(Error::NotImplementedError),
    }
}
