use std::time::Instant;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl TryFrom<char> for Waypoint {
    type Error=();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(()),
        }
    }
}

impl Waypoint {
    pub fn to_pos(&self) -> i64 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
}

fn parse_input(input_data: &str) -> Option<Vec<Waypoint>> {
    input_data.trim().chars().map(Waypoint::try_from).map(Result::ok).collect()
}

fn calc_distance_traveled(input: &[Waypoint]) -> u64 {
    let mut distance = 0u64;
    let mut pos = 0i64;

    for waypoint in input {
        let target_pos = waypoint.to_pos();
        if target_pos == pos {
            distance += 6;
            continue;
        }
        distance += (target_pos - pos).rem_euclid(6) as u64;
        pos = target_pos;
    }

    distance
}

fn max_program(input: &[Waypoint]) -> u64 {
    let mut counts = [0u64; 6];
    for waypoint in input {
        counts[waypoint.to_pos() as usize] += 1;
    }

    // r -> v -> b -> g -> y -> o

    let mut distance = 0;
    let schedule = [0, 5, 4, 3, 2, 1].into_iter().filter(|pos| counts[*pos] > 0);
    let mut cur_pos = 0;
    for pos in schedule {
        if pos == cur_pos {
            distance += 6;
        } else {
            distance += (pos as i64 - cur_pos as i64).rem_euclid(6) as u64;
        }
        distance += 6 * (counts[pos] - 1);
        cur_pos = pos;
    }

    distance
}

pub fn solve_day02(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = calc_distance_traveled(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = max_program(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
