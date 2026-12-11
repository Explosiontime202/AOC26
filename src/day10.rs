use std::time::Instant;

use bit_vec::BitVec;
use pathfinding::directed::bfs;

#[derive(Debug)]
struct Region {
    map: BitVec,
    starts: Vec<usize>,
    ends: Vec<usize>,
    width: usize,
}

fn parse_input(input_data: &str) -> Option<Vec<Region>> {
    input_data
        .split("\n\n")
        .into_iter()
        .map(|region_str| {
            let (first_line, _) = region_str.split_once("\n")?;
            let width = first_line.len();
            let mut starts = Vec::new();
            let mut ends = Vec::new();
            let map = region_str
                .chars()
                .filter(|c| !c.is_ascii_whitespace())
                .enumerate()
                .map(|(i, c)| match c {
                    '#' => Some(false),
                    '.' => Some(true),
                    '@' => {
                        starts.push(i);
                        Some(true)
                    }
                    'S' => {
                        ends.push(i);
                        Some(true)
                    }
                    _ => None,
                })
                .collect::<Option<BitVec>>()?;

            Some(Region {
                map,
                starts,
                ends,
                width,
            })
        })
        .collect()
}

fn min_instr_to_shelter(regions: &Vec<Region>) -> u64 {
    regions
        .iter()
        .map(|region| {
            region
                .starts
                .iter()
                .map(|start| {
                    let path = bfs::bfs(
                        start,
                        |n| {
                            [(n - 1), (n + 1), (n - region.width), (n + region.width)]
                                .into_iter()
                                .filter(|n| region.map[*n])
                        },
                        |n| region.ends.contains(n),
                    )
                    .unwrap();
                    path.len() as u64 - 1
                })
                .sum::<u64>()
        })
        .product()
}

fn min_instr_to_shelter_broadcast(regions: &Vec<Region>) -> u64 {
    regions
        .iter()
        .map(|region| {
            let paths = bfs::bfs(
                &region.starts,
                |nodes| {
                    [
                        nodes
                            .iter()
                            .map(|n| if region.map[n - 1] { n - 1 } else { *n })
                            .collect::<Vec<_>>(),
                        nodes
                            .iter()
                            .map(|n| if region.map[n + 1] { n + 1 } else { *n })
                            .collect(),
                        nodes
                            .iter()
                            .map(|n| {
                                if region.map[n - region.width] {
                                    n - region.width
                                } else {
                                    *n
                                }
                            })
                            .collect(),
                        nodes
                            .iter()
                            .map(|n| {
                                if region.map[n + region.width] {
                                    n + region.width
                                } else {
                                    *n
                                }
                            })
                            .collect(),
                    ]
                },
                |nodes| &region.ends == nodes,
            )
            .unwrap();
            paths.len() as u64 - 1
        })
        .product()
}

pub fn solve_day10(input_data: String) {
    let input = match parse_input(&input_data) {
        Some(input) => input,
        None => {
            eprintln!("Could not parse input!");
            return;
        }
    };

    let start_1 = Instant::now();
    let sol_task1 = min_instr_to_shelter(&input);
    let end_1 = Instant::now();
    println!(
        "Task1:\t\t\t{}\tTook: {}µs",
        sol_task1,
        (end_1 - start_1).as_micros()
    );
    let start_2 = Instant::now();
    let sol_task2 = min_instr_to_shelter_broadcast(&input);
    let end_2 = Instant::now();
    println!(
        "Task2:\t\t\t{}\tTook: {}µs",
        sol_task2,
        (end_2 - start_2).as_micros()
    );
}
