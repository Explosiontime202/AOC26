use std::{collections::HashSet, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Change(u64, u64),
    ToOct,
    Bksp,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        let res = match self {
            Self::Append(digit) => value * 10 + *digit,
            Self::Mul(rhs) => value * rhs,
            Self::Div(rhs) => value / *rhs,
            Self::Change(fr, to) => {
                if value == 0 && *fr == 0 {
                    return *to;
                }
                let mut remainder = value;
                let mut new_value = 0;
                let mut factor = 1;
                loop {
                    if remainder == 0 {
                        break new_value;
                    }
                    if remainder % 10 == *fr {
                        new_value += factor * *to;
                    } else {
                        new_value += factor * (remainder % 10);
                    }
                    remainder /= 10;
                    factor *= 10;
                }
            }
            Self::ToOct => format!("{value:o}").parse().unwrap(),
            Self::Bksp => value / 10,
        };
        if res >= 10000 {
            return value;
        }
        res
    }
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if !value.starts_with("[") || !value.ends_with("]") {
            return Err(());
        }
        let spec = &value[1..value.len() - 1];
        if spec == "oct" {
            return Ok(Button::ToOct);
        }
        if spec == "bksp" {
            return Ok(Button::Bksp);
        }
        if spec.starts_with("*") {
            return Ok(Self::Mul(spec[1..].parse().map_err(|_| ())?));
        }
        if spec.starts_with("/") {
            return Ok(Self::Div(spec[1..].parse().map_err(|_| ())?));
        }
        if spec.chars().all(|c| c.is_ascii_digit()) {
            return Ok(Self::Append(spec.parse().map_err(|_| ())?));
        }
        if let Some((fr, to)) = spec.split_once("->") {
            let fr_int = fr.parse().map_err(|_| ())?;
            let to_int = to.parse().map_err(|_| ())?;
            return Ok(Self::Change(fr_int, to_int));
        }
        Err(())
    }
}

fn parse_input(input: &str) -> Option<Vec<Button>> {
    input
        .trim()
        .split_ascii_whitespace()
        .map(Button::try_from)
        .map(Result::ok)
        .collect()
}

fn sum_num_reachable_with_three_button_presses(input: &[Button]) -> u64 {
    let mut values = HashSet::new();
    values.insert(0);

    for _ in 0..3 {
        let mut new_values = HashSet::new();
        for b in input {
            new_values.extend(values.iter().map(|val| b.apply(*val)));
        }
        values = new_values;
    }

    values.into_iter().sum()
}

fn sum_num_reachable(input: &[Button]) -> u64 {
    let mut values = HashSet::new();
    let mut cur = HashSet::new();
    cur.insert(0);

    loop {
        if cur.is_empty() {
            break;
        }
        let mut new_values = HashSet::new();
        for b in input {
            new_values.extend(cur.iter().map(|val| b.apply(*val)));
        }
        cur.clear();
        for v in new_values {
            if values.insert(v) {
                cur.insert(v);
            }
        }
    }

    values.into_iter().sum()
}

pub fn solve_day05(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = sum_num_reachable_with_three_button_presses(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = sum_num_reachable(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
