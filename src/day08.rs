use std::time::Instant;

struct Parameters<'a> {
    seed: &'a str,
    pw_start: usize,
    pw_len: usize,
}

fn parse_input<'a>(input: &'a str) -> Option<Parameters<'a>> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.len() != 3 {
        return None;
    }
    let Some((_, seed)) = lines[0].split_once("Seed: ") else {
        return None;
    };
    let Some((_, pw_start_str)) = lines[1].split_once("Password start: ") else {
        return None;
    };
    let Some((_, pw_len_str)) = lines[2].split_once("Password length: ") else {
        return None;
    };
    let pw_start = pw_start_str.parse().ok()?;
    let pw_len = pw_len_str.parse().ok()?;
    Some(Parameters {
        seed,
        pw_start,
        pw_len,
    })
}

fn find_pw_simple(parameters: &Parameters) -> String {
    let mut buf = parameters.seed.to_owned();
    let password_end = parameters.pw_start - 1 + parameters.pw_len;

    let mut step = 0;
    while buf.len() < password_end {
        for k in (step..(step * 2) + 1).rev() {
            buf.extend_from_within(k..=k);
        }
        step += 1;
    }
    buf[parameters.pw_start - 1..][..parameters.pw_len].to_owned()
}

fn find_char<'a>(buf_storage: &'a Vec<(usize, usize, String)>, pos: usize) -> Option<&'a str> {
    // println!("\t\t\tpos = {pos}, buf_storage = {buf_storage:?}");
    let idx = buf_storage.partition_point(|&(start, _, _)| start <= pos);
    // println!("\t\t\tidx = {idx}");
    let (start, end, v) = buf_storage.get(idx.checked_sub(1)?)?;
    // println!("\t\t\tstart = {start}, end = {end}");
    if pos >= *end {
        return None;
    }
    let off = pos - *start;
    Some(&v[off..=off])
}

fn find_pw_smart(parameters: &Parameters) -> String {
    // sequence len is: 5 + N * (N + 1) / 2
    // so to find step which produces pw_start using quadratic formula
    let seed_len = parameters.seed.len();
    let pw_end = parameters.pw_start - 1 + parameters.pw_len;
    let mut required_ranges = vec![(parameters.pw_start - seed_len - 1, pw_end - seed_len)];
    let mut required_steps = Vec::new();
    loop {
        let (start, stop) = *required_ranges.last().unwrap();
        // println!("(start, stop) = {start}, {stop}");
        let start_step = ((1 + 4 * start * 2).isqrt() - 1) / 2;
        let stop_step = ((1 + 4 * stop * 2).isqrt() - 1) / 2;
        required_steps.push((start_step, stop_step));
        let mut stop_step_gen = stop_step * 2 + 1;
        if stop_step_gen < seed_len {
            break;
        }
        stop_step_gen -= seed_len;
        // println!("(start_step, stop_step) = {start_step}, {stop_step}");
        let start_gen = if start_step < seed_len {
            0
        } else {
            start_step - seed_len
        };
        required_ranges.push((start_gen, stop_step_gen));
    }

    // println!("{:?}", required_ranges);
    // println!("{:?}", required_steps);

    let mut buf_storage = vec![(0usize, seed_len, parameters.seed.to_owned())];
    for (stage_idx, (step_start, step_stop)) in required_steps.iter().enumerate().rev() {
        let (required_start, required_stop) = required_ranges[stage_idx];
        for step in *step_start..=*step_stop {
            // println!("step = {step}");
            let mut new_buf = String::new();
            let buf_start = step * (step + 1) / 2;
            let buf_end = (step + 1) * (step + 2) / 2;
            let omitted_end = buf_end.saturating_sub(required_stop);
            let omitted_start = required_start.saturating_sub(buf_start);
            // println!("\t{buf_start}, {buf_end}, {required_start}, {required_stop}, {omitted_start}, {omitted_end}");
            let it_start = step + omitted_end;
            let it_end = step * 2 - omitted_start;
            // println!("\t{it_start}, {it_end}");
            let mut trunc_start = 0;
            let mut have_produced = false;
            for (i, k) in (it_start..=it_end).rev().enumerate() {
                // println!("\t\tk = {k}");
                if find_char(&buf_storage, seed_len + buf_start.max(required_start) + i).is_some() {
                    // println!("\t\tSkipping");
                    trunc_start += 1;
                    assert!(!have_produced);
                    continue;
                }
                have_produced = true;
                new_buf.push_str(find_char(&buf_storage, k).unwrap());
            }
            let lower = seed_len + buf_start.max(required_start) + trunc_start;
            let upper = seed_len + buf_end.min(required_stop);
            if lower == upper {
                continue;
            }
            buf_storage.push((lower, upper, new_buf));
        }
    }
    // println!("Finished buf storage");
    // // println!("{buf_storage:?}");
    (parameters.pw_start - 1..parameters.pw_start + parameters.pw_len - 1)
        .into_iter()
        .map(|k| find_char(&buf_storage, k).expect(&format!("{k}")))
        .collect()
}

fn char_at_super_smart(seed: &[u8], mut p: usize) -> u8 {
    while p >= seed.len() {
        let q = p - seed.len();
        let n = ((8 * q + 1).isqrt() - 1) / 2;
        p = 2 * n - (q - n * (n + 1) / 2);
    }
    seed[p]
}

fn find_pw_super_smart(par: &Parameters) -> String {
    let s = par.seed.as_bytes();
    (par.pw_start - 1..par.pw_start - 1 + par.pw_len)
        .map(|p| char_at_super_smart(s, p) as char)
        .collect()
}

pub fn solve_day08(input_data: String) {
    let mut input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1_bad = Instant::now();
    let sol_task1_bad = find_pw_simple(&input);
    let end_1_bad = Instant::now();
    println!(
        "Task1 (bad):\t{}\tTook: {}µs",
        sol_task1_bad,
        (end_1_bad - start_1_bad).as_micros()
    );
    let start_1 = Instant::now();
    let sol_task1 = find_pw_smart(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_1_ai = Instant::now();
    let sol_task1_ai = find_pw_super_smart(&input);
    let end_1_ai = Instant::now();
    println!(
        "Task1 (AI):\t{}\tTook: {}µs",
        sol_task1_ai,
        (end_1_ai - start_1_ai).as_micros()
    );
    input.pw_start += 100000000000000;
    let start_2 = Instant::now();
    let sol_task2 = find_pw_smart(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
    let start_2_ai = Instant::now();
    let sol_task2_ai = find_pw_super_smart(&input);
    let end_2_ai = Instant::now();
    println!(
        "Task2 (AI):\t{}\tTook: {}µs",
        sol_task2_ai,
        (end_2_ai - start_2_ai).as_micros()
    );
}
