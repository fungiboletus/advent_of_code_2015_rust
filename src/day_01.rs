use nom::{IResult, Parser, character::complete::one_of, multi::many0};

fn parse_input_data(data: &str) -> IResult<&str, Vec<char>> {
    many0(one_of("()")).parse(data)
}

pub fn day_01_part_1(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    data.iter()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => unreachable!("unexpected character"),
        })
        .sum()
}

pub fn day_01_part_2(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    let mut floor = 0_isize;
    for (position, c) in data.iter().enumerate() {
        floor += match c {
            '(' => 1,
            ')' => -1,
            _ => unreachable!("unexpected character"),
        };
        if floor == -1 {
            return (position + 1) as i64;
        }
    }

    panic!("Unable to find basement with this input")
}

// Quite an extensive set of tests as I tried to implement part 2
// while being sick. I tried a lot of edge cases suggested by redditors,
// without luck.
//
// It was much easier the next day.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_01_part_1() {
        assert_eq!(day_01_part_1("(())"), 0);
        assert_eq!(day_01_part_1("()()"), 0);
        assert_eq!(day_01_part_1("((("), 3);
        assert_eq!(day_01_part_1("(()(()("), 3);
        assert_eq!(day_01_part_1("))((((("), 3);
        assert_eq!(day_01_part_1("())"), -1);
        assert_eq!(day_01_part_1("))("), -1);
        assert_eq!(day_01_part_1(")))"), -3);
        assert_eq!(day_01_part_1(")())())"), -3);
    }

    #[test]
    fn test_day_01_part_2() {
        assert_eq!(day_01_part_2(")"), 1);
        assert_eq!(day_01_part_2("()())"), 5);
    }
}
