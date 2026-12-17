fn main() {
    // Slices let you reference a contiguous sequence of elements in a collection. A slice is a
    // kind of reference, so it does not have ownership.
    //
    // Imagine we want to write a function that takes a string of words separated by spaces and
    // returns the first word it finds in that string.
    //
    // We would want to use a string slice, which is a reference to a contiguous sequence of the
    // elements of a String, here is an example:

    let s = String::from("hello world");
    let _hello = &s[0..5];
    let _world = &s[6..11];

    // Rather than a reference to the entire String, _hello is a reference to the portion of the
    // String, it contains the address of the start of the slice and a length.

    let _first_word = first_word(&s);

    // Now that we know about string slices, we can properly understand string literals. The type
    // of a string literal is &str (a string slice), it is a slice pointing to the binary file.
    // This is also why string literals are immutable.

    // When typing the parameters in our functions we would want to type any strings as &str, this
    // allows the consumer to pass in a literal, a slice, or a full String, giving a much more
    // flexible contract without losing functionality.

    // The same concepts discussed here also apply to slices of an array.
}

// A string slice is written as &str
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    s
}
