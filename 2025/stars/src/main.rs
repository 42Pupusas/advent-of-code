fn main() {
    day_two();
}

fn day_two() {
    let day_two_star_one_file =
        std::fs::read_to_string("./puzzles/d2s1.txt").expect("Could not read file");

    let sanitized_input = day_two::sanitize_input(&day_two_star_one_file);
    let now = std::time::Instant::now();
    
    let total = sanitized_input
        .iter()
        .flat_map(day_two::IdRange::range)
        .map(day_two::ElfId::new)
        .filter_map(|id| match id.is_valid() {
            day_two::ElfIdCheck::Valid => None,
            day_two::ElfIdCheck::Invalid(id) => {
                Some(id)
            }
        })
        .sum::<u64>();
    println!("Total invalid IDs: {total}",);
    println!("Took {:?}", now.elapsed());
}

fn day_one() {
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
