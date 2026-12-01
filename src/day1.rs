use std::collections::{BTreeMap, HashMap};

use anyhow::{Result, anyhow};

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

fn day1_1(mut input: BTreeMap<i64, Vec<i64>>) -> i64 {
    let mut result = 1;
    let mut current_highest = input.pop_last().unwrap().1;
    for _ in 0..3 {
        if current_highest.is_empty() {
            current_highest = input.pop_last().unwrap().1;
        }
        let highest_val = current_highest.pop().unwrap();
        dbg!(&highest_val);
        result *= highest_val;
    }
    result
}

fn day1_2(mut input: BTreeMap<i64, Vec<i64>>) -> i64 {
    let mut result = 1;
    let mut current_lowest = input.pop_first().unwrap().1;
    for _ in 0..3 {
        if current_lowest.is_empty() {
            current_lowest = input.pop_first().unwrap().1;
        }
        let lowest_val = current_lowest.pop().unwrap();
        result *= lowest_val;
    }
    result
}
fn day1(input: Vec<i64>, solver: impl Fn(BTreeMap<i64, Vec<i64>>) -> i64) -> i64 {
    let counts: HashMap<i64, i64> = input.into_iter().fold(HashMap::new(), |mut acc, input| {
        *acc.entry(input).or_insert(0) += 1;
        acc
    });
    let sorted_counts: BTreeMap<i64, Vec<i64>> =
        counts
            .into_iter()
            .fold(BTreeMap::new(), |mut acc, (id, count)| {
                acc.entry(count).or_default().push(id);
                acc
            });

    solver(sorted_counts)
}
