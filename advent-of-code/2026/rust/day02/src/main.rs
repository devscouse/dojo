
fn part_one(input: &str) -> String {
    unimplemented!();
}
fn part_two(input: &str) -> String {
    unimplemented!();
}

fn main() {
    runner::run("day02", part_one, part_two).unwrap_or_else(|err| {
        println!("Error: {err}");
        std::process::exit(1);
    });
}
