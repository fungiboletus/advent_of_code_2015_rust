/*
    Probably not the right approach to use petgraph on this.

    It took about a year to come back to it and finish it. I had
    to fight the rust syntax quite a bit as I don't write code myself
    anymore, which is kinda sad, as I enjoy it.
*/

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{line_ending, satisfy},
    combinator::{map, opt, value},
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

use petgraph::{
    algo::toposort,
    graph::{DiGraph, NodeIndex},
};

type Output = usize;

fn parse_variable_name(data: &str) -> IResult<&str, Output> {
    map(
        (
            satisfy(|c: char| c.is_ascii_lowercase()),
            opt(satisfy(|c: char| c.is_ascii_lowercase())),
        ),
        |(first, second)| {
            let mut value = (first as usize) - ('a' as usize);
            if let Some(second) = second {
                value = (value + 1) * 26 + (second as usize) - ('a' as usize);
            }
            value
        },
    )
    .parse(data)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Input {
    Variable(usize),
    Value(u16),
}

impl Input {
    fn resolve(self: &Self, computed_values: &[u16]) -> u16 {
        match *self {
            Self::Variable(variable) => computed_values[variable],
            Self::Value(value) => value,
        }
    }
}

fn parse_input(data: &str) -> IResult<&str, Input> {
    alt((
        map(nom::character::complete::u16, Input::Value),
        map(parse_variable_name, Input::Variable),
    ))
    .parse(data)
}

fn parse_assignment(data: &str) -> IResult<&str, (Input, Output)> {
    separated_pair(parse_input, tag(" -> "), parse_variable_name).parse(data)
}

fn parse_not(data: &str) -> IResult<&str, (Input, Output)> {
    separated_pair(
        preceded(tag("NOT "), parse_input),
        tag(" -> "),
        parse_variable_name,
    )
    .parse(data)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum OperationType {
    And,
    Or,
    Not,
    LShift,
    RShift,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Operation {
    op: OperationType,
    left: Input,
    right: Input,
    output: usize,
}

fn parse_operation(data: &str) -> IResult<&str, Operation> {
    map(
        (
            alt((
                map(nom::character::complete::u16, Input::Value),
                map(parse_variable_name, Input::Variable),
            )),
            alt((
                value(OperationType::And, tag(" AND ")),
                value(OperationType::Or, tag(" OR ")),
                value(OperationType::LShift, tag(" LSHIFT ")),
                value(OperationType::RShift, tag(" RSHIFT ")),
            )),
            alt((
                map(nom::character::complete::u16, Input::Value),
                map(parse_variable_name, Input::Variable),
            )),
            preceded(tag(" -> "), parse_variable_name),
        ),
        |(left, op, right, output)| Operation {
            op,
            left,
            right,
            output,
        },
    )
    .parse(data)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Instruction {
    Assignment { value: Input, output: Output },
    Operation(Operation),
}

fn parse_instruction(data: &str) -> IResult<&str, Instruction> {
    alt((
        map(parse_assignment, |(value, output)| {
            Instruction::Assignment { value, output }
        }),
        map(parse_not, |(input, output)| {
            Instruction::Operation(Operation {
                op: OperationType::Not,
                left: input,
                right: Input::Value(0),
                output,
            })
        }),
        map(parse_operation, Instruction::Operation),
    ))
    .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<Instruction>> {
    separated_list1(line_ending, parse_instruction).parse(data)
}

fn resolve_a(instructions: Vec<Instruction>) -> u16 {
    const MAX_INDEX: usize = 702; // 26 * 26 + 26
    let mut graph = DiGraph::<Option<Instruction>, ()>::with_capacity(MAX_INDEX, MAX_INDEX * 2);
    for _ in 0..MAX_INDEX {
        graph.add_node(None);
    }

    fn add_dependency(graph: &mut DiGraph<Option<Instruction>, ()>, input: Input, output: Output) {
        if let Input::Variable(variable) = input {
            graph.update_edge(
                NodeIndex::new(variable as usize),
                NodeIndex::new(output as usize),
                (),
            );
        }
    };

    for instruction in instructions {
        let output = match instruction {
            Instruction::Assignment { value, output } => {
                add_dependency(&mut graph, value, output);
                output
            }
            Instruction::Operation(Operation {
                output,
                left,
                right,
                op: _op,
            }) => {
                add_dependency(&mut graph, left, output);
                add_dependency(&mut graph, right, output);
                output
            }
        };
        graph[NodeIndex::new(output as usize)] = Some(instruction);
    }

    let toposorted_graph = toposort(&graph, None).expect("Directed graph with no cycles");

    let mut computed_values: [u16; MAX_INDEX] = [0; MAX_INDEX];
    for &index in toposorted_graph.iter() {
        let Some(instruction) = graph[index] else {
            continue;
        };

        let instruction_result = match instruction {
            Instruction::Assignment {
                value,
                output: _output,
            } => value.resolve(&computed_values),
            Instruction::Operation(Operation {
                output: _output,
                left,
                right,
                op,
            }) => {
                let value_left = left.resolve(&computed_values);
                let value_right = right.resolve(&computed_values);

                match op {
                    OperationType::And => value_left & value_right,
                    OperationType::Or => value_left | value_right,
                    OperationType::LShift => value_left << value_right,
                    OperationType::RShift => value_left >> value_right,
                    OperationType::Not => !value_left,
                }
            }
        };
        computed_values[index.index()] = instruction_result;

        // If index == a
        const INDEX_A: usize = 0;
        if index.index() == INDEX_A {
            return instruction_result;
        }
    }

    panic!("No node a?");
}
pub fn day_07_part_1(data: &str) -> i64 {
    let (_, instructions) = parse_input_data(data).expect("Unable to parse input data");

    resolve_a(instructions) as i64
}

pub fn day_07_part_2(data: &str) -> i64 {
    let (_, instructions) = parse_input_data(data).expect("Unable to parse input data");

    let instructions_step_1 = instructions.clone();
    let a = resolve_a(instructions_step_1);
    let mut instructions_step_2 = instructions;
    const INDEX_B: usize = 1;
    for instruction in instructions_step_2.iter_mut() {
        match instruction {
            Instruction::Assignment { value, output } if *output == INDEX_B => {
                *value = Input::Value(a);
                break;
            }
            _ => {}
        }
    }
    resolve_a(instructions_step_2) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    // Replaced i with a, and x with b for convenience
    const EXAMPLE: &str = "123 -> b
456 -> y
b AND y -> d
b OR y -> e
b LSHIFT 2 -> f
y RSHIFT 2 -> g
NOT b -> h
NOT y -> a";

    #[test]
    fn test_day_07_part_1() {
        assert_eq!(day_07_part_1(EXAMPLE), 65079);
    }

    #[test]
    fn test_day_07_part_2() {
        assert_eq!(day_07_part_2(EXAMPLE), 65079);
    }
}
