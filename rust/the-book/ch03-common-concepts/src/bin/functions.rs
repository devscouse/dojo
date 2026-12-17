fn main() {
    println!("Hello world!");

    /* Expressions evaluate to a value. A math operation, calling a function, or calling a macro is
     * an expression. A new scope block created with curly braces is an expression, like the one below.
     */
    let value = {
        let x = five();
        plus_one(x)
    };

    print_labeled_measurement(value, 'm');
}

/* In function signatures, you must declare the type of each parameter.
 */

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

/* The return type is declared after an arrow ->. You can return a value early using the return
 * keyword but most functions just return the last expression implicitly.
 */
fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
