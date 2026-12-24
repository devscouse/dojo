#![allow(clippy::vec_init_then_push)]
#![allow(clippy::useless_vec)]
#![allow(dead_code)]

// Vectors allow you to store multiple values in a single data structure stored
// next to each other in memory. Vectors can only store data elements of the
// same type.

fn main() {
    // Creating a new empty vector
    let _v: Vec<i32> = Vec::new();

    // Creating a new vector with values initialized - here the type is assumed
    // to be Vec<i23>
    let _v = vec![1, 2, 3];

    // Updating a vector
    // As with any value in Rust, if we want to change it, we need to mark it as
    // mutable
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Reading elements in a vector
    let v = vec![1, 2, 3, 4, 5, 6]; // ignore

    // If no element exists at index 2 the program will panic
    let third: &i32 = &v[2];
    println!("The third element is {third}");

    // If no element exists at index 2, None will be returned
    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element"),
    }

    // When the program gains a valid reference to an element, the borrow checker
    // will enforce the ownership and borrowing rules. The code below would fail
    // to compile because we would require both an immutable and mutable borrow
    // to be available at the same time.
    // let first = &v[0];
    // v.push(7);
    // println!("The first element is {first}");

    // Iterating over elements in a vector
    for i in &v {
        println!("{i}");
    }

    let mut v = [1, 2, 3];
    for i in &mut v {
        *i *= 50;
    }

    // Using an Enum to store multiple types
    // Vectors can only store values of the same type, however we can represent
    // multiple different types by having the vector store Enum types
    enum MyData {
        Int(i32),
        Float(f64),
        Text(String),
    }
    let _my_data = vec![
        MyData::Int(2),
        MyData::Float(2.8),
        MyData::Text("hello world".to_string()),
    ];
}
