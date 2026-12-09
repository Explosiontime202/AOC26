use std::{collections::{HashMap, HashSet, VecDeque}, time::Instant};

use nalgebra::{Matrix2, Vector2};

struct Connection {
    a: usize,
    b: usize
}

impl Connection {
    fn new(a: usize, b: usize) -> Self {
        let min = a.min(b);
        let max = a.max(b);
        Connection{a: min, b: max}
    }
}

fn parse_input(input: &str) -> Option<Vec<Connection>> {
    let mut conns = Vec::new();
    for l in input.lines() {
        let Some((fr_str, to_str)) = l.split_once("-") else { return None };
        let fr: usize = fr_str.parse().ok()?;
        for to_part_str in to_str.split(",") {
            let to: usize = to_part_str.parse().ok()?;
            conns.push(Connection::new(fr, to));
        }
    }
    Some(conns)
}

fn build_connections(input: &[Connection]) -> HashMap<usize, HashSet<usize>> {
    let mut adj_matrix: HashMap<usize, HashSet<usize>> = HashMap::new();
    for conn in input {
        adj_matrix.entry(conn.a).or_default().insert(conn.b);
        adj_matrix.entry(conn.b).or_default().insert(conn.a);
    }
    adj_matrix
}

fn middle_id(input: &[Connection]) -> usize {
    let adj = build_connections(input);

    let mut line = Vec::new();

    let mut corner = adj.iter().filter(|(_, to)| to.len() == 2).map(|(fr, _)| *fr).next().unwrap();
    let mut exclude = HashSet::new();
    
    loop {
        line.push(corner);
        let neigh = &adj[&corner];
        let next = neigh.difference(&exclude).copied().collect::<Vec<_>>();
        if next.is_empty() {
            break;
        }
        assert_eq!(next.len(), 2);
        let mut next_corner_it = adj[&next[0]].intersection(&adj[&next[1]]).filter(|n| **n != corner);
        let next_corner = *next_corner_it.next().expect("could not find new corner");
        assert!(next_corner_it.next().is_none());
        corner = next_corner;
        exclude.clear();
        exclude.extend(next);
    }

    line[line.len() / 2]
}

fn do_bfs(adj: &HashMap<usize, HashSet<usize>>, dist: &mut [Option<usize>], start: usize) {
    dist[start] = Some(0);
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(id) = queue.pop_front() {
        let d  = dist[id].unwrap() + 1;
        for n in &adj[&id] {
            if dist[*n].is_none() {
                dist[*n] = Some(d);
                queue.push_back(*n);
            }
        }
    }
}

fn build_grid(adj: &HashMap<usize, HashSet<usize>>) -> Vec<Vector2<isize>> {
    let max_id = *adj.keys().max().expect("Could not find max id");
    let grid_size = adj.len().isqrt();
    let edge_dist = grid_size - 1;
    
    let mut corner_it = adj.iter().filter(|(_, to)| to.len() == 2).map(|(id, _)| *id);
    let corner_tl = corner_it.next().unwrap();
    let mut bfs_dist_tl = vec![None::<usize>; max_id + 1];
    do_bfs(adj, &mut bfs_dist_tl, corner_tl);

    let corner_tr = corner_it.filter(|c| bfs_dist_tl[*c].unwrap() == edge_dist).next().unwrap();
    let mut bfs_dist_tr = vec![None::<usize>; max_id + 1];
    do_bfs(adj, &mut bfs_dist_tr, corner_tr);

    let mut grid = vec![Vector2::default(); max_id + 1];
    for id in 1..=max_id {
        if bfs_dist_tl[id].is_none() {
            continue;
        }
        let d_tl = bfs_dist_tl[id].unwrap();
        let d_tr =  bfs_dist_tr[id].unwrap();
        let x = (d_tl + d_tr - edge_dist) / 2;
        let y = ((d_tl + edge_dist) - d_tr) / 2;
        grid[id] = Vector2::new(x as isize, y as isize);
    }

    grid
}

/// CLAUDE
/// Computes A * B^-1 exactly. Returns None if B is singular
/// or the result isn't an integer matrix.
fn mul_inverse(a: &Matrix2<isize>, b: &Matrix2<isize>) -> Option<Matrix2<isize>> {
    let (p, q, r, s) = (b[(0, 0)], b[(0, 1)], b[(1, 0)], b[(1, 1)]);
    let det = p * s - q * r;
    if det == 0 {
        return None;
    }
    // adj(B) for [[p, q], [r, s]] is [[s, -q], [-r, p]]
    let adj = Matrix2::new(s, -q,
                           -r,  p);   // Matrix2::new takes row-major order
    let num = a * adj;
    if num.iter().any(|&x| x % det != 0) {
        return None;                  // result isn't integral
    }
    Some(num / det)
}

fn find_location_of_id(input: &[Connection]) -> Vector2<isize> {
    let id1 = 1usize;
    let id2 = 2;
    let id3 = 3;
    // let coords1 = Vector2::new(11isize, 20);
    // let coords2 = Vector2::new(10, 22);
    // let coords3 = Vector2::new(12, 20);
    // let id_target = 7;
    
    let coords1 = Vector2::new(47isize, 30);
    let coords2 = Vector2::new(29, 59);
    let coords3 = Vector2::new(56, 35);
    let id_target = 2026;

    
    let adj = build_connections(input);
    let grid = build_grid(&adj);

    let vec_12 = coords2 - coords1;
    let vec_13 = coords3 - coords1;

    let vec_mat = Matrix2::from_columns(&[vec_12, vec_13]);

    let grid_vec_12 = grid[id2] - grid[id1];
    let grid_vec_13 = grid[id3] - grid[id1];
    let grid_mat = Matrix2::from_columns(&[grid_vec_12, grid_vec_13]);

    let rot_matrix = mul_inverse(&vec_mat, &grid_mat).unwrap();

    let gird_vec_1_target = grid[id_target] - grid[id1];

    coords1 + rot_matrix * gird_vec_1_target
}

pub fn solve_day06(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = middle_id(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = find_location_of_id(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t{:?}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
