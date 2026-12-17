use std::io;

const FAHRENHEIT_CONVERSION_FACTOR: f64 = 5.0 / 9.0;

fn get_line_from_user(prompt: String) -> String {
    println!("{prompt}");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input
}

fn get_temperature_from_user() -> f64 {
    let input = get_line_from_user("Please enter the temperature value".to_string());
    let value: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a valid number");
            get_temperature_from_user()
        }
    };
    value
}

fn get_units_from_user() -> char {
    let input =
        get_line_from_user("Please enter your units (F for fahrenheit, C for celsius)".to_string())
            .trim()
            .to_uppercase();

    let result: char = if input == "C" {
        'C'
    } else if input == "F" {
        'F'
    } else {
        println!("Please enter either F or C to indicate your units to convert from");
        get_units_from_user()
    };
    result
}

fn get_input_from_user() -> (f64, char) {
    (get_temperature_from_user(), get_units_from_user())
}

fn fahrenheit_to_celsius(value: f64) -> f64 {
    (value - 32.0) * FAHRENHEIT_CONVERSION_FACTOR
}

fn celsius_to_fahrenheit(value: f64) -> f64 {
    (value / FAHRENHEIT_CONVERSION_FACTOR) + 32.0
}

fn main() {
    let (temp, units) = get_input_from_user();

    if units == 'F' {
        println!("Converting {temp}°{units} into °C");
        let result = fahrenheit_to_celsius(temp);
        println!("The result is {result}°C");
    } else {
        println!("Converting {temp}°{units} into °F");
        let result = celsius_to_fahrenheit(temp);
        println!("The result is {result}°F");
    }
}
