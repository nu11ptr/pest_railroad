use clap::Parser;
use std::{
    error,
    fs::File,
    io::{self, Read, Write},
};

#[derive(clap::Parser)]
#[command(
    author,
    version,
    about = "A Pest railroad diagram generator",
    long_about = "A Pest railroad diagram generator.

If no input file are given, read from stdin. If output file is not given, write to stdout."
)]
struct Options {
    #[arg(help = "Input file")]
    input: Option<String>,
    #[arg(short, help = "Output file")]
    output: Option<String>,
}

fn run<R: Read, W: Write>(mut reader: R, mut writer: W) -> Result<(), Box<dyn error::Error>> {
    // 1. Read in
    let mut src = String::new();
    reader.read_to_string(&mut src)?;

    // 2. generate diagram
    let (diagram, warnings) = pest_railroad::generate_diagram(&src)?;

    // 3. print warnings
    for warning in warnings {
        eprintln!("Warning: {}", warning);
    }

    // 4. output diagram
    write!(writer, "{diagram}")?;

    Ok(())
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let args = Options::parse();

    let reader = if let Some(input) = args.input.as_ref() {
        Box::new(File::open(input)?) as Box<dyn Read>
    } else {
        Box::new(io::stdin()) as Box<dyn Read>
    };

    let writer = if let Some(output) = args.output.as_ref() {
        Box::new(File::create(output)?) as Box<dyn Write>
    } else {
        Box::new(io::stdout()) as Box<dyn Write>
    };

    run(reader, writer)?;

    Ok(())
}
