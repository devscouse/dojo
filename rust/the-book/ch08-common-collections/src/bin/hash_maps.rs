#![allow(dead_code)]
#![allow(unused_variables)]

// HashMap<K, V> stores a mapping between keys and values using a hashing
// function, which determines how the keys and values are placed in memory.

use std::collections::HashMap;

fn main() {
    // Creating a new hash map
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert("Blue".to_string(), 10);
    scores.insert("Yellow".to_string(), 50);

    // Accessing values
    let score = scores.get("Blue").copied().unwrap_or(0);

    // Iterating over hash maps
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Managing Ownership
    // For types that implement the Copy trait like i32, they will be copied into
    // the hash map, for other types they will be moved into the hash map with
    // the hash map becoming the new owner.

    // Adding only if not present
    scores.entry("Red".to_string()).or_insert(100);

    // Updating a value based on the old value
    let mut counts: HashMap<&str, u32> = HashMap::new();
    let text = "hello world wonderful world";
    for word in text.split_whitespace() {
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }
    for (key, value) in &counts {
        println!("{key}: {value}");
    }

    // Hashing Functions
    // By default a hashing function called SipHash is used that provides
    // resistance to DoS attacks. It is not the fastest available.
}
