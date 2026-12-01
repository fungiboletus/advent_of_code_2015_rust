/*
    Let's do it with *nom* and not regex for fun.

    It appears that nom isn't the best tool for this kind of problem.
    Who would have thought?
*/

use nom::{
    IResult, Input, Parser,
    character::complete::{line_ending, none_of, one_of},
    multi::{count, many0, separated_list0},
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

fn contains_at_least_three_vowels(input: &str) -> bool {
    let result: IResult<&str, _> =
        count((many0(none_of("aeiou")), one_of("aeiou")), 3).parse(input);
    result.is_ok()
}

fn contains_repeated_letter(input: &str) -> bool {
    input.as_bytes().windows(2).any(|w| w[0] == w[1])
}

fn contains_bad_pattern(input: &str) -> bool {
    // String.contains is actually fast.
    input.contains("ab") || input.contains("cd") || input.contains("pq") || input.contains("xy")
}

fn is_nice_part_1(input: &str) -> bool {
    contains_at_least_three_vowels(input)
        && contains_repeated_letter(input)
        && !contains_bad_pattern(input)
}

fn contains_two_letters_pairs(input: &str) -> bool {
    //let mut indexes_map: Vec<isize> = vec![-1; 256 * 256];
    let mut indexes_map: Vec<isize> = vec![-1; 26 * 26];
    input
        .as_bytes()
        .windows(2)
        .enumerate()
        .any(|(index, window)| {
            //let pair_index = (window[0] as usize) * 256 + (window[1] as usize);
            let pair_index = (window[0] - b'a') as usize * 26 + (window[1] - b'a') as usize;
            if indexes_map[pair_index] == -1 {
                indexes_map[pair_index] = index as isize;
                false
            } else {
                // Check that the found pair is not overlapping
                indexes_map[pair_index] < (index - 1) as isize
            }
        })
}

fn contains_repeated_letter_with_one_between(input: &str) -> bool {
    input.as_bytes().windows(3).any(|w| w[0] == w[2])
}

fn is_nice_part_2(input: &str) -> bool {
    contains_two_letters_pairs(input) && contains_repeated_letter_with_one_between(input)
}

fn az0(input: &str) -> IResult<&str, &str> {
    input.split_at_position_complete(|c: char| !c.is_ascii_lowercase())
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<&str>> {
    separated_list0(line_ending, az0).parse(data)
}

pub fn day_05_part_1(data: &str) -> i64 {
    let (_, lines) = parse_input_data(data).expect("Unable to parse input data");
    lines
        .par_iter()
        .filter(|&&line| is_nice_part_1(line))
        .count() as i64
}

pub fn day_05_part_2(data: &str) -> i64 {
    let (_, lines) = parse_input_data(data).expect("Unable to parse input data");
    lines
        .par_iter()
        .filter(|&&line| is_nice_part_2(line))
        .count() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_05_part_1() {
        assert!(is_nice_part_1("ugknbfddgicrmopn"));
        assert!(is_nice_part_1("aaa"));
        assert!(!is_nice_part_1("jchzalrnumimnmhp"));
        assert!(!is_nice_part_1("haegwjzuvuyypxyu"));
        assert!(!is_nice_part_1("dvszwmarrgswjxmb"));

        assert_eq!(
            day_05_part_1("ugknbfddgicrmopn\naaa\njchzalrnumimnmhp\ndvszwmarrgswjxmb"),
            2
        );
    }

    #[test]
    fn test_day_05_part_2() {
        assert!(is_nice_part_2("qjhvhtzxzqqjkmpb"));
        assert!(is_nice_part_2("xxyxx"));
        assert!(is_nice_part_2("aaaa"));
        assert!(contains_two_letters_pairs("aaaa"));
        assert!(!is_nice_part_2("aaa"));
        assert!(!is_nice_part_2("uurcxstgmygtbstg"));
        assert!(!is_nice_part_2("ieodomkazucvgmuy"));
        assert_eq!(
            day_05_part_2("qjhvhtzxzqqjkmpb\nxxyxx\nuurcxstgmygtbstg\nieodomkazucvgmuy"),
            2
        );
    }
}
