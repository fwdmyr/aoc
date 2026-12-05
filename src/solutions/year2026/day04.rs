#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(ch: char) -> Result<Color, Self::Error> {
        match ch {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            '?' => Ok(Color::Unknown),
            _ => Err(()),
        }
    }
}

fn parse_line(line: &str) -> Vec<Color> {
    line.chars()
        .filter_map(|ch| Color::try_from(ch).ok())
        .collect()
}

fn parse_lines<'a>(
    lines: impl IntoIterator<Item = &'a str>,
) -> impl IntoIterator<Item = Vec<Color>> {
    lines.into_iter().map(parse_line)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum PatternState {
    Valid(Color),
    Invalid,
}

impl PatternState {
    fn is_valid(&self) -> bool {
        matches!(self, PatternState::Valid(_))
    }
}

fn accumulate(acc: PatternState, color: &Color) -> PatternState {
    match (acc, color) {
        (PatternState::Invalid, _) => PatternState::Invalid,
        (PatternState::Valid(Color::Unknown), &rhs) => PatternState::Valid(rhs),
        (PatternState::Valid(lhs), Color::Unknown) => PatternState::Valid(lhs),
        (PatternState::Valid(lhs), &rhs) if lhs == rhs => PatternState::Valid(lhs),
        (PatternState::Valid(_), _) => PatternState::Invalid,
    }
}

fn find_shortest_pattern_len(barcode: Vec<Color>) -> usize {
    (1..barcode.len())
        .find(|&n| {
            (0..n).all(|k| {
                barcode
                    .iter()
                    .skip(k)
                    .step_by(n)
                    .fold(PatternState::Valid(Color::Unknown), accumulate)
                    .is_valid()
            })
        })
        .unwrap_or(barcode.len())
}

pub fn part1(lines: Vec<&str>) -> u64 {
    // The smaller the better, so we need to start small.
    // If our pattern size is N, we need to evaluate:
    // - For i in 0..N:
    //   - Are all [i, i+N, i+2N, ..., i+kN), where i+kN >= input.len() the same or unknown?
    parse_lines(lines)
        .into_iter()
        .map(find_shortest_pattern_len)
        .sum::<usize>() as u64
}

pub fn part2(lines: Vec<&str>) -> u64 {
    let barcode = parse_lines(lines).into_iter().flatten().collect();
    find_shortest_pattern_len(barcode) as u64
}
