use itertools::Itertools;

fn parse_line(line: &str) -> Vec<u8> {
    line.chars()
        .map(|ch| ch.to_digit(10).unwrap() as u8)
        .collect()
}

fn parse_lines(lines: Vec<&str>) -> Vec<Vec<u8>> {
    lines.into_iter().map(parse_line).collect()
}

pub fn part1(lines: Vec<&str>) -> u64 {
    let banks = parse_lines(lines);
    banks.into_iter().fold(0, |acc, bank| {
        let (tens, ones) = bank
            .into_iter()
            .tuple_windows()
            .fold(
                (0, 0),
                |(t, o), (a, b)| {
                    if a > t { (a, b) } else { (t, o.max(a).max(b)) }
                },
            );
        acc + (10 * tens + ones) as u64
    })
}

pub fn part2(lines: Vec<&str>) -> u64 {
    let banks = parse_lines(lines);
    debug_assert!(!banks.is_empty());
    let batteries_per_bank = banks.first().unwrap().len();
    let mut joltage = 0;
    for bank in banks {
        debug_assert!(bank.len() == batteries_per_bank);
        let mut offset = 0;
        let mut bank_joltage = 0;
        for battery in (0..12).rev() {
            let bank_slice = &bank[offset..batteries_per_bank - battery];
            debug_assert!(!bank_slice.is_empty());
            let (position, value) = bank_slice
                .iter()
                .enumerate()
                .max_by(|(i, a), (j, b)| a.cmp(b).then_with(|| j.cmp(i)))
                .unwrap();
            bank_joltage = 10 * bank_joltage + *value as u64;
            offset += position + 1;
        }
        joltage += bank_joltage;
    }
    joltage
}
