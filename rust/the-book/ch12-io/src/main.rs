// Rust's speed, safety, single binary output, and cross-platform support make
// it an ideal language for creating CLI tools. For our project we will make
// our own version of the classic command line tool grep.
//
// In the simplest use case grep searches a specified file for a specified string
// pattern.

use std::env;
use std::fs;
use std::process;
use std::error::Error;
use ch12_io::search;

#[derive(Debug)]
struct Config {
    query: String,
    filepath: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Self, &str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }

        Ok(Self {
            query: args[1].clone(),
            filepath: args[2].clone(),
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filepath)?;
    dbg!(&contents);
    
    for line in search(&config.query, &contents) {
        println!("{line}");
    }

    Ok(())
}

fn main() {
    // Collects the arguments given to the binary as a vector of strings
    // The first will always be the name of the binary being executed, which in
    // our case with a cargo run is target/debug/ch12-io
    let args: Vec<String> = env::args().collect();
    dbg!(&args);

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });
    dbg!(&config);

    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
