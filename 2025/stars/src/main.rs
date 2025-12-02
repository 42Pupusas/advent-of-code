fn main() {
    let day_one_star_one_file =
        std::fs::read_to_string("./puzzles/d1s1.txt").expect("Could not read file");

    let mut lock = day_one::DialLock::default();
    let clicks = lock
        .read_sequence(&day_one_star_one_file)
        .expect("Could not read sequence");
    println!("Sequence had {} clicks from {} lines ", clicks.0, clicks.1);
    let real_clicks = lock
        .read_sequence_with_clicks(&day_one_star_one_file)
        .expect("Could not read sequence");
    println!(
        "Sequence had {} clicks from {} lines ",
        real_clicks.0, real_clicks.1
    );
}
