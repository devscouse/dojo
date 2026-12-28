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
// pattern list.
//
// If we take a case of all reds in the pattern. We know the distance travelled
// will be 6n
//
// If there were all reds and one violet then the distance would be 6n - 1 (due
// to the one step back we needed to make).
//
// Therefore the distance travelled is 6n - m, where m is the distance between
// red and the lowest non-red position, in the case of all reds this is 0, in
// the case of red and violet, this is 1, and in the case of reds and oranges,
// it would be 5.

fn part_two(input: &str) -> String {
    if input.is_empty() {
        panic!("Expected a non empty string");
    }
    let n = input.trim().len();
    let mut waypoint_present: [bool; Waypoint::COUNT as usize] = [false; Waypoint::COUNT as usize];

    for char in input.trim().chars() {
        let waypoint = Waypoint::from_char(char);
        waypoint_present[waypoint.init_position() as usize] = true;
    }
    debug!("Waypoints present: {waypoint_present:.?}");
    
    let mut m = 0;
    for (i, present) in waypoint_present.iter().enumerate().skip(1) {
        if *present {
            m = Waypoint::COUNT as usize - i;
            break;
        }
    }
    let distance = (Waypoint::COUNT as usize * n) - m;
    debug!("Distance 6 * {n} - {m} = {distance}");
    distance.to_string()
}

fn main() {
    runner::run("day02", part_one, part_two).unwrap_or_else(|err| {
        println!("Error: {err}");
        std::process::exit(1);
    });
}
