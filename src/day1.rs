use anyhow::{Result, anyhow};

use crate::personal_lib::Counter;

pub fn selector(file_contents: String, challenge: u32) -> Result<i64> {
    let input = file_contents
        .split_whitespace()
        .filter_map(|str| str.parse::<i64>().ok())
        .collect();
    if challenge == 1 {
        Ok(day1(input, day1_1))
    } else if challenge == 2 {
        Ok(day1(input, day1_2))
    } else {
        Err(anyhow!("Invalid Challenge"))
    }
}

fn day1_1(input: Vec<(usize, i64)>) -> i64 {
    input
        .into_iter()
        .rev()
        .take(3)
        .map(|(_count, id)| id)
        .product()
}

fn day1_2(input: Vec<(usize, i64)>) -> i64 {
    input.into_iter().take(3).map(|(_count, id)| id).product()
}

fn day1(input: Vec<i64>, solver: impl Fn(Vec<(usize, i64)>) -> i64) -> i64 {
    let counts: Counter<i64> = input.into_iter().collect();
    let mut sorted_counts: Vec<(usize, i64)> =
        counts.into_iter().fold(Vec::new(), |mut acc, (id, count)| {
            acc.push((count, id));
            acc
        });
    sorted_counts.sort();

    solver(sorted_counts)
}
