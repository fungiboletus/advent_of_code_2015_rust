/*
    Comments.
*/

use ndarray::{Array2, s};
use nom::{
    IResult, Parser, branch::alt, bytes::complete::tag, character::complete::line_ending,
    combinator::map, multi::separated_list0, sequence::preceded,
};

/*
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    BeamStart,
    Splitter,
}

fn parse_cell(input: &str) -> IResult<&str, Cell> {
    alt((
        value(Cell::Empty, tag(".")),
        value(Cell::BeamStart, tag("S")),
        value(Cell::Splitter, tag("^")),
    ))
    .parse(input)
}
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    row_start: usize,
    col_start: usize,
    row_end: usize,
    col_end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    TurnOn(Range),
    TurnOff(Range),
    Toggle(Range),
}

fn parse_range(input: &str) -> IResult<&str, Range> {
    map(
        (
            nom::character::complete::u64,
            tag(","),
            nom::character::complete::u64,
            tag(" through "),
            nom::character::complete::u64,
            tag(","),
            nom::character::complete::u64,
        ),
        |(row_start, _, col_start, _, row_end, _, col_end)| Range {
            row_start: row_start as usize,
            col_start: col_start as usize,
            row_end: row_end as usize,
            col_end: col_end as usize,
        },
    )
    .parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    alt((
        map(preceded(tag("turn on "), parse_range), |range| {
            Instruction::TurnOn(range)
        }),
        map(preceded(tag("turn off "), parse_range), |range| {
            Instruction::TurnOff(range)
        }),
        map(preceded(tag("toggle "), parse_range), |range| {
            Instruction::Toggle(range)
        }),
    ))
    .parse(input)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Instruction>> {
    separated_list0(line_ending, parse_instruction).parse(data)
}

pub fn day_06_part_1(data: &str) -> i64 {
    let (_, instructions) = parse_input_data(data).expect("Unable to parse input data");

    let mut grid = Array2::<bool>::default((1000, 1000));
    for instruction in instructions.iter() {
        match instruction {
            Instruction::TurnOn(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .fill(true);
            }
            Instruction::TurnOff(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .fill(false);
            }
            Instruction::Toggle(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .map_inplace(|v| {
                        *v = !*v;
                    });
            }
        }
    }
    grid.iter().filter(|&&v| v).count() as i64
}

pub fn day_06_part_2(data: &str) -> i64 {
    let (_, instructions) = parse_input_data(data).expect("Unable to parse input data");

    let mut grid = Array2::<i64>::default((1000, 1000));
    for instruction in instructions.iter() {
        match instruction {
            Instruction::TurnOn(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .map_inplace(|v| {
                        *v += 1;
                    });
            }
            Instruction::TurnOff(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .map_inplace(|v| {
                        *v = (*v - 1).max(0);
                    });
            }
            Instruction::Toggle(Range {
                row_start,
                col_start,
                row_end,
                col_end,
            }) => {
                grid.slice_mut(s![*row_start..=*row_end, *col_start..=*col_end])
                    .map_inplace(|v| {
                        *v += 2;
                    });
            }
        }
    }
    grid.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "turn on 0,0 through 999,999
toggle 0,0 through 999,0
turn off 499,499 through 500,500";

    #[test]
    fn test_day_06_part_1() {
        assert_eq!(day_06_part_1(EXAMPLE), 998996);
    }

    #[test]
    fn test_day_06_part_2() {
        assert_eq!(day_06_part_2(EXAMPLE), 1001996);
    }
}
