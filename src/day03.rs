use bit_vec::BitVec;
use nalgebra::{Matrix2, Vector2};
use std::time::Instant;

fn parse_input(input_data: &str) -> Option<Vec<BitVec>> {
    input_data
        .trim()
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    '#' => Some(true),
                    '.' => Some(false),
                    _ => None,
                })
                .collect::<Option<BitVec>>()
        })
        .collect()
}

fn num_squares(input: &[BitVec]) -> usize {
    let mut num_square = 0;

    let height = input.len();
    let width = input[0].len();

    for r in 0..height {
        for c in 0..width {
            if !input[r][c] {
                continue;
            }
            for off in 1..(width - c) {
                // the other parts of the coordinates
                let distant_c = c + off;
                let distant_r = r + off;
                if distant_r >= height {
                    continue;
                }
                if input[r][distant_c] && input[distant_r][c] && input[distant_r][distant_c] {
                    num_square += 1;
                }
            }
        }
    }

    num_square
}

#[inline(always)]
fn is_outofbounds(m: &Vector2<isize>, width: isize, height: isize) -> bool {
    m.x < 0 || m.x >= height || m.y < 0 || m.y >= width
}

fn num_squares_rotated(input: &[BitVec]) -> usize {
    let mut num_square = 0;

    let height = input.len() as isize;
    let width = input[0].len() as isize;
    let deg90_rot = Matrix2::new(0, 1, -1, 0);

    for r in 0..height {
        for c in 0..width {
            if !input[r as usize][c as usize] {
                continue;
            }
            let start = Vector2::new(r, c);
            for off_r in 0..(height - r) {
                for off_c in 0..(width - c) {
                    if off_r == 0 && off_c == 0 {
                        continue;
                    }
                    let off = Vector2::new(off_r, off_c);
                    let off_flipped = deg90_rot * off;
                    let node_a = start + off_flipped;
                    let node_b = start + off;
                    let node_c = start + off + off_flipped;
                    if is_outofbounds(&node_a, width, height)
                        || is_outofbounds(&node_b, width, height)
                        || is_outofbounds(&node_c, width, height)
                    {
                        continue;
                    }
                    if node_a.x == start.x && node_a.y < start.y {
                        continue;
                    }
                    if input[node_a.x as usize][node_a.y as usize]
                        && input[node_b.x as usize][node_b.y as usize]
                        && input[node_c.x as usize][node_c.y as usize]
                    {
                        num_square += 1;
                    }
                }
            }
        }
    }

    num_square
}

pub fn solve_day03(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = num_squares(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = num_squares_rotated(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
