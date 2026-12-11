use std::{
    fmt::Display,
    ops::{Index, IndexMut},
    time::Instant,
};

use petgraph::unionfind::UnionFind;

const LEFT: usize = 0;
const RIGHT: usize = 1;
const UP: usize = 2;
const DOWN: usize = 3;

fn inv_dir(dir: usize) -> usize {
    match dir {
        LEFT => RIGHT,
        RIGHT => LEFT,
        UP => DOWN,
        DOWN => UP,
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    /// Obstruction
    O,
    /// Damaged
    D,
    /// Vertical
    V,
    /// Horizontal
    H,
    /// Below-Right
    BR,
    /// Below-Left
    BL,
    /// Above-Right
    AR,
    /// Above-Right
    AL,
}

impl Trace {
    fn print_time(&self) -> u64 {
        match self {
            Trace::O => 0,
            Trace::D => 0,
            Trace::V => 2,
            Trace::H => 3,
            Trace::BR => 5,
            Trace::BL => 7,
            Trace::AR => 11,
            Trace::AL => 13,
        }
    }

    fn has_r(&self) -> bool {
        match self {
            Trace::O | Trace::D | Trace::V | Trace::BL | Trace::AL => false,
            Trace::BR | Trace::AR | Trace::H => true,
        }
    }

    fn has_l(&self) -> bool {
        match self {
            Trace::O | Trace::D | Trace::V | Trace::BR | Trace::AR => false,
            Trace::BL | Trace::AL | Trace::H => true,
        }
    }

    fn has_u(&self) -> bool {
        match self {
            Trace::O | Trace::D | Trace::H | Trace::BR | Trace::BL => false,
            Trace::AR | Trace::AL | Trace::V => true,
        }
    }

    fn has_b(&self) -> bool {
        match self {
            Trace::O | Trace::D | Trace::H | Trace::AR | Trace::AL => false,
            Trace::BR | Trace::BL | Trace::V => true,
        }
    }

    fn has_dir(&self, dir: usize) -> bool {
        match dir {
            LEFT => self.has_l(),
            RIGHT => self.has_r(),
            UP => self.has_u(),
            DOWN => self.has_b(),
            _ => unreachable!(),
        }
    }

    fn other_side(&self, side: usize) -> usize {
        match side {
            LEFT => match self {
                Self::H => RIGHT,
                Self::AL => UP,
                Self::BL => DOWN,
                _ => panic!(),
            },
            RIGHT => match self {
                Self::H => LEFT,
                Self::AR => UP,
                Self::BR => DOWN,
                _ => panic!(),
            },
            UP => match self {
                Self::V => DOWN,
                Self::AL => LEFT,
                Self::AR => RIGHT,
                _ => panic!(),
            },
            DOWN => match self {
                Self::V => UP,
                Self::BL => LEFT,
                Self::BR => RIGHT,
                _ => panic!(),
            },
            _ => panic!(),
        }
    }
}

impl TryFrom<char> for Trace {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::O),
            '.' => Ok(Self::D),
            '|' => Ok(Self::V),
            '-' => Ok(Self::H),
            'F' => Ok(Self::BR),
            '7' => Ok(Self::BL),
            'L' => Ok(Self::AR),
            'J' => Ok(Self::AL),
            _ => Err(()),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trace::O => write!(f, "#"),
            Trace::D => write!(f, "."),
            Trace::V => write!(f, "|"),
            Trace::H => write!(f, "-"),
            Trace::BR => write!(f, "F"),
            Trace::BL => write!(f, "7"),
            Trace::AR => write!(f, "L"),
            Trace::AL => write!(f, "J"),
        }
    }
}

#[derive(Clone)]
struct Mainboard {
    traces: Vec<Trace>,
    width: usize,
    height: usize,
}

impl Index<(usize, usize)> for Mainboard {
    type Output = Trace;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let idx = index.0 * self.height + index.1;
        &self.traces[idx]
    }
}

impl IndexMut<(usize, usize)> for Mainboard {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut Self::Output {
        let idx = r * self.height + c;
        &mut self.traces[idx]
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for r in 0..self.height {
            for c in 0..self.width {
                write!(f, "{}", self[(r, c)])?;
            }
            writeln!(f, "")?;
        }
        Ok(())
    }
}

fn parse_input(input: &str) -> Option<Mainboard> {
    let traces: Vec<Vec<Trace>> = input
        .lines()
        .map(|l| {
            l.chars()
                .map(Trace::try_from)
                .map(Result::ok)
                .collect::<Option<Vec<Trace>>>()
        })
        .collect::<Option<Vec<Vec<Trace>>>>()?;
    let width = traces[0].len();
    let height = traces.len();
    let traces = traces.into_iter().flatten().collect();
    Some(Mainboard {
        traces,
        width,
        height,
    })
}

fn neighbours(r: usize, c: usize, height: usize, width: usize) -> [Option<(usize, usize)>; 4] {
    let left_c = c.checked_sub(1);
    let right_c = Some(c + 1).filter(|&c| c < width);
    let up_r = r.checked_sub(1);
    let down_r = Some(r + 1).filter(|&r| r < height);

    let left = left_c.map(|c| (r, c));
    let right = right_c.map(|c| (r, c));
    let up = up_r.map(|r| (r, c));
    let down = down_r.map(|r| (r, c));

    [left, right, up, down]
}

fn deduce_trace(relevant_n: &[bool; 4]) -> Option<Trace> {
    match relevant_n {
        [true, true, false, false] => Some(Trace::H),
        [true, false, true, false] => Some(Trace::AL),
        [true, false, false, true] => Some(Trace::BL),
        [false, true, true, false] => Some(Trace::AR),
        [false, true, false, true] => Some(Trace::BR),
        [false, false, true, true] => Some(Trace::V),
        _ => None,
    }
}

fn deduce_pattern1(n: &[Option<Trace>; 4]) -> Option<Trace> {
    let relevant_n = [
        n[LEFT].filter(|&t| t.has_r()).is_some(),
        n[RIGHT].filter(|&t| t.has_l()).is_some(),
        n[UP].filter(|&t| t.has_b()).is_some(),
        n[DOWN].filter(|&t| t.has_u()).is_some(),
    ];
    deduce_trace(&relevant_n).or_else(|| {
        let relevant_n = [
            relevant_n[LEFT] || n[LEFT] == Some(Trace::D),
            relevant_n[RIGHT] || n[RIGHT] == Some(Trace::D),
            relevant_n[UP] || n[UP] == Some(Trace::D),
            relevant_n[DOWN] || n[DOWN] == Some(Trace::D),
        ];
        deduce_trace(&relevant_n)
    })
}

fn recover_mainboard(mainboard: &mut Mainboard) {
    loop {
        let mut modified = false;

        for r in 0..mainboard.height {
            for c in 0..mainboard.width {
                if mainboard[(r, c)] != Trace::D {
                    continue;
                }
                let n = neighbours(r, c, mainboard.height, mainboard.width)
                    .map(|neighbour| neighbour.map(|(r, c)| mainboard[(r, c)]));
                let deduced_trace = deduce_pattern1(&n);

                if let Some(t) = deduced_trace {
                    mainboard[(r, c)] = t;
                    modified = true;
                    continue;
                }
            }
        }

        if !modified {
            break;
        }
    }
}

fn eval_mainboard(input: &Mainboard) -> u64 {
    let mut cost = 0;
    for r in 0..input.height {
        for c in 0..input.width {
            let base = input[(r, c)].print_time();
            let factor = (1 + r + 1000 * c) as u64;
            cost += factor * base;
        }
    }
    cost
}

fn solve_task1(mut input: Mainboard) -> u64 {
    recover_mainboard(&mut input);
    eval_mainboard(&input)
}

fn coord_to_idx(r: usize, c: usize, height: usize) -> usize {
    r * height + c
}

fn unify(
    uf: &mut UnionFind<usize>,
    num_sets_left: &mut u64,
    mainboard: &mut Mainboard,
    r: usize,
    c: usize,
    options: Option<&mut Vec<Vec<Trace>>>,
) {
    let t = mainboard[(r, c)];
    if t == Trace::O {
        // we do not need to count the obstructed cells
        *num_sets_left -= 1;
        return;
    }
    if t == Trace::D {
        return;
    }
    let idx = coord_to_idx(r, c, mainboard.height);
    let (dir_a, dir_b, (na_r, na_c), (nb_r, nb_c)) = match t {
        Trace::V => (UP, DOWN, (r - 1, c), (r + 1, c)),
        Trace::H => (LEFT, RIGHT, (r, c - 1), (r, c + 1)),
        Trace::BR => (RIGHT, DOWN, (r, c + 1), (r + 1, c)),
        Trace::BL => (LEFT, DOWN, (r, c - 1), (r + 1, c)),
        Trace::AR => (RIGHT, UP, (r, c + 1), (r - 1, c)),
        Trace::AL => (LEFT, UP, (r, c - 1), (r - 1, c)),
        Trace::O | Trace::D => unreachable!(),
    };
    let na = coord_to_idx(na_r, na_c, mainboard.height);
    let nb = coord_to_idx(nb_r, nb_c, mainboard.height);
    let a_equiv = uf.union(idx, na);
    let b_equiv = uf.union(idx, nb);
    *num_sets_left -= (a_equiv as u64) + (b_equiv as u64);
    if let Some(options) = options {
        options[na].retain(|t| t.has_dir(inv_dir(dir_a)));
        options[nb].retain(|t| t.has_dir(inv_dir(dir_b)));
    }
}

fn full_solve(mainboard: &mut Mainboard) {
    let mut uf: UnionFind<usize> = UnionFind::new(mainboard.width * mainboard.height);
    let mut num_sets_left = (mainboard.height * mainboard.width) as u64;

    for r in 0..mainboard.height {
        for c in 0..mainboard.width {
            unify(&mut uf, &mut num_sets_left, mainboard, r, c, None);
        }
    }

    let mut finished = bit_vec::BitVec::from_elem(mainboard.width * mainboard.height, false);
    let mut options: Vec<Vec<Trace>> = mainboard
        .traces
        .iter()
        .enumerate()
        .map(|(i, &t)| match t {
            Trace::D => {
                let n_coords = neighbours(
                    i / mainboard.height,
                    i % mainboard.height,
                    mainboard.height,
                    mainboard.width,
                );
                let mut opt = vec![
                    Trace::H,
                    Trace::V,
                    Trace::AR,
                    Trace::AL,
                    Trace::BR,
                    Trace::BL,
                ];
                if n_coords[LEFT].is_none() {
                    opt.retain(|t| !t.has_l());
                }
                if n_coords[RIGHT].is_none() {
                    opt.retain(|t| !t.has_r());
                }
                if n_coords[UP].is_none() {
                    opt.retain(|t| !t.has_u());
                }
                if n_coords[DOWN].is_none() {
                    opt.retain(|t| !t.has_b());
                }
                opt
            }
            _ => {
                finished.set(i, true);
                vec![t]
            }
        })
        .collect();

    while !finished.all() {
        for r in 0..mainboard.height {
            for c in 0..mainboard.width {
                let idx = coord_to_idx(r, c, mainboard.height);
                if finished[idx] {
                    continue;
                }

                let mut cell_options = std::mem::take(&mut options[idx]);
                assert!(!cell_options.is_empty());
                if cell_options.len() == 1 {
                    mainboard[(r, c)] = cell_options[0];
                    finished.set(idx, true);
                    unify(
                        &mut uf,
                        &mut num_sets_left,
                        mainboard,
                        r,
                        c,
                        Some(&mut options),
                    );
                    options[idx] = cell_options;
                    continue;
                }

                let n_coords = neighbours(r, c, mainboard.height, mainboard.width);
                let n = n_coords.map(|neighbour| {
                    neighbour.map(|(r, c)| &options[coord_to_idx(r, c, mainboard.height)])
                });

                if n[LEFT].is_none_or(|left| !left.iter().any(Trace::has_r)) {
                    cell_options.retain(|t| !t.has_l());
                }
                if n[LEFT].is_some_and(|left| left.iter().all(Trace::has_r)) {
                    cell_options.retain(|t| t.has_l());
                }
                if n[RIGHT].is_none_or(|right| !right.iter().any(Trace::has_l)) {
                    cell_options.retain(|t| !t.has_r());
                }
                if n[RIGHT].is_some_and(|right| right.iter().all(Trace::has_l)) {
                    cell_options.retain(|t| t.has_r());
                }
                if n[UP].is_none_or(|up| !up.iter().any(Trace::has_b)) {
                    cell_options.retain(|t| !t.has_u());
                }
                if n[UP].is_some_and(|up| up.iter().all(Trace::has_b)) {
                    cell_options.retain(|t| t.has_u());
                }
                if n[DOWN].is_none_or(|down| !down.iter().any(Trace::has_u)) {
                    cell_options.retain(|t| !t.has_b());
                }
                if n[DOWN].is_some_and(|down| down.iter().all(Trace::has_u)) {
                    cell_options.retain(|t| t.has_b());
                }

                macro_rules! check_2n {
                    ($t:expr, $a_i:expr, $b_i:expr, $a_f:expr, $b_f:expr $(,)?) => {
                        if cell_options.contains(&$t)
                            && let Some(a) = n[$a_i]
                            && let Some(b) = n[$b_i]
                            && a.iter().all($a_f)
                            && b.iter().all($b_f)
                        {
                            cell_options = vec![$t];
                        }
                    };
                }
                check_2n!(Trace::H, LEFT, RIGHT, Trace::has_r, Trace::has_l);
                check_2n!(Trace::AL, LEFT, UP, Trace::has_r, Trace::has_b);
                check_2n!(Trace::BL, LEFT, DOWN, Trace::has_r, Trace::has_u);
                check_2n!(Trace::AR, RIGHT, UP, Trace::has_l, Trace::has_b);
                check_2n!(Trace::BR, RIGHT, DOWN, Trace::has_l, Trace::has_u);
                check_2n!(Trace::V, UP, DOWN, Trace::has_b, Trace::has_u);

                let mut check_all_options = |dir: usize| {
                    let opp_dir = inv_dir(dir);
                    if cell_options.len() > 1
                        && let Some(neighbour) = n[dir]
                        && neighbour.len() > 1
                        && cell_options.iter().any(|t| t.has_dir(dir))
                        && neighbour.iter().any(|t| t.has_dir(opp_dir))
                    {
                        let (n_r, n_c) = n_coords[dir].unwrap();
                        let n_n_coords = neighbours(n_r, n_c, mainboard.height, mainboard.width);
                        cell_options.retain(|opt| {
                            if !opt.has_dir(dir) {
                                return true;
                            }
                            let (other_r, other_c) = n_coords[opt.other_side(dir)].unwrap();
                            let other_idx = coord_to_idx(other_r, other_c, mainboard.height);
                            let res =
                                !neighbour
                                    .iter()
                                    .filter(|t| t.has_dir(opp_dir))
                                    .all(|opt_n| {
                                        let (r_r, r_c) =
                                            n_n_coords[opt_n.other_side(opp_dir)].unwrap();
                                        num_sets_left > 1
                                            && uf.equiv(
                                                other_idx,
                                                coord_to_idx(r_r, r_c, mainboard.height),
                                            )
                                    });
                            res
                        });
                    }
                };
                check_all_options(RIGHT);
                check_all_options(LEFT);
                check_all_options(UP);
                check_all_options(DOWN);

                if cell_options.len() == 1 {
                    mainboard[(r, c)] = cell_options[0];
                    finished.set(idx, true);
                    unify(
                        &mut uf,
                        &mut num_sets_left,
                        mainboard,
                        r,
                        c,
                        Some(&mut options),
                    );
                    options[idx] = cell_options;
                    continue;
                }

                options[idx] = cell_options;
            }
        }
    }
}

fn full_solve_with_precomp(mainboard: &mut Mainboard) {
    recover_mainboard(mainboard);
    full_solve(mainboard);
}

fn solve_task2<F: Fn(&mut Mainboard)>(mut mainboard: Mainboard, full_solver: F) -> u64 {
    full_solver(&mut mainboard);
    eval_mainboard(&mainboard)
}

pub fn solve_day09(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = solve_task1(input.clone());
    let end_1 = Instant::now();
    println!(
        "Task1:\t\t\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = solve_task2(input.clone(), full_solve);
    let end_2 = Instant::now();
    println!(
        "Task2:\t\t\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
    let start_2_precomp = Instant::now();
    let sol_task2_precomp = solve_task2(input.clone(), full_solve_with_precomp);
    let end_2_precomp = Instant::now();
    println!(
        "Task2 (precomp):\t{}\tTook: {}µs",
        sol_task2_precomp,
        (end_2_precomp - start_2_precomp).as_micros()
    );
}
