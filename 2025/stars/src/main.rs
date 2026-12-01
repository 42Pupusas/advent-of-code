fn main() {
    // day_one();
    // day_two();
    // day_three();
    // day_four();
    // day_five();
    // day_six();
    // day_seven();
    day_eleven();
}

fn day_eleven() {
    let day_eleven_star_one_file: &mut [u8] = std::fs::read("./puzzles/d11s1.txt")
        .expect("Could not read file")
        .leak();
    let now = std::time::Instant::now();
    let machines = day_eleven::MachineGraph(
        day_eleven_star_one_file
            .as_mut()
            .split(|c| *c == b'\n')
            .filter_map(|line| {
                let mut split = line.split(|c| *c == b':');

                let name = day_eleven::MachineName::new(split.next()?);
                let children = split
                    .next()?
                    .split(|c| *c == b' ')
                    .map(day_eleven::MachineName::new)
                    .collect::<std::collections::HashSet<_>>();
                Some((name, children))
            })
            .collect::<std::collections::HashMap<_, _>>(),
    );
    let mut visited = std::collections::HashSet::<day_eleven::MachineName>::new();
    let mut memo = std::collections::HashMap::<day_eleven::MachineName, usize>::new();
    let total = machines.dfs(
        day_eleven::MachineName::new(b"you"),
        day_eleven::MachineName::new(b"out"),
        &mut visited,
        &mut memo,
    );
    println!("Total paths: {}", total);
    println!("Took {:?}", now.elapsed());

    let part_two_now = std::time::Instant::now();

    let machine_clone = machines.clone();
    let task_one = std::thread::spawn(move || {
        let mut svr_to_fft_visited = std::collections::HashSet::<day_eleven::MachineName>::new();
        let mut memo = std::collections::HashMap::<day_eleven::MachineName, usize>::new();
        machine_clone.dfs(
            day_eleven::MachineName::new(b"fft"),
            day_eleven::MachineName::new(b"dac"),
            &mut svr_to_fft_visited,
            &mut memo,
        )
    });

    let machine_clone = machines.clone();
    let task_two = std::thread::spawn(move || {
        let mut fft_to_dac_visited = std::collections::HashSet::<day_eleven::MachineName>::new();
        let mut memo = std::collections::HashMap::<day_eleven::MachineName, usize>::new();
        machine_clone.dfs(
            day_eleven::MachineName::new(b"svr"),
            day_eleven::MachineName::new(b"fft"),
            &mut fft_to_dac_visited,
            &mut memo,
        )
    });

    let machine_clone = machines.clone();
    let task_three = std::thread::spawn(move || {
        let mut finished = std::collections::HashSet::<day_eleven::MachineName>::new();
        let mut memo = std::collections::HashMap::<day_eleven::MachineName, usize>::new();
        machine_clone.dfs(
            day_eleven::MachineName::new(b"dac"),
            day_eleven::MachineName::new(b"out"),
            &mut finished,
            &mut memo,
        )
    });

    let task_one_results = task_one.join().unwrap();
    let task_two_results = task_two.join().unwrap();
    let task_three_results = task_three.join().unwrap();

    println!(
        "Total paths: {}",
        task_one_results * task_two_results * task_three_results
    );
    println!("Took {:?}", part_two_now.elapsed());
}

fn day_seven() {
    let day_seven_star_one_file =
        std::fs::read_to_string("./puzzles/d7s1.txt").expect("Could not read file");
    let now = std::time::Instant::now();
    let mut grid_index = vec![0; day_seven_star_one_file.lines().next().unwrap().len()];
    let mut splits = 0;

    day_seven_star_one_file.lines().for_each(|line| {
        line.as_bytes()
            .iter()
            .map(|cell| day_seven::TachyonCell::from(*cell))
            .enumerate()
            .for_each(|(pos, cell)| {
                if day_seven::TachyonCell::Beam == cell && grid_index.iter().all(|&cell| cell == 0)
                {
                    grid_index[pos] = 1;
                }
                if day_seven::TachyonCell::Splitter == cell && grid_index[pos] == 1 {
                    if pos == 0 {
                        grid_index[pos] = 0;
                        grid_index[pos + 1] = 1;
                    } else if pos == grid_index.len() - 1 {
                        grid_index[pos] = 0;
                        grid_index[pos - 1] = 1;
                    } else {
                        grid_index[pos] = 0;
                        grid_index[pos - 1] = 1;
                        grid_index[pos + 1] = 1;
                    }
                    splits += 1;
                }
            });
    });

    println!("Total beams: {splits}");
    println!("Took {:?}", now.elapsed());

    let mut timelines = vec![0; day_seven_star_one_file.lines().next().unwrap().len()];
    day_seven_star_one_file.lines().for_each(|line| {
        line.as_bytes()
            .iter()
            .map(|cell| day_seven::TachyonCell::from(*cell))
            .enumerate()
            .for_each(|(pos, cell)| {
                if day_seven::TachyonCell::Beam == cell && timelines.iter().all(|&cell| cell == 0) {
                    timelines[pos] = 1;
                }
                if day_seven::TachyonCell::Splitter == cell {
                    if pos == 0 {
                        timelines[pos + 1] += timelines[pos];
                        timelines[pos] = 0;
                    } else if pos == grid_index.len() - 1 {
                        timelines[pos - 1] += timelines[pos];
                        timelines[pos] = 0;
                    } else {
                        timelines[pos - 1] += timelines[pos];
                        timelines[pos + 1] += timelines[pos];
                        timelines[pos] = 0;
                    }
                }
            });
    });
    println!("Total timelines: {}", timelines.iter().sum::<u64>());
    println!("Took {:?}", now.elapsed());
}

fn day_six() {
    // let now = std::time::Instant::now();
    // let Ok(solution) = std::fs::read_to_string("./puzzles/d6s1.txt")
    //     .map_err(day_six::DaySixError::IoError)
    //     .and_then(|input| day_six::MathHomework::new(input.as_str()))
    //     .as_ref()
    //     .map(day_six::MathHomework::iter)
    //     .map(|iter| iter.map(day_six::MathExpression::eval).sum::<u64>())
    // else {
    //     eprintln!("Could not read input");
    //     return;
    // };

    // println!("Homework sum: {solution}",);
    // println!("Took {:?}", now.elapsed());

    let now = std::time::Instant::now();
    let day_six_input = std::fs::read_to_string("./puzzles/d6s1.txt").expect("Could not read file");
    let mut homework = Vec::<day_six::CephalopodNumber<5>>::new();
    day_six_input
        .lines()
        .enumerate()
        .flat_map(|(line, line_str)| {
            line_str
                .as_bytes()
                .iter()
                .enumerate()
                .map(move |(column, num)| (line, column, *num))
        })
        .for_each(|(line, column, num)| {
            let Some(old_num) = homework.iter_mut().find(|num| num.column == column) else {
                let mut new_num = day_six::CephalopodNumber {
                    column,
                    ..Default::default()
                };
                new_num.bytes[line] = num;
                homework.push(new_num);
                return;
            };
            old_num.bytes[line] = num;
        });

    homework.sort_by_key(|num| num.column);
    homework.reverse();

    let mut solution = 0;
    loop {
        let Some(ops) = homework
            .iter()
            .position(|num| num.bytes.iter().all(|num| *num == b' '))
            .map(|pos| homework.drain(..=pos))
        else {
            let op_kind: day_six::MathOp = homework
                .as_slice()
                .last()
                .and_then(|num| num.bytes.last())
                .and_then(|num| match num {
                    b'+' => Some(day_six::MathOp::Add),
                    b'*' => Some(day_six::MathOp::Mul),
                    _ => None,
                })
                .expect("Failed to parse input");
            match op_kind {
                day_six::MathOp::Add => {
                    solution += homework.into_iter().map(|num| num.digit()).sum::<u64>();
                }
                day_six::MathOp::Mul => {
                    solution += homework.into_iter().map(|num| num.digit()).product::<u64>();
                }
            }

            break;
        };
        assert!(ops.len() == 4, "Too few ops: {ops:?}");

        let op_kind: day_six::MathOp = ops
            .as_slice()
            .iter()
            .filter_map(|num| num.bytes.last())
            .filter_map(|num| match num {
                b'+' => Some(day_six::MathOp::Add),
                b'*' => Some(day_six::MathOp::Mul),
                _ => None,
            })
            .next()
            .expect(format!("Failed to parse input: {ops:?}").as_str());

        match op_kind {
            day_six::MathOp::Add => {
                solution += ops.map(|num| num.digit()).sum::<u64>();
            }
            day_six::MathOp::Mul => {
                solution += ops.map(|num| num.digit()).product::<u64>();
            }
        }
    }
    println!("Solution: {}", solution);
    println!("Took {:?}", now.elapsed());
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
        .filter(|id| {
            matches!(
                day_two::ElfId::new(id.to_string().as_bytes()).is_valid(),
                day_two::ElfIdCheck::Invalid(_)
            )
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
