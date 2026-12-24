#![allow(dead_code)]
#![allow(unused_variables)]

fn main() {
    // Updating a String
    // This is done by giving a string slice to the push_str method. We use a
    // string slice because we don't want push_str to take ownership of the
    // parameter
    let mut s = "foo".to_string();
    s.push_str("bar");

    // Concatenating with + or format!
    let s1 = "Hello, ".to_string();
    let s2 = "World!".to_string();
    let s3 = s1 + &s2;

    // The actual method called here is add(self, s: &str) -> String. Ownership
    // of s1 is taken but not s2. Because we assign the result into s3, this means
    // s1 is no longer valid but s2 is still fine to use.

    // Internal Representation
    let s1 = "Hola".to_string();
    let s2 = "Здравствуйте".to_string();

    // Rust measures string length by the number of bytes it takes to store the
    // data. s1 here has a length of 4 because ASCII characters only take 1 byte
    // in UTF-8, however s2 has a length of 24 because each character takes 2
    // bytes to store.k

    // It is for this reason that Rust strings do not support indexing, because
    // an index into a string's bytes won't always yield a valid Unicode scalar
    // value

    // Slicing Strings
    let s1 = "Hello World".to_string();
    let slice = &s1[0..5];

    // Slicing strings can cause an error if your slice contains an incomplete
    // unicode scalar value

    // Iterating over Strings
    // The best way to operate on pieces of strings is to be explicit about
    // whether you want characters or bytes using either the chars or bytes method
    // according to your need.

    let s = "Зд";
    for c in "Зд".chars() {
        println!("{c}");
    }

    for b in "Зд".bytes() {
        println!("{b}");
    }
}
