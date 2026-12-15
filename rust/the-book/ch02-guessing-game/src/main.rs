/* The prelude module contains the most commonly used parts of the rand crate.
 */
use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    /* First we call the rand::rng function that gives us the random number generator, local to the
     * current thread of execution and seeded by the OS.
     *
     * Then, we call random_range which takes a rande expression as an argument and generates a random
     * number in the range.
     *
     * The kind of range expression we use here takes the form start..=end
     */
    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        /* The let statement is used to create a variable. In Rust
         * variables are immutable by default. We can use the mut keyword to
         * make a variable mutable. Calling String::new() will return a new instance
         * of a String (a type provided by the standard library, representing a growable
         * UTF-8 encoded bit of text).
         *
         * The :: syntax in ::new indicates that new is an associated function of the
         * String type. In this case we are calling the new function to create a new,
         * empty string.
         */
        let mut guess = String::new();

        /* If we hadn't imported the io module we could still use this function by writing
         * std::io::stdin. The stdin function returns an instance of std::io::Stdin, a type that
         * represents a handle to the standard input of the terminal.
         *
         * .read_line calls the read_line method to get the input from the user. We also pass in
         * &mut guess as the argument so the handle knows where to put the user input.
         *
         * The & indicates that this argument is a reference, allowing the read_line function to access
         * the data without requiring a copy of that data. Like variables, references are immutable by
         * default, so we need to write &mut guess rather than just &guess.
         *
         * The read_line method will put whatever the user enters into the string we pass in, but it
         * will also return a Result value. Result is an enum type, with two variants Ok and Err.
         *
         * The Result type also has methods defined on them, including the expect method. If the
         * instance of Result is Err, expect will cause the program tho crash and display the message
         * that you passsed as an argument. If you don't call expect, the program will compile but with
         * a warning.
         */
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        /* Because our secret_number is a number type not a string type, we need to convert our guess
         * from the string into a number. The default number type is i32 (a signed 32 bit number).
         *
         * Here we are uswing trim to eliminate whitespace at the start and end, and parse which will
         * convert the string to another type. We are telling the Rust the number type we want by
         * putting u32 explicitly. Because we then compare guess and secret_number in a later step, Rust
         * will infer that secret_number should also be a u32 type.
         */
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue, // Go the next iteration of the loop
        };

        /* The curly brackets here are used to print the value of a variable. When printing the result
         * of an expression, empty curly brackets can be used followed by the expression as an argument. For
         * example:
         *
         * println("x={x} and y+2={}", y + 2);
         */
        println!("You guessed: {guess}");

        /* A match expression is made up of arms. An arms consists of a pattern to match against,
         * and the code that should be run if the value matches. Rust takes the value given and looks
         * through each arm in turn.
         */
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
