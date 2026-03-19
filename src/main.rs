use std::fs::File;
use std::io::{self, BufRead, BufReader};
use clap::Parser;
use fancy_regex::Regex;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    // Input filename
    #[arg(
        required = false,
        help = "Filename, leave empty for stdin",
        default_value = ""
    )]
    filename: String,

    // Start from string
    #[arg(
        short,
        long = "start",
        required = false,
        default_value = "",
        help = "Start when regular expression matches the given string"
    )]
    start: String,

    // Start after
    #[arg(
        long,
        required = false,
        default_value_t = false,
        help = "Start after the first occurrence, omitting the first matched row"
    )]
    start_after: bool,

    // End to string
    #[arg(
        short,
        long,
        required = false,
        default_value = "",
        help = "End when regular expression matches the given string"
    )]
    end: String,

    // End before the end match
    #[arg(
        long,
        required = false,
        default_value_t = false,
        help = "End before the first occurrence, omitting the last matched row"
    )]
    end_before: bool,
}

fn process<R:BufRead>(args: &Args, reader: R) -> io::Result<()> {
    let start = Regex::new(&args.start).unwrap();
    let end = Regex::new(&args.end).unwrap();

    let mut has_started: bool = false;
    let mut has_ended: bool = false;

    if args.start.is_empty() {
        has_started = true;
    }

    for line in reader.lines() {
        let l = line.unwrap();
        if !has_started && !args.start.is_empty() && start.is_match(&l).unwrap() {
            has_started = true;
            has_ended = false;

            if args.start_after {
                continue;
            }
        }

        if !has_started {
            continue;
        }

        if !args.end.is_empty() && end.is_match(&l).unwrap() {
            has_ended = true;

            if args.end_before {
                break;
            }
        }

        println!("{}", l);

        if has_ended {
            break;
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    match args.filename.is_empty() {
        true => {
            let stdin = io::stdin();
            let reader = stdin.lock();
            process(&args, reader)?;
        }

        _ => {
            let file = File::open(&args.filename)?;
            let reader = BufReader::new(file);
            process(&args, reader)?;
        }
    }

    Ok(())
}
