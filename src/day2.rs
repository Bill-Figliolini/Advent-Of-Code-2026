use std::{fmt::Display, iter::repeat_n};

use anyhow::{Result, anyhow};

use crate::personal_lib::Counter;

pub fn selector(file_contents: String, challenge: u32) -> Result<i64> {
    if challenge == 1 {
        let input = parse_1(&file_contents);
        Ok(day2(input))
    } else if challenge == 2 {
        let input = parse_2(&file_contents);
        Ok(day2(input))
    } else {
        Err(anyhow!("Invalid Challenge"))
    }
}

fn parse_1(input: &str) -> Vec<Color> {
    input.chars().filter_map(Color::from_char).collect()
}

fn parse_2(input: &str) -> Vec<Color> {
    let mut counts: Counter<Color> = input.chars().filter_map(Color::from_char).collect();
    let mut maximized_counts = Vec::new();
    let mut current = Color::R;
    let (_, count) = counts.take(&current).unwrap();
    maximized_counts.extend(repeat_n(current, count));

    while !counts.is_empty() {
        let remaining_colors = counts.keys();
        current = remaining_colors
            .into_iter()
            .max_by_key(|color| current.distance_to(color))
            .unwrap();
        let (_, count) = counts.take(&current).unwrap();
        maximized_counts.extend(repeat_n(current, count));
    }
    maximized_counts
}

fn day2(input: Vec<Color>) -> i64 {
    let mut current = Color::R;
    let mut distance = 0;

    for next in input {
        distance += current.distance_to(&next);

        current = next;
    }

    distance
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn from_char(input: char) -> Option<Self> {
        match input {
            'r' => Some(Self::R),
            'o' => Some(Self::O),
            'y' => Some(Self::Y),
            'g' => Some(Self::G),
            'b' => Some(Self::B),
            'v' => Some(Self::V),
            _ => None,
        }
    }
    const fn index(self) -> i64 {
        self as i64
    }
    fn distance_to(&self, next: &Color) -> i64 {
        let mut result = (next.index() - self.index()).rem_euclid(6);

        if result == 0 {
            result = 6;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1_1() {
        let input = parse_1("roygbv");
        let result = day2(input);
        let expected_result = 11;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example2_1() {
        let input = parse_1("vbgyor");
        let result = day2(input);
        let expected_result = 30;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example3_1() {
        let input = parse_1("vvvvvv");
        let result = day2(input);
        let expected_result = 35;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example4_1() {
        let input = parse_1("obbvb");
        let result = day2(input);
        let expected_result = 16;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example1_2() {
        let input = parse_2("rybryb");
        let result = day2(input);
        let expected_result = 32;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example2_2() {
        let input = parse_2("vrvbvg");
        let result = day2(input);
        let expected_result = 33;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example3_2() {
        let input = parse_2("groovyyoyo");
        let result = day2(input);
        let expected_result = 55;

        assert_eq!(result, expected_result);
    }
    #[test]
    fn example4_2() {
        let input = parse_2("roygbvroygbvroygbv");
        let result = day2(input);
        let expected_result = 103;

        assert_eq!(result, expected_result);
    }
}
