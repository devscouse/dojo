use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};
use std::time::{self, Duration}; 

#[derive(Debug)]
enum RunPart {
    One,
    Two,
}

impl RunPart {
    fn from_string(value: &str) -> Result<RunPart, Box<dyn Error>> {
        if value == "1" {
            return Ok(RunPart::One);
        } else if value == "2" {
            return Ok(RunPart::Two);
        }
        Err(format!("RunPart {value} is not valid, expected one of [1, 2]").into())
    }
}

#[derive(Debug)]
enum RunInput {
    Example,
    Test,
}

impl RunInput {
    fn from_string(value: &str) -> Result<RunInput, Box<dyn Error>> {
        if value.to_lowercase() == "example" {
            return Ok(RunInput::Example);
        } else if value.to_lowercase() == "test" {
            return Ok(RunInput::Test);
        }
        Err(format!("RunInput {value} is not valid, expected one of ['example', 'test']").into())
    }
}

pub struct RunConfig {
    part: RunPart,
    input: RunInput,
}

impl RunConfig {
    fn from_cli_args(args: &[String]) -> Result<Self, Box<dyn Error>> {
        let input = RunInput::from_string(args.get(1).unwrap_or(&"example".to_string()))?;
        let part = RunPart::from_string(args.get(2).unwrap_or(&"1".to_string()))?;
        Ok(RunConfig { part, input })
    }
}

fn get_input_path(day_code: &str, config: &RunConfig) -> PathBuf {
    let fname = match config.input {
        RunInput::Test => "test.txt",
        RunInput::Example => "example.txt",
    };
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("inputs")
        .join(day_code)
        .join(fname)
}

fn get_answer_path(day_code: &str, config: &RunConfig) -> PathBuf {
    let fname = match config.input {
        RunInput::Example => {
            match config.part {
                RunPart::One => "exampleOne.txt",
                RunPart::Two => "exampleTwo.txt",
            }
        }
        RunInput::Test => {
            match config.part {
                RunPart::One => "testOne.txt",
                RunPart::Two => "testTwo.txt",
            }
        }
    };
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("answers")
        .join(day_code)
        .join(fname)
}


pub fn run(day_code: &str, part_one_fn: fn(&str) -> String, part_two_fn: fn(&str) -> String) -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let args: Vec<String> = env::args().collect();
    let config = RunConfig::from_cli_args(&args)?;

    let input_path = get_input_path(day_code, &config);
    if !input_path.exists() {
        let path_str = input_path.to_str().unwrap_or("");
        return Err(format!("No input file exists at {path_str}").into());
    }
    let input = fs::read_to_string(input_path)?;

    let func = match config.part {
        RunPart::One => part_one_fn,
        RunPart::Two => part_two_fn,
    };

    let mut durations: Vec<Duration> = Vec::new();
    let mut result = "ERROR".to_string();

    for i in 0..10 {
        println!("\nStarting run {i}");
        let start = time::Instant::now();
        result = func(&input);
        let elapsed = start.elapsed();
        durations.push(elapsed);
    }
    
    let average_ms = durations.iter().sum::<Duration>() / durations.len() as u32;
    println!("Answer is {result} (took {average_ms:.2?} ms on average)");

    let answer_path = get_answer_path(day_code, &config);
    if answer_path.exists() {
        let answer_contents = fs::read_to_string(answer_path)?;
        if answer_contents.trim() == result.trim() {
            println!("The answer is CORRECT");
        } else {
            println!("The answer is WRONG, expected {answer_contents}");
        }
    }
    Ok(())
}

