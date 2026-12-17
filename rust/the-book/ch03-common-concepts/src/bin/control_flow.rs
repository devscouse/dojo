fn main() {
    let number = 3;

    if number < 5 {
        println!("too low!");
    } else if number == 5 {
        println!("you got it!");
    } else {
        println!("too high!");
    }

    // Rust will not automatically convert a value into a boolean like other languages so something
    // like
    //
    // if number ...
    //
    // will not compile. An if statement needs a boolean expression.

    // Because if is an expression, we can use it for assignment
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {number}");

    // Loops
    // Loops are creating using the loop keyword, this will create a constant loop (similar to a
    // while true in other languages).
    //
    // break will exit the loop
    // continue will go to the next iteration of the loop immediately
    //
    // You can also break with a value e.g. break counter * 2; which can then be returned as the
    // result of the loop expression e.g. let result = loop {...}
    //
    // A label can be assigned to a loop, allowing for an inner loop to break out of the outer loop
    //
    // You can also return from inside a loop, which will always exit the current function.

    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }

    // For conditional loops we use the while keyword

    count = 0;
    while count < 5 {
        count += 1;
        println!("{count} bats hahaha");
    }

    // To loop through a collection we use for

    let numbers = [10, 20, 30];
    for element in numbers {
        println!("the value is {element}");
    }

    // It can also be used to loop through a range

    for number in (1..4).rev() {
        println!("{number}");
    }
}
