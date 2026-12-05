#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Field {
    Ground,
    Tree,
}

impl TryFrom<char> for Field {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Field::Ground),
            '#' => Ok(Field::Tree),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum CountAlgorithm {
    Regular,
    Rotated,
}

#[derive(Debug)]
struct Grid(Vec<Vec<Field>>);

impl Grid {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cols(&self) -> usize {
        self.0.first().unwrap().len()
    }

    fn get_unchecked(&self, row: usize, col: usize) -> Field {
        self.0[row][col]
    }

    fn get(&self, row: usize, col: usize) -> Option<Field> {
        if col < self.cols() && row < self.rows() {
            Some(self.get_unchecked(row, col))
        } else {
            None
        }
    }

    fn count_squares(&self, algo: CountAlgorithm) -> usize {
        (0..self.rows())
            .flat_map(|row| {
                (0..self.cols()).map(move |col| self.count_squares_top_left(row, col, algo))
            })
            .sum()
    }

    fn count_squares_top_left(&self, row: usize, col: usize, algo: CountAlgorithm) -> usize {
        let n = (self.rows() - row).min(self.cols() - col);
        let mut count = 0;
        for i in 1..n {
            let ub = match algo {
                CountAlgorithm::Regular => 1,
                CountAlgorithm::Rotated => i,
            };
            for j in 0..ub {
                count += usize::from(
                    [
                        self.get(row + j, col),
                        self.get(row + i, col + j),
                        self.get(row + i - j, col + i),
                        self.get(row, col + i - j),
                    ]
                    .into_iter()
                    .all(|v| v == Some(Field::Tree)),
                );
            }
        }
        count
    }
}

impl TryFrom<Vec<&str>> for Grid {
    type Error = ();

    fn try_from(value: Vec<&str>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(());
        }
        Ok(Grid(
            value
                .into_iter()
                .map(|line| {
                    line.chars()
                        .filter_map(|ch| Field::try_from(ch).ok())
                        .collect()
                })
                .collect(),
        ))
    }
}

pub fn part1(lines: Vec<&str>) -> u64 {
    Grid::try_from(lines)
        .unwrap()
        .count_squares(CountAlgorithm::Regular) as u64
}

pub fn part2(lines: Vec<&str>) -> u64 {
    // For each possible square on the grid with topleft coordinate (i, j) and side length n:
    // - Init the four corners A = (i, j), B = (i+n, j), C = (i+n, j+n), D = (i, j+n)
    // - Then walk every possible configuration that stays within square bounds:
    //   - incr A.i, incr B.j, decr C.i, decr D.j
    Grid::try_from(lines)
        .unwrap()
        .count_squares(CountAlgorithm::Rotated) as u64
}
