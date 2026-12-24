// Enums give you a way of saying a value is one of a possible set of values.
//
// Say we need to work with IP addresses. Currently, there are two standards, version four and
// version six. Because these are the only possibilities we can enumerate all possible variants

enum IpAddrKind {
    V4,
    V6,
}

// We can also put data directly inside an enum variant
enum IpAddr {
    V4(String),
    V6(String),
}

// The enum above shows how they work, the name of each enum variant we defne also becomed a
// function that constructs the instance of the enum. IpAddr:V4() is a function call that takes a
// String argument and returns and instance of the IpAddr type. This gives us an advantage over
// using a struct containing the enum and the data aside from just simplicity, each variant can
// have different types and amounts of associated data. Version four IP addresses will always haev
// four numeric components so we could define this as:

enum IpAddrV2 {
    V4(u8, u8, u8, u8),
    V6(String),
}

// Let's look at another example:

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

// You can also define methods on enums just like with structs

impl Message {
    fn call(&self) {}
}

fn main() {
    // We can creae instances of variants like this:
    let _ipfour = IpAddrKind::V4;
    let _ipsix = IpAddrKind::V6;
    route(IpAddrKind::V4);

    let _ipfour = IpAddrV2::V4(127, 0, 0, 1);
    let _ipsix = IpAddrV2::V6(String::from("::1"));

    let _msg = Message::Quit;
    let _msg = Message::Move { x: 1, y: 2 };
    let _msg = Message::Write(String::from("hello world"));
    let _msg = Message::ChangeColor(0, 0, 0);

    // The standard library defines an enum Option, which encodes the very
    // common scenario where a value could be something or could be nothing. As
    // Rust does not have nulls the Option type allows us to represent that some
    // data is currently missing or invalid. The Option<T> enum is so useful its
    // even scoped by default so you don't need to import it.
    //
    // The <T> syntax will be discussed in greater detail later, but for now it
    // is a generic type parameter.
    let _num = Some(5);
    let _num: Option<i32> = Some(5);
    let _num: Option<i32> = None;
}

// All enum values are off the same enum type so we can define a function that just expects the
// type without caring what the value is
fn route(_ip_kind: IpAddrKind) {}
