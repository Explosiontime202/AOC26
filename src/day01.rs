use std::time::Instant;

pub fn parse_input(input_data: &str) -> Option<Vec<usize>> {
    input_data
        .lines()
        .map(|line| line.trim().parse::<usize>().ok())
        .collect()
}

pub fn find_max_ids<const COUNT_INIT: u16, CmpOp: Fn(u16, u16) -> bool>(ids: &[usize], cmp_op: &CmpOp) -> usize {
    let mut counts = [0u16; 1000];
    for id in ids {
        counts[*id] += 1;
    }

    let mut top1 = usize::MAX;
    let mut top2 = usize::MAX;
    let mut top3 = usize::MAX;
    let mut top1_count = COUNT_INIT;
    let mut top2_count = COUNT_INIT;
    let mut top3_count = COUNT_INIT;

    for (id, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        if cmp_op(*count, top1_count) {
            top3 = top2;
            top3_count = top2_count;
            top2 = top1;
            top2_count = top1_count;
            top1 = id;
            top1_count = *count;
            continue;
        }
        if cmp_op(*count, top2_count) {
            top3 = top2;
            top3_count = top2_count;
            top2 = id;
            top2_count = *count;
            continue;
        }
        if cmp_op(*count, top3_count) {
            top3 = id;
            top3_count = *count;
        }
    }

    top1 * top2 * top3
}

pub fn find_max_ids_bad(ids: &[usize]) -> usize {
    let mut counts = (0usize..1000).map(|id| (id, 0u16)).collect::<Vec<_>>();
    for id in ids {
        counts[*id].1 += 1;
    }
    counts.sort_unstable_by_key(|(_, count)| -(*count as i32));
    counts[0].0 * counts[1].0 * counts[2].0
}

pub fn solve_day01(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = find_max_ids::<{u16::MIN}, _>(&input, &|a, b| a > b);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_1_bad = Instant::now();
    let sol_task1_bad = find_max_ids_bad(&input);
    let end_1_bad = Instant::now();
    println!(
        "Task1 (bad):\t{}\tTook: {}µs",
        sol_task1_bad,
        (end_1_bad - start_1_bad).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = find_max_ids::<{u16::MAX}, _>(&input, &|a, b| a < b);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
