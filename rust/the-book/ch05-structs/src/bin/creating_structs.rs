//  Structs is a collection that holds related named pieces of data (called fields)
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    // because the parameter names are the same we can use a shorthand syntax
    User {
        active: true,
        email,
        username,
        sign_in_count: 1,
    }
}

fn main() {
    let mut user = build_user(
        String::from("someone@example.com"),
        String::from("someuser123"),
    );

    // dot notation is used to get specific values
    println!("{}", user.username);
    println!("       active: {}", user.active);
    println!("        email: {}", user.email);
    println!("sign in count: {}", user.sign_in_count);

    // if the instance is mutable, we can change the value of fields
    // however, the entire instasnce will be mutable, Rust doesn't support field level mutability
    user.sign_in_count += 1;

    // it is often useful to create a new User instance with mostly the same fields but a few
    // changes, Rust provides a shorthand for this
    let _user = User {
        email: String::from("another@example.com"),
        ..user
    };

    // note that the update syntax here behaves like an assignement, it moves the data meaning in
    // this case the user variable can no longer be used because the username String value that was
    // in user has been moved into _user. If we had also given _user the value for username, then
    // all remaining fields would have the Copy trait and could therefore be copied from user
    // instead of being moved, allowing user to still be usable.

    // Rust also supports structs that look like tuples, called tuple structs. They have the added
    // meaning given by the struct name but don't have field names. For example, we can use them
    // to represent RGB colours:
    //
    // struct Color(i32, i32, i32);
    // let _black = Color(0, 0, 0);

    // You can also define structs without any fields. These are called unit like structs. They can
    // be useful when you need to implement a trait on some type but don't have any data that you
    // want to store in the type itself. Traits are discussed more later.

    struct AlwaysEqual;
    let _subject = AlwaysEqual;

    // In the user example we deliberately used String instead of &str because we want each
    // instance of the struct to own all of its data and for that data to be valid for as long as
    // the entire struct is valid. It is also possible for structs to store references to data
    // owned by something else, but this requires using lifetimes (discussed later).
}
