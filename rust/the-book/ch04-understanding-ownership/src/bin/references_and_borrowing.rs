fn main() {
    // A reference is like a pointer, in that it is an address we can follow to access the
    // underlying data. Unlike a pointer, a reference is guaranteed to point to a valid value of a
    // particular type for the life of that reference.

    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of {s1} is {len}");

    // By passing in a reference (indicated by the ampersand &) we are giving the function a way to
    // access our pointer without giving it our pointer, we still own the pointer, we are just
    // letting someone use it temporarily a.k.a borrowing.
    //
    // Because the function is borrowing the data, it is not allowed to modify it in any way, this
    // is because references are immutable by default.
    //
    // If we want to modify a borrowed value we need to mark it as mutable.

    let mut s = String::from("hello");
    println!("The value of s was {s}"); // hello
    change(&mut s);
    println!("The value of s is now {s}"); // hello, world

    // Mutable references have one big restriction: if you have a mutable reference to a value,
    // you can have no other references to that value.
    //
    // Here is some code that will fail:
    //
    //     let mut s = String::from("hello");
    //     let r1 = &mut s;
    //     let r2 = &mut s;
    //     println!("{r1}, {r2}");
    //
    // The error will say that s cannot be borrowed as mutable more than once at a time.
    //
    // This prevents a data race at compile time, which is similar to a race condition and happens
    // when these three things occur:
    //
    // - Two or more pointers access the same data at the same time
    // - At least one of the pointers is being used to write to the data
    // - There is no mechanism being used to sync access to the data
    //
    // Data races cause undefined behaviour and can be difficult to diagnose and fix when you're
    // trying to track them down at runtime; Rust prevents this problem by having the compiler
    // refuse to compile code susceptible to this.
    //
    // Therefore similarly you can't have simultaneosly a immutable and mutable reference to a
    // variable.

    // Dangling Refernces
    //
    // IN languages with pointers, its easy to create a dangling pointer, something that references
    // a location in memory that has either been freed or given to something else. Rust's compiler
    // guarantees that references will never dangle, if you have a reference to some data, the
    // compiler ensures the data will not go out of scope.
}

// The ampersand here indicates that we are taking a reference to a variable, which in this case
// is a reference to a pointer (stored on the stack) to a String (stored on the heap).
fn calculate_length(s: &str) -> usize {
    // s is a reference to a String
    s.len()
} // Here, s goes out of scope. But because s does not have ownership of what
// it refers to, the String is not dropped.

fn change(s: &mut String) {
    s.push_str(", world");
}
