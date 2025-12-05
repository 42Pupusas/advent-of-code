fn main() {
    // day_one();
    // day_two();
    // day_three();
    // day_four();
    day_five();
}

fn day_five() {
    let day_five_star_one_file =
        std::fs::read_to_string("./puzzles/d5s1.txt").expect("Could not read file");
    let now = std::time::Instant::now();

    let ranges = day_five_star_one_file
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|d| day_five::IdRange::parse(d).ok())
        .collect::<Vec<_>>();

    let ids = day_five_star_one_file
        .lines()
        .map(str::trim)
        .filter_map(|line| line.parse::<u64>().ok())
        .map(|id| day_five::Ingredient {
            id,
            state: if ranges
                .iter()
                .any(|range: &day_five::IdRange| range.start <= id && id <= range.end)
            {
                day_five::IngredientState::Fresh
            } else {
                day_five::IngredientState::Spoiled
            },
        })
        .collect::<Vec<_>>();

    println!(
        "Total valid IDs: {}",
        ids.iter()
            .filter(|id| id.state == day_five::IngredientState::Fresh)
            .count()
    );
    println!(
        "Total invalid IDs: {}",
        ids.iter()
            .filter(|id| id.state == day_five::IngredientState::Spoiled)
            .count()
    );

    println!("Took {:?}", now.elapsed());

    let now = std::time::Instant::now();
    let mut ranges = day_five_star_one_file
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|d| day_five::IdRange::parse(d).ok())
        .collect::<Vec<_>>();

    let mut new_ranges = Vec::new();
    ranges.sort_by_key(|range| range.start);

    for range in &ranges {
        if let Some(to_merge) = new_ranges.last_mut()
            && let Ok(merged) = range.merge(to_merge)
        {
            *to_merge = merged;
        } else {
            new_ranges.push(*range);
        }
    }
    println!(
        "Total IDs: {}",
        new_ranges
            .iter()
            .map(|range| range.end - range.start + 1)
            .sum::<u64>()
    );
    println!("Took {:?}", now.elapsed());
}

fn day_four() {
    let day_four_star_one_file =
        std::fs::read_to_string("./puzzles/d4s1.txt").expect("Could not read file");
    let now = std::time::Instant::now();
    let mut grid = day_four::PaperGrid::parse(&day_four_star_one_file);
    //grid.print();
    grid.mark();
    // grid.print();
    println!(
        "Total rolls of paper: {}",
        grid.count(day_four::GridDescription::RollOfPaper(true))
    );
    println!("Took {:?}", now.elapsed());

    let new_elapsed = std::time::Instant::now();
    let mut grid = day_four::PaperGrid::parse(&day_four_star_one_file);
    //grid.print();

    let mut total_moved = 0;
    loop {
        let moved = grid.move_rolls();
        grid.print();
        if moved == 0 {
            break;
        }
        total_moved += moved;
    }
    println!("Moved {total_moved} rolls of paper");
    println!("Took {:?}", new_elapsed.elapsed());
}

fn day_three() {
    let day_three_star_one_file =
        std::fs::read_to_string("./puzzles/d3s1.txt").expect("Could not read file");
    let now = std::time::Instant::now();
    let banks = day_three_star_one_file
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.parse::<day_three::JoltBank>().ok())
        .map(|bank| bank.battery_jolts(2))
        .sum::<u64>();
    println!("Total battery jolts: {banks}");
    println!("Took {:?}", now.elapsed());

    let emergency_banks = day_three_star_one_file
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.parse::<day_three::JoltBank>().ok())
        .map(|bank| bank.battery_jolts(12))
        .sum::<u64>();

    println!("Total emergency jolts: {emergency_banks}");
    println!("Took {:?}", now.elapsed());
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
            day_two::ElfIdCheck::Invalid(id) => Some(id),
        })
        .sum::<u64>();
    println!("Total invalid IDs: {total}",);
    println!("Took {:?}", now.elapsed());
}

fn day_one() {
    let day_one_star_one_file =
        std::fs::read_to_string("./puzzles/d1s1.txt").expect("Could not read file");

    let mut lock = day_one::DialLock::default();
    let first_now = std::time::Instant::now();
    let clicks = lock
        .read_sequence(&day_one_star_one_file)
        .expect("Could not read sequence");
    println!("Sequence had {} clicks from {} lines ", clicks.0, clicks.1);
    println!("Took {:?}", first_now.elapsed());
    let second_now = std::time::Instant::now();
    let real_clicks = day_one::DialLock::default()
        .read_sequence_with_clicks(&day_one_star_one_file)
        .expect("Could not read sequence");
    println!(
        "Sequence had {} clicks from {} lines ",
        real_clicks.0, real_clicks.1
    );
    println!("Took {:?}", second_now.elapsed());
}
