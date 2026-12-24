fn main() {
    // The if let syntax lets you combine if and let into a less verbose way to
    // handle values that match one pattern while ignoring the rest.

    // For example the code below:

    // let config_max = Some(3u8);
    // match config_max {
    //     Some(max) => println!("The maximum value is set to {max}"),
    //     _ => (),
    // }

    // Could be represented as:

    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum value is set to {max}");
    }

    // We can also include an else statement:

    let config_max: Option<u8> = None;
    if let Some(max) = config_max {
        println!("The maximum value is set to {max}");
    } else {
        println!("Warning: config does not set a max value");
    }

    enum UsState {
        Alaska,
        Alabama,
    }

    enum Coin {
        Penny,
        Dime,
        Nickel,
        Quarter(UsState),
    }

    fn describe_state_quarter(coin: Coin) -> Option<String> {
        let Coin::Quarter(state) = coin else {
            return None;
        };
        if let UsState::Alaska = state {
            Some("It is really cold here!".to_string())
        } else {
            Some("I don't know much about this state".to_string())
        }
    }

    let coins: [Coin; 5] = [
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
        Coin::Quarter(UsState::Alabama),
    ];
    for coin in coins {
        let coin_desc = describe_state_quarter(coin);
        if let Some(desc) = coin_desc {
            println!("{desc}");
        }
    }
}
