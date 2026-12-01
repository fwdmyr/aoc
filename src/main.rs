use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    year: u16,
    #[arg(short, long)]
    day: u8,
    #[arg(short, long)]
    part: aoc::common::Part,
    #[arg(short, long)]
    input: PathBuf,
}

impl From<&Args> for aoc::common::Identifier {
    fn from(args: &Args) -> Self {
        Self {
            year: args.year,
            day: args.day,
            part: args.part,
        }
    }
}

fn main() -> Result<(), aoc::common::Error> {
    let args = Args::parse();
    let identifier = aoc::common::Identifier::from(&args);
    let contents =
        std::fs::read_to_string(args.input).map_err(|_| aoc::common::Error::FileReadError)?;
    let lines: Vec<&str> = contents.lines().collect();
    println!("Puzzle: {:?}", identifier);
    let solver = aoc::solutions::get_solution(identifier)?;
    let res = solver(lines)?;
    println!("Result: {}", res);
    Ok(())
}
