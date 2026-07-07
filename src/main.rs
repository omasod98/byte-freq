use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use bfreq::{count_bytes, entropy, printable, top_entries, total};

const USAGE: &str = "usage: bfreq <file> [--top N]";

fn main() -> ExitCode {
    let mut path: Option<PathBuf> = None;
    let mut top = 16usize;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--top" => {
                let Some(value) = args.next() else {
                    eprintln!("bfreq: --top needs a value");
                    return ExitCode::from(2);
                };
                match value.parse::<usize>() {
                    Ok(parsed) => top = parsed,
                    Err(_) => {
                        eprintln!("bfreq: invalid --top value: {value}");
                        return ExitCode::from(2);
                    }
                }
            }
            _ if arg.starts_with("--top=") => {
                let value = &arg["--top=".len()..];
                match value.parse::<usize>() {
                    Ok(parsed) => top = parsed,
                    Err(_) => {
                        eprintln!("bfreq: invalid --top value: {value}");
                        return ExitCode::from(2);
                    }
                }
            }
            _ if arg.starts_with('-') => {
                eprintln!("bfreq: unknown flag: {arg}");
                return ExitCode::from(2);
            }
            _ => {
                if path.is_some() {
                    eprintln!("bfreq: only one input file is accepted");
                    return ExitCode::from(2);
                }
                path = Some(PathBuf::from(arg));
            }
        }
    }

    let Some(path) = path else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };

    let data = match fs::read(&path) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("bfreq: cannot read {}: {error}", path.display());
            return ExitCode::from(1);
        }
    };

    let counts = count_bytes(&data);
    let bytes = total(&counts);
    println!("file: {}", path.display());
    println!("bytes: {bytes}");
    println!("entropy: {:.4} bits/byte", entropy(&counts));
    println!("top {top}:");

    for entry in top_entries(&counts, top) {
        let percent = if bytes == 0 {
            0.0
        } else {
            entry.count as f64 * 100.0 / bytes as f64
        };
        match printable(entry.byte) {
            Some(ch) => println!(
                "  0x{:02x} {:?} {:>10} {:>6.2}%",
                entry.byte, ch, entry.count, percent
            ),
            None => println!(
                "  0x{:02x}      {:>10} {:>6.2}%",
                entry.byte, entry.count, percent
            ),
        }
    }

    ExitCode::SUCCESS
}
