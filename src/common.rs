use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Part {
    One,
    Two,
}

#[derive(Debug)]
pub struct Identifier {
    pub year: u16,
    pub day: u8,
    pub part: Part,
}

#[derive(Debug)]
pub enum Error {
    FileReadError,
    NotImplementedError,
}

pub type SolutionFn = fn(Vec<&str>) -> Result<u64, Error>;
