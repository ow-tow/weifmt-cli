//! Command line front end for the wei formatter.

use std::process::ExitCode;

use weifmt::format_with_symbol;

const USAGE: &str = "\
weifmt - print wei amounts as decimal ether strings

usage:
  weifmt <wei> [options]

options:
  -d, --decimals <n>   fractional digits to keep, 0..=18 (default 18)
  -s, --symbol <text>  unit appended to the result (default ETH)
  -h, --help           show this text
";

#[derive(Debug, PartialEq, Eq)]
struct Options {
    input: String,
    decimals: u32,
    symbol: String,
}

enum Command {
    Run(Options),
    Help,
}

fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut input: Option<String> = None;
    let mut decimals: u32 = 18;
    let mut symbol = String::from("ETH");
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-d" | "--decimals" => {
                let value = iter.next().ok_or("--decimals needs a value")?;
                decimals = value
                    .parse::<u32>()
                    .map_err(|_| format!("`{value}` is not a decimal count"))?;
            }
            "-s" | "--symbol" => {
                symbol = iter.next().ok_or("--symbol needs a value")?;
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown option `{other}`"));
            }
            other => {
                if input.replace(other.to_string()).is_some() {
                    return Err(String::from("only one amount can be formatted at a time"));
                }
            }
        }
    }

    let input = input.ok_or("no amount given")?;
    Ok(Command::Run(Options { input, decimals, symbol }))
}

fn run(options: &Options) -> Result<String, String> {
    let cleaned = options.input.replace('_', "");
    let wei = cleaned
        .parse::<u128>()
        .map_err(|_| format!("`{}` is not a whole wei amount", options.input))?;
    format_with_symbol(wei, options.decimals, &options.symbol).map_err(|err| err.to_string())
}

fn main() -> ExitCode {
    match parse_args(std::env::args().skip(1)) {
        Ok(Command::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Run(options)) => match run(&options) {
            Ok(text) => {
                println!("{text}");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("weifmt: {message}");
                ExitCode::from(1)
            }
        },
        Err(message) => {
            eprintln!("weifmt: {message}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
