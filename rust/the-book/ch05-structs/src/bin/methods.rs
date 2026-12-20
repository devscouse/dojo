#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// Methods seem to be just like methods on classes in python with a similar syntax
// All functions defined in the impl block are called associated functions but not all are methods,
// only those that have the self parameter are methods.
//
// Asssociated functions that aren't methods are often used for constructors. They are often called
// new, but this isn't a special name mandated by the language.
impl Rectangle {
    // &self is shorthand for self: &self.
    // Using just a bare self is rare, it usually indicates the method will change the instance
    // into something else and we don't want the caller to keep using from the original instance
    // after the transformation
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!(
        "The area of the rectangle is {} square pixels",
        rect1.area()
    );

    dbg!(&Rectangle::square(10));
}
