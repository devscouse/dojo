use std::collections::HashMap;

fn part_one(input: &str) -> String {
    let object_ids = input.lines();
    let mut object_counts: HashMap<u32, u32> = HashMap::new();

    for object_id_raw in object_ids {
        let object_id: u32 = object_id_raw
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("Unable to parse: {object_id_raw}"));

        let count = object_counts.entry(object_id).or_insert(0);
        *count += 1;
    }
    let mut counts: Vec<(u32, u32)> = object_counts.into_iter().collect();
    counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));

    let result: u64 = u64::from(counts[0].0) * u64::from(counts[1].0) * u64::from(counts[2].0);
    result.to_string()
}
fn part_two(input: &str) -> String {
    let object_ids = input.lines();
    let mut object_counts: HashMap<u32, u32> = HashMap::new();

    for object_id_raw in object_ids {
        let object_id: u32 = object_id_raw
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("Unable to parse: {object_id_raw}"));

        let count = object_counts.entry(object_id).or_insert(0);
        *count += 1;
    }
    let mut counts: Vec<(u32, u32)> = object_counts.into_iter().collect();
    counts.sort_by_key(|&(_, count)| count);

    let result: u64 = u64::from(counts[0].0) * u64::from(counts[1].0) * u64::from(counts[2].0);
    result.to_string()
}

fn main() {
    runner::run("day01", part_one, part_two).unwrap_or_else(|err| {
        println!("Error: {err}");
        std::process::exit(1);
    });
}
