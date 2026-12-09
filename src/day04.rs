use std::time::Instant;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Red => write!(f, "r"),
            Color::Orange => write!(f, "o"),
            Color::Yellow => write!(f, "y"),
            Color::Green => write!(f, "g"),
            Color::Blue => write!(f, "b"),
            Color::Violet => write!(f, "v"),
            Color::Unknown => write!(f, "?"),
        }
    }
}

#[derive(Clone)]
struct Barcode(Vec<Color>);

impl TryFrom<&str> for Barcode {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let vec = value
            .trim()
            .chars()
            .map(Color::try_from)
            .collect::<Result<Vec<Color>, ()>>()?;
        Ok(Barcode(vec))
    }
}

impl Barcode {
    fn max_repeatable_sequence(len: usize, buf: &[Color; 8]) -> u64 {
        let mut nxt = [0usize; 8];
        for i in 1..len {
            let mut k = nxt[i - 1];
            loop {
                if buf[i] == buf[k] {
                    nxt[i] = k + 1;
                    break;
                }
                if k == 0 {
                    nxt[i] = 0;
                    break;
                }
                k = nxt[k - 1]
            }
        }
        (len - nxt[len - 1]) as u64
    }

    fn min_num_instr(&self, pos: usize, buf: &mut [Color; 8]) -> u64 {
        if pos == self.0.len() {
            return Self::max_repeatable_sequence(pos, buf);
        }
        let c = self.0[pos];
        if c != Color::Unknown {
            buf[pos] = c;
            return self.min_num_instr(pos + 1, buf);
        }

        let mut min_instr = u64::MAX;
        for c in [
            Color::Red,
            Color::Orange,
            Color::Yellow,
            Color::Green,
            Color::Blue,
            Color::Violet,
        ] {
            buf[pos] = c;
            min_instr = min_instr.min(self.min_num_instr(pos + 1, buf));
            if min_instr == 1 {
                break;
            }
        }
        min_instr
    }

    fn min_num_instructions(&self) -> u64 {
        let mut buf = [Color::Unknown; 8];
        let m = self.min_num_instr(0, &mut buf);
        m
    }

    fn min_num_instructions_fast(&self) -> u64 {
        // claudius antrophicus
        let s = &self.0;
        (1..=s.len())
            .find(|&p| {
                (0..p).all(|r| {
                    let mut known = s[r..].iter().step_by(p).filter(|&&c| c != Color::Unknown);
                    known.next().map_or(true, |f| known.all(|c| c == f))
                })
            })
            .unwrap_or(0) as u64
    }
}

impl std::fmt::Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in &self.0 {
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

fn parse_input(input_data: &str) -> Option<Vec<Barcode>> {
    input_data
        .lines()
        .map(Barcode::try_from)
        .map(Result::ok)
        .collect()
}

fn num_instructions(input: &[Barcode]) -> u64 {
    input.iter().map(Barcode::min_num_instructions).sum()
}
fn num_instructions_fast(input: &[Barcode]) -> u64 {
    input.iter().map(Barcode::min_num_instructions_fast).sum()
}

fn num_instructions_combined_fast(input: &[Barcode]) -> u64 {
    let combined: Vec<Color> = input.iter().map(|barcode| &barcode.0).flatten().copied().collect();
    let combined_barcode = Barcode(combined);
    combined_barcode.min_num_instructions_fast()
}

pub fn solve_day04(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1_bad = Instant::now();
    let sol_task1_bad = num_instructions(&input);
    let end_1_bad = Instant::now();
    println!(
        "Task1 (bad):\t{}\tTook: {}µs",
        sol_task1_bad,
        (end_1_bad - start_1_bad).as_micros()
    );
    let start_1 = Instant::now();
    let sol_task1 = num_instructions_fast(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = num_instructions_combined_fast(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
