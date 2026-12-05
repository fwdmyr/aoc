use itertools::Itertools;

fn parse_line(line: &str) -> Vec<(u64, u64)> {
    line.split([',', '-'])
        .tuples()
        .map(|(start, end)| (start.parse().unwrap(), end.parse().unwrap()))
        .collect()
}

fn has_n_repeating_digits(digits: &str, n: usize) -> bool {
    debug_assert!(n > 0);
    if !digits.len().is_multiple_of(n) {
        return false;
    }
    let ref_digit_slice = &digits[0..n];
    for i in (n..digits.len()).step_by(n) {
        let digit_slice = &digits[i..i + n];
        if digit_slice != ref_digit_slice {
            return false;
        }
    }
    true
}

fn solve_impl<F: Fn(&str, usize) -> bool>(lines: Vec<&str>, pred: F) -> u64 {
    debug_assert!(lines.len() == 1);
    let ranges = parse_line(lines.first().unwrap());
    let mut res = 0;
    for (start, end) in ranges {
        for x in start..=end {
            let digits = x.to_string();
            let max_pattern_len = digits.len() / 2;
            if pred(&digits, max_pattern_len) {
                res += x;
            }
        }
    }
    res
}

pub fn part1(lines: Vec<&str>) -> u64 {
    solve_impl(lines, |digits, n| {
        digits.len() % 2 == 0 && has_n_repeating_digits(digits, n)
    })
}

pub fn part2(lines: Vec<&str>) -> u64 {
    solve_impl(lines, |digits, k| {
        (1..=k).any(|n| has_n_repeating_digits(digits, n))
    })
}
