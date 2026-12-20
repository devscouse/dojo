// We can add an outer attributre to our struct to allow us to print out its content in a developer
// friendly (not user friendly manner)
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    // We can print the debug representation of a variable by using the :? specifier
    println!("{rect1:?}");
    println!(
        "The area of the rectangle is {} square pixels",
        area(&rect1)
    );

    // We can also print out the value using the dbg! macro, which takes ownership of an
    // expression, prints the file and line number, along with the resultant value of that
    // expression, then returns ownership of that value

    let scale = 2;
    let rect2 = Rectangle {
        width: dbg!(30 * scale),
        height: dbg!(50 * scale),
    };
    dbg!(&rect2);
}
