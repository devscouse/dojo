// Waypoint pattern
// r o y g b v
// 6 elements in pattern
// r appears at position 0 and 6 and 12
// element x appearing at initial position y will appear at 6n + y

use std::collections::HashMap;

use log::debug;

#[derive(Eq, Hash, PartialEq, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const ALL: [Waypoint; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];
    const COUNT: u32 = Self::ALL.len() as u32;

    fn from_char(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Unsupported character"),
        }
    }

    fn init_position(&self) -> u32 {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

fn get_index_of_next_waypoint(current_pos: u32, target_waypoint: &Waypoint) -> u32 {
    let current_repeats = current_pos / Waypoint::COUNT;
    let waypoint_position = target_waypoint.init_position();

    let result = (current_repeats * Waypoint::COUNT) + waypoint_position;
    if result > current_pos {
        return result;
    }
    ((current_repeats + 1) * Waypoint::COUNT) + waypoint_position
}

fn part_one(input: &str) -> String {
    if input.is_empty() {
        panic!("Expected a non empty string");
    }
    let mut current_pos = 0;

    for char in input.chars() {
        if char.is_whitespace() {
            continue;
        }
        let target_waypoint = Waypoint::from_char(char);
        debug!("Looking for '{char}' {target_waypoint:?}");
        current_pos = get_index_of_next_waypoint(current_pos, &target_waypoint);
        debug!("Moved to {current_pos}");
    }
    current_pos.to_string()
}

// Goal is to re-arrange the input pattern to get the longest possible distance
// If our starting position is r, the longest next step is another r which will
// move us the maximum of 6 spaces.
//
// In case there are no r positions left in the pattern, we would want to go to
// violet next. This means we are essentially working backwards through our
// pattern list (my assumption for now).
fn part_two(input: &str) -> String {
    if input.is_empty() {
        panic!("Expected a non empty string");
    }
    let mut waypoint_counts: HashMap<Waypoint, u32> = HashMap::new();
    for char in input.chars() {
        if char.is_whitespace() {
            continue;
        }
        let waypoint = Waypoint::from_char(char);
        let count = waypoint_counts.entry(waypoint).or_insert(0);
        *count += 1;
    }
    debug!("Waypoint counts: {waypoint_counts:.?}");

    let mut current_waypoint = &Waypoint::Red;
    let mut current_pos = 0;
    while !waypoint_counts.is_empty() {
        let mut current_waypoint_pos = current_waypoint.init_position();
        loop {
            let waypoint = &Waypoint::ALL[current_waypoint_pos as usize];
            let Some(count) = waypoint_counts.get(waypoint) else {
                if current_waypoint_pos == 0 {
                    current_waypoint_pos = Waypoint::COUNT - 1;
                } else {
                    current_waypoint_pos -= 1;
                }
                continue;
            };

            debug!("Choosing {waypoint:?} as the next waypoint, will consume {count}");
            
            // For the first waypoint we move the same way as part one
            current_pos = get_index_of_next_waypoint(current_pos, waypoint);

            // For all remaining, we know it will be a movement of 6 for each one
            current_pos += (count - 1) * Waypoint::COUNT;
            waypoint_counts.remove(waypoint);
            current_waypoint = waypoint;
            break;
        }
    }
    current_pos.to_string()
}

fn main() {
    runner::run("day02", part_one, part_two).unwrap_or_else(|err| {
        println!("Error: {err}");
        std::process::exit(1);
    });
}
