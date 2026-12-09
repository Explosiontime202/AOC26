use std::{collections::HashMap, time::Instant};

use nalgebra::{DMatrix, Vector2};
use z3::{Solver, ast::Real};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Loc {
    Exact(Vector2<isize>),
    Off(String, Vector2<isize>),
    Middle(String, String),
}

impl TryFrom<&str> for Loc {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (type_spec, type_data) = value.split_once(" ").ok_or(())?;
        if type_spec == "at" {
            return Ok(Self::Exact(parse_coords(type_data)?));
        }
        if type_spec == "between" {
            let (loc_name_a, loc_name_b) = type_data.split_once(" and ").ok_or(())?;
            return Ok(Self::Middle(loc_name_a.to_owned(), loc_name_b.to_owned()));
        }
        let (coord_str, loc_name) = value.split_once(" from ").ok_or(())?;
        Ok(Self::Off(loc_name.to_owned(), parse_coords(coord_str)?))
    }
}

impl Loc {
    fn try_compute(&self, locs: &HashMap<String, Vector2<isize>>) -> Option<Vector2<isize>> {
        match self {
            Self::Exact(pos) => Some(*pos),
            Self::Off(fr, off) => {
                if let Some(fr_pos) = locs.get(fr) {
                    return Some(fr_pos + off);
                }
                None
            }
            Self::Middle(a, b) => {
                if let Some(a_pos) = locs.get(a)
                    && let Some(b_pos) = locs.get(b)
                {
                    return Some((a_pos + b_pos) / 2);
                }
                None
            }
        }
    }
}

fn parse_coords(coord_str: &str) -> Result<Vector2<isize>, ()> {
    let (x_str, y_str) = coord_str.split_once(",").ok_or(())?;
    let x = x_str.parse().map_err(|_| ())?;
    let y = y_str.parse().map_err(|_| ())?;
    Ok(Vector2::new(x, y))
}

fn parse_input(input: &str) -> Option<HashMap<String, Vec<Loc>>> {
    let mut locs: HashMap<String, Vec<Loc>> = HashMap::new();
    for line in input.lines() {
        let (loc_name, rest) = line.split_once(" is ")?;
        locs.entry(loc_name.to_owned())
            .or_default()
            .push(rest.try_into().ok()?);
    }
    Some(locs)
}

fn find_target(mut input: HashMap<String, Vec<Loc>>, target_str: &str) -> Vector2<isize> {
    let mut positions: HashMap<String, Vector2<isize>> = HashMap::new();

    while !input.is_empty() {
        input.retain(|loc_name, locs| {
            locs.retain(|loc| {
                if let Some(loc_pos) = loc.try_compute(&positions) {
                    positions.insert(loc_name.clone(), loc_pos);
                    return false;
                }
                true
            });
            !locs.is_empty()
        });
        if let Some(target_loc) = positions.get(target_str) {
            return *target_loc;
        }
    }

    positions[target_str]
}

fn find_target_z3(input: &HashMap<String, Vec<Loc>>, target: &str) -> Vector2<isize> {
    let solver = Solver::new();

    for (loc_name, locs) in input {
        let loc_x = Real::new_const(format!("{loc_name}_x"));
        let loc_y = Real::new_const(format!("{loc_name}_y"));
        for loc in locs {
            match loc {
                Loc::Exact(pos) => {
                    solver.assert(&loc_x.eq(Real::from_rational(pos.x as i64, 1)));
                    solver.assert(&loc_y.eq(Real::from_rational(pos.y as i64, 1)));
                }
                Loc::Off(off_name, off) => {
                    let off_pos_x = Real::new_const(format!("{off_name}_x"));
                    let off_pos_y = Real::new_const(format!("{off_name}_y"));
                    solver.assert(&loc_x.eq(off_pos_x + Real::from_rational(off.x as i64, 1)));
                    solver.assert(&loc_y.eq(off_pos_y + Real::from_rational(off.y as i64, 1)));
                }
                Loc::Middle(a_name, b_name) => {
                    let two = Real::from_rational(2, 1);
                    let a_pos_x = Real::new_const(format!("{a_name}_x"));
                    let a_pos_y = Real::new_const(format!("{a_name}_y"));
                    let b_pos_x = Real::new_const(format!("{b_name}_x"));
                    let b_pos_y = Real::new_const(format!("{b_name}_y"));
                    solver.assert((&loc_x * &two).eq(&a_pos_x + &b_pos_x));
                    solver.assert((&loc_y * &two).eq(&a_pos_y + &b_pos_y));
                }
            }
        }
    }

    let target_x = Real::new_const(format!("{target}_x"));
    let target_y = Real::new_const(format!("{target}_y"));
    let mut sol_it = solver.solutions([target_x, target_y], false);
    let sol = sol_it
        .next()
        .map(|[x, y]| Vector2::new(x.as_rational().unwrap().0 as isize, y.as_rational().unwrap().0 as isize))
        .expect("Expected to find a solution");
    assert_eq!(
        sol_it.next(),
        None,
        "Expected to not find a second solution1"
    );
    sol
}

/// CLAUDE WROTE THIS
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Solves the (x and y) systems together with integer Gaussian elimination.
/// All coordinates are scaled by 2 so every midpoint stays an integer.
fn find_target_linalg(input: &HashMap<String, Vec<Loc>>, target: &str) -> Vector2<isize> {
    const SCALE: i128 = 2;

    // Target is the last unknown: once everything else is eliminated, a row
    // that only has the target left means the target is uniquely determined.
    let mut names: Vec<&str> = Vec::new();
    for (name, locs) in input {
        names.push(name);
        for loc in locs {
            match loc {
                Loc::Exact(_) => {}
                Loc::Off(from, _) => names.push(from),
                Loc::Middle(a, b) => names.extend([a.as_str(), b.as_str()]),
            }
        }
    }
    names.sort();
    names.dedup();
    names.retain(|n| *n != target);
    names.push(target);
    let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (*n, i)).collect();

    // One row per instruction: [coefficients of all unknowns | rhs x | rhs y]
    let n = names.len();
    let m: usize = input.values().map(Vec::len).sum();
    let mut a = DMatrix::<i128>::zeros(m, n + 2);
    let mut r = 0;
    for (name, locs) in input {
        let i = idx[name.as_str()];
        for loc in locs {
            a[(r, i)] += 1;
            match loc {
                Loc::Exact(pos) => {
                    a[(r, n)] = SCALE * pos.x as i128;
                    a[(r, n + 1)] = SCALE * pos.y as i128;
                }
                Loc::Off(from, off) => {
                    a[(r, idx[from.as_str()])] -= 1;
                    a[(r, n)] = SCALE * off.x as i128;
                    a[(r, n + 1)] = SCALE * off.y as i128;
                }
                Loc::Middle(p, q) => {
                    a[(r, i)] += 1; // 2 * loc - p - q = 0
                    a[(r, idx[p.as_str()])] -= 1;
                    a[(r, idx[q.as_str()])] -= 1;
                }
            }
            r += 1;
        }
    }

    // Fraction-free row echelon form; rows are divided by their gcd to keep numbers small.
    let mut piv_row = 0;
    for c in 0..n {
        let Some(p) = (piv_row..m).find(|&r| a[(r, c)] != 0) else { continue };
        a.swap_rows(piv_row, p);
        let pc = a[(piv_row, c)];
        for r in piv_row + 1..m {
            let f = a[(r, c)];
            if f == 0 {
                continue;
            }
            let g = gcd(pc, f);
            let (mul_row, mul_piv) = (pc / g, f / g);
            for k in c..n + 2 {
                a[(r, k)] = a[(r, k)] * mul_row - a[(piv_row, k)] * mul_piv;
            }
            let g = (c..n + 2).fold(0, |g, k| gcd(g, a[(r, k)]));
            if g > 1 {
                for k in c..n + 2 {
                    a[(r, k)] /= g;
                }
            }
        }
        piv_row += 1;
    }

    let mut result = None;
    for r in 0..m {
        if (0..n - 1).any(|k| a[(r, k)] != 0) {
            continue;
        }
        let coef = a[(r, n - 1)];
        if coef == 0 {
            assert!(a[(r, n)] == 0 && a[(r, n + 1)] == 0, "Instructions contradict each other");
            continue;
        }
        assert!(result.is_none(), "Expected a single row for the target");
        result = Some(r);
    }
    let r = result.expect("Target is not uniquely determined");
    let coef = a[(r, n - 1)];
    let solve = |rhs: i128| {
        assert!(rhs % (coef * SCALE) == 0, "Target is not integral");
        (rhs / (coef * SCALE)) as isize
    };
    Vector2::new(solve(a[(r, n)]), solve(a[(r, n + 1)]))
}

pub fn solve_day07(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = find_target(input.clone(), "SHOVEL");
    let end_1 = Instant::now();
    println!(
        "Task1:\t\t{:?}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_1_linalg = Instant::now();
    let sol_1_linalg = find_target_linalg(&input, "SHOVEL");
    let end_1_linalg = Instant::now();
    println!(
        "Task1 (linalg):\t{:?}\tTook: {}µs",
        sol_1_linalg,
        (end_1_linalg - start_1_linalg).as_micros()
    );
    let start_1_z3 = Instant::now();
    let sol_task1_z3 = find_target_z3(&input, "SHOVEL");
    let end_1_z3 = Instant::now();
    println!(
        "Task1 (z3):\t{:?}\tTook: {}µs",
        sol_task1_z3,
        (end_1_z3 - start_1_z3).as_micros()
    );
    let start_2_linalg = Instant::now();
    let sol_2_linalg = find_target_linalg(&input, "X");
    let end_2_linalg = Instant::now();
    println!(
        "Task2 (linalg):\t{:?}\tTook: {}µs",
        sol_2_linalg,
        (end_2_linalg - start_2_linalg).as_micros()
    );
    let start_2_z3 = Instant::now();
    let sol_task2_z3 = find_target_z3(&input, "X");
    let end_2_z3 = Instant::now();
    println!(
        "Task2 (z3):\t{:?}\tTook: {}µs",
        sol_task2_z3,
        (end_2_z3 - start_2_z3).as_micros()
    );
    
    // let start_2 = Instant::now();
    // let sol_task2 = find_target(input.clone(), "X");
    // let end_2 = Instant::now();
    // println!(
    //     "Task2:\t{:?}\tTook: {}µs",
    //     sol_task2,
    //     (end_2 - start_2).as_micros()
    // );
}
