/*
    Comments.
*/

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::take_while_m_n,
    character::{
        complete::{char, line_ending},
        streaming::satisfy,
    },
    combinator::value,
    multi::{many0, separated_list1},
    sequence::{delimited, preceded},
};

fn parse_escaped_character(data: &str) -> IResult<&str, (usize, usize)> {
    preceded(
        char('\\'),
        alt((
            value((2, 1), char('\\')),
            value((2, 1), char('"')),
            value(
                (4, 1),
                (
                    char('x'),
                    take_while_m_n(2, 2, |c: char| c.is_ascii_hexdigit()),
                ),
            ),
        )),
    )
    .parse(data)
}

fn parse_character(data: &str) -> IResult<&str, (usize, usize)> {
    alt((
        parse_escaped_character,
        value((1, 1), satisfy(|c| c.is_alphanumeric())),
    ))
    .parse(data)
}

fn parse_string(data: &str) -> IResult<&str, (usize, usize)> {
    let (rest, lengths) = many0(parse_character).parse(data)?;
    let fold = lengths.iter().fold(
        (0_usize, 0_usize),
        |(acc_raw_length, acc_escaped_length), (raw_length, escaped_length)| {
            (
                acc_raw_length + raw_length,
                acc_escaped_length + escaped_length,
            )
        },
    );
    Ok((rest, fold))
}

fn parse_line(data: &str) -> IResult<&str, (usize, usize)> {
    delimited(char('"'), parse_string, char('"')).parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<(usize, usize)>> {
    separated_list1(line_ending, parse_line).parse(data)
}

pub fn day_08_part_1(data: &str) -> i64 {
    let (_, lines) = parse_input_data(data).expect("Unable to parse input data");

    let (total_raw_length, total_escaped_length) = lines.iter().fold(
        (0_usize, 0_usize),
        |(acc_raw_length, acc_escaped_length), (raw_length, escaped_length)| {
            (
                acc_raw_length + raw_length + 2,
                acc_escaped_length + escaped_length,
            )
        },
    );
    (total_raw_length - total_escaped_length) as i64
}

pub fn day_08_part_2(data: &str) -> i64 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\"\"
\"abc\"
\"aaa\\\"aaa\"
\"\\x27\"";

    #[test]
    fn test_day_08_part_1() {
        assert_eq!(day_08_part_1(EXAMPLE), 12);
    }

    #[test]
    fn test_day_08_part_2() {
        assert_eq!(day_08_part_2(EXAMPLE), 42);
    }
}
