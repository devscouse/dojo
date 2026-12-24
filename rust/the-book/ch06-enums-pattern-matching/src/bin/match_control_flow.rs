// match allows you to compare a value against a series of patterns and then
// execute code based on which pattern matches.
//
// if the code you want to execute is multiple lines you need to wrap it in
// curly braces.
//

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
    Pound,
}

fn value_in_cents(coin: Coin) -> u8 {
    // matches must be exhaustive, a missing pattern that is not represented in
    // the match expression will cause a compiler error
    //
    // In some cases we want to match only a select number of patterns and then
    // use common code for the remaining options, in this case the final pattern,
    // either named or unnamed (using the _ placeholder), will be a catch all for
    // all other possible patterns.
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}");
            50
        }
        _ => {
            println!("funny money! zero value");
            0
        }
    }
}

fn main() {
    let coins: [Coin; 6] = [
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
        Coin::Quarter(UsState::Alabama),
        Coin::Pound,
    ];
    for coin in coins {
        println!("{coin:?}");
        let coin_value = value_in_cents(coin);
        println!("has value {coin_value}");
        println!();
    }
}
