use std::collections::HashSet;

use nom::{IResult, Parser, branch::alt, bytes::complete::tag, combinator::value, multi::many0};

fn parse_input_data(data: &str) -> IResult<&str, Vec<(i64, i64)>> {
    many0(alt((
        value((-1, 0), tag("<")),
        value((1, 0), tag(">")),
        value((0, -1), tag("v")),
        value((0, 1), tag("^")),
    )))
    .parse(data)
}

pub fn day_03_part_1(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    let mut position = (0_i64, 0_i64);
    let mut visited_houses: HashSet<(i64, i64)> = HashSet::new();
    visited_houses.insert(position);

    for (move_x, move_y) in data.iter() {
        let (x, y) = position;
        position = (x + move_x, y + move_y);
        visited_houses.insert(position);
    }

    visited_houses.len() as i64
}

pub fn day_03_part_2(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    let mut santa_position = (0_i64, 0_i64);
    let mut robot_santa_position = (0_i64, 0_i64);
    let mut visited_houses: HashSet<(i64, i64)> = HashSet::new();
    visited_houses.insert(santa_position);

    for (i, (move_x, move_y)) in data.iter().enumerate() {
        // if santa turn
        if i % 2 == 0 {
            let (x, y) = santa_position;
            santa_position = (x + move_x, y + move_y);
            visited_houses.insert(santa_position);
        // if robot santa turn
        } else {
            let (x, y) = robot_santa_position;
            robot_santa_position = (x + move_x, y + move_y);
            visited_houses.insert(robot_santa_position);
        }
    }

    visited_houses.len() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_03_part_1() {
        assert_eq!(day_03_part_1(">"), 2);
        assert_eq!(day_03_part_1("^>v<"), 4);
        assert_eq!(day_03_part_1("^v^v^v^v^v"), 2);
    }

    #[test]
    fn test_day_03_part_2() {
        assert_eq!(day_03_part_2("^v"), 3);
        assert_eq!(day_03_part_2("^>v<"), 3);
        assert_eq!(day_03_part_2("^v^v^v^v^v"), 11);
    }
}
