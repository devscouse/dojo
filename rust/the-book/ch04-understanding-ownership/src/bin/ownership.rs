// The Stack and the Heap
//
// The stack stores data of a known fixed size, the heap is a block of memory with regions that can
// be allocated by your program.
//
// When we allocate something to the heap, the allocator finds an empty spot that is big enough,
// and returns a pointer to that address. Because this pointer is a fixed size, it can go on the
// stack.
//
// Pushing to the stack is quicker because the allocator doesn't need to search for a space to put
// it. Accessing data on the stack is also slower than on the stack as you need to follow a pointer
// to get the data.
//
// When a function is called the values passed into the function (which could include pointers to
// heap memory) are pushed to the stack, when the function execution ends, they are popped of the
// stack.
//
// Keeping track of what parts of code are using what data on the heap, minimizing the amount of
// duplicate data on the heap, and cleaning up unused data on the heap so you don't run out of
// space are all issues that the concept of ownership in Rust aims to address.
//
//
// Ownership Rules
//
// - Each value in Rust has an owner
// - There can only be one owner at a time
// - When the owner goes out of scope, the value will be dropped

fn main() {
    // In the first example of ownership we will look at the scope of some
    // variables.
    //
    // The variable _s below is valid from the point its declared until the end
    // of the current scope

    {
        // not valid here
        let _s = "hello"; // valid from this point on
    } // scope over, not valid anymore

    // We will use the String data type to illustrate the rules of ownership.
    // Because the String is not a fixed size data type it is allocated on the
    // heap not the stack.
    //
    // A String is required over a string literal like above in many situations,
    // often we need our program to be able to manipulate or create a string at
    // runtime, string literals are immutable and don't allow for this.

    let mut s = String::from("hello");
    s.push_str(", world!");
    println!("{s}");

    // When we call String::from, its implementation requests the memory it
    // needs (this kind of thing is common across programming languages).
    //
    // However, the clean up varies across language. Those with a Garbage Collector
    // (e.g. python, javascript) will track and clean up the memory when it's
    // not being used. Those without a GC require the program to free the memory
    // when its not being used. This can lead to a few categories of bugs
    //
    // - memory leak (not used, not freed)
    // - invalid variable (used after free)
    // - double free (calling free on something that has already been freed)
    //
    // Rust is different, the memory is automatically returned once the variable
    // who owns it goes out of scope.
    //
    // When a variable goes out of scope, Rust automatically calls drop, which
    // the author of the String type can put in the code to ensure the memory is
    // returned appropriately.
    //
    //
    // Multiple variables can interact with the same data in different ways

    let _x = 5;
    let _y = _x;

    let _s1 = String::from("hello");
    let _s2 = _s1;

    // In the x, y example the value of _x is copied and set to be the value of _y,
    // however in the string example, the value (meaning the data, or the String
    // itself) isn't copied, it is the actual value of the variable that is on the stack,
    // which is the pointer to the data (and some other metadata like len and
    // capacity).
    //
    // This means we now have two variables _s1 and _s2 that both point to the
    // same chunk of data on the heap. So if _s1 goes out of scope before _s2,
    // how does Rust know not to call drop on the String and free that memory.
    //
    // Well, after the line let _s2 = _s1, Rust no longer considers _s1 as valid,
    // therefore Rust doesn't need to free if _s1 goes out of scope. This also
    // means that you can't use _s1 after this line either.
    //
    // There is a design choice implied by this, Rust will never automatically
    // create a deep copy of your data. It also won't do a shallow copy, it
    // effectively performs a move of the data.
    //
    // If we do want to have a deep copy of data on the heap, we can use a common
    // method called clone.

    let _s1 = String::from("hello");
    let _s2 = _s1.clone();

    // The mechanics of passing a value to a function are similar to those when
    // assigning a value to a variable. Passing a variable to a function will move
    // or copy depending on whether the data is on the stack or on the heap.

    let s = String::from("hello");
    takes_ownership(s); // value of s is moved into the function
    // s is no longer valid

    let x = 5;
    makes_copy(x); // value of x is copied into the function
    // x is still valid

    // Returning values from functions can also transfer ownership

    let _s1 = gives_ownership();
    let _s2 = String::from("hello");
    let _s3 = takes_and_gives_back(_s2);

    // While this works, taking ownership and the returning with every function
    // is a bit tedious. It's quite annoying that anything we pass would need to
    // be returned if we wanted to use it again.
    //
    // This is where the concept of references and borrowing comes in.
}

fn takes_ownership(some_string: String) {
    // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
// memory is freed.

fn makes_copy(some_integer: i32) {
    // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.

fn gives_ownership() -> String {
    // gives_ownership will move its
    // return value into the function
    // that calls it

    let some_string = String::from("yours"); // some_string comes into scope

    some_string // some_string is returned and
    // moves out to the calling
    // function
}

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into
    // scope

    a_string // a_string is returned and moves out to the calling function
}
