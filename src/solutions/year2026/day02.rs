#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Instruction {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl Instruction {
    fn get_optimal_order(self) -> impl Iterator<Item = &'static Self> {
        let offset = self as usize;
        PATTERN[1 + offset..=6 + offset].iter().rev()
    }

    fn compute_distance(self, other: Self) -> usize {
        let from = self as usize;
        let to = other as usize;
        if from < to { to - from } else { 6 - from + to }
    }
}

impl TryFrom<char> for Instruction {
    type Error = ();

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(Self::R),
            'o' => Ok(Self::O),
            'y' => Ok(Self::Y),
            'g' => Ok(Self::G),
            'b' => Ok(Self::B),
            'v' => Ok(Self::V),
            _ => Err(()),
        }
    }
}

impl TryFrom<usize> for Instruction {
    type Error = ();

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::R),
            1 => Ok(Self::O),
            2 => Ok(Self::Y),
            3 => Ok(Self::G),
            4 => Ok(Self::B),
            5 => Ok(Self::V),
            _ => Err(()),
        }
    }
}

static PATTERN: [Instruction; 12] = [
    Instruction::R,
    Instruction::O,
    Instruction::Y,
    Instruction::G,
    Instruction::B,
    Instruction::V,
    Instruction::R,
    Instruction::O,
    Instruction::Y,
    Instruction::G,
    Instruction::B,
    Instruction::V,
];

#[derive(Debug)]
struct InstructionCounts([usize; 6]);

impl InstructionCounts {
    fn new() -> Self {
        Self([0, 0, 0, 0, 0, 0])
    }
    fn get(&mut self, instruction: Instruction) -> &mut usize {
        &mut self.0[instruction as usize]
    }
}

fn advance(pointer: usize, instruction: Instruction) -> usize {
    let pointer_instruction = Instruction::try_from(pointer % 6).unwrap();
    pointer + pointer_instruction.compute_distance(instruction)
}

fn parse_lines(lines: Vec<&str>) -> Vec<Instruction> {
    lines
        .first()
        .unwrap()
        .chars()
        .filter_map(|ch| Instruction::try_from(ch).ok())
        .collect()
}

pub fn part1(lines: Vec<&str>) -> u64 {
    let program = parse_lines(lines);
    program.into_iter().fold(0, advance) as u64
}

pub fn part2(lines: Vec<&str>) -> u64 {
    let program = parse_lines(lines);
    let mut instruction_counts = InstructionCounts::new();
    for instruction in program {
        *instruction_counts.get(instruction) += 1;
    }
    let mut pointer = 0;
    let mut curr = Instruction::R;
    while let Some(&instruction) = curr
        .get_optimal_order()
        .find(|i| *instruction_counts.get(**i) > 0)
    {
        let distance = curr.compute_distance(instruction);
        pointer += distance + 6 * (*instruction_counts.get(instruction) - 1);
        *instruction_counts.get(instruction) = 0;
        curr = instruction;
    }
    pointer as u64
}
