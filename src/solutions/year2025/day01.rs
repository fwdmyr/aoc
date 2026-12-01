fn parse_line(line: &str) -> i64 {
    debug_assert!(line.len() > 1);
    let skip_first_and_parse = |s: &str| s[1..].parse::<i64>().unwrap();
    match line.chars().next() {
        Some('L') => -skip_first_and_parse(line),
        Some('R') => skip_first_and_parse(line),
        _ => panic!(),
    }
}

fn parse_lines(lines: Vec<&str>) -> Vec<i64> {
    lines.into_iter().map(parse_line).collect()
}

pub fn part1(lines: Vec<&str>) -> u64 {
    let rotations = parse_lines(lines);
    let mut pos = 50;
    let mut zeros = 0;
    for rotation in rotations {
        pos += rotation;
        zeros += u64::from(pos % 100 == 0);
    }
    zeros
}

pub fn part2(lines: Vec<&str>) -> u64 {
    let rotations = parse_lines(lines);
    let mut pos = 50;
    let mut zeros = 0;
    for rotation in rotations {
        let abs_rotation = rotation.unsigned_abs();
        if rotation < 0 {
            zeros += (abs_rotation + (100 - pos) % 100) / 100;
            pos = (pos + (100 - (abs_rotation % 100))) % 100;
        } else {
            zeros += (pos + abs_rotation) / 100;
            pos = (pos + abs_rotation) % 100;
        }
    }
    zeros
}
