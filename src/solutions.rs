use crate::common::{Error, Identifier, Part, SolutionFn};

pub mod year2025;
pub mod year2026;

#[rustfmt::skip]
pub fn get_solution(id: Identifier) -> Result<SolutionFn, Error> {
    match id {
        Identifier { year: 2025, day: 1, part: Part::One, } => Ok(year2025::day01::part1),
        Identifier { year: 2025, day: 1, part: Part::Two, } => Ok(year2025::day01::part2),
        Identifier { year: 2025, day: 2, part: Part::One, } => Ok(year2025::day02::part1),
        Identifier { year: 2025, day: 2, part: Part::Two, } => Ok(year2025::day02::part2),
        Identifier { year: 2025, day: 3, part: Part::One, } => Ok(year2025::day03::part1),
        Identifier { year: 2025, day: 3, part: Part::Two, } => Ok(year2025::day03::part2),
        Identifier { year: 2026, day: 1, part: Part::One, } => Ok(year2026::day01::part1),
        Identifier { year: 2026, day: 1, part: Part::Two, } => Ok(year2026::day01::part2),
        Identifier { year: 2026, day: 2, part: Part::One, } => Ok(year2026::day02::part1),
        Identifier { year: 2026, day: 2, part: Part::Two, } => Ok(year2026::day02::part2),
        Identifier { year: 2026, day: 3, part: Part::One, } => Ok(year2026::day03::part1),
        Identifier { year: 2026, day: 3, part: Part::Two, } => Ok(year2026::day03::part2),
        Identifier { year: 2026, day: 4, part: Part::One, } => Ok(year2026::day04::part1),
        Identifier { year: 2026, day: 4, part: Part::Two, } => Ok(year2026::day04::part2),
        _ => Err(Error::NotImplementedError),
    }
}
