use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::line_ending,
    multi::separated_list0, sequence::preceded,
};

fn parse_input_line(data: &str) -> IResult<&str, (u64, u64, u64)> {
    nom::character::complete::u64
        .and(preceded(
            tag("x"),
            nom::character::complete::u64.and(preceded(tag("x"), nom::character::complete::u64)),
        ))
        .map(|(a, (b, c))| (a, b, c))
        .parse(data)
}

fn parse_input_data(data: &str) -> IResult<&str, Vec<(u64, u64, u64)>> {
    separated_list0(line_ending, parse_input_line).parse(data)
}

pub fn day_02_part_1(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    data.iter()
        .map(|(l, w, h)| {
            let side_a = l * w;
            let side_b = w * h;
            let side_c = h * l;
            (side_a + side_a + side_b + side_b + side_c + side_c + side_a.min(side_b.min(side_c)))
                as i64
        })
        .sum()
}

pub fn day_02_part_2(data: &str) -> i64 {
    let (_, data) = parse_input_data(data).expect("Failed to parse input data");

    data.iter()
        .map(|(l, w, h)| {
            let side_a = l + w;
            let side_b = w + h;
            let side_c = h + l;
            (side_a.min(side_b.min(side_c)) * 2 + l * w * h) as i64
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_02_part_1() {
        assert_eq!(day_02_part_1("2x3x4"), 58);
        assert_eq!(day_02_part_1("1x1x10"), 43);
        assert_eq!(day_02_part_1("2x3x4\n1x1x10"), 101);
    }

    #[test]
    fn test_day_02_part_2() {
        assert_eq!(day_02_part_2("2x3x4"), 34);
        assert_eq!(day_02_part_2("1x1x10"), 14);
        assert_eq!(day_02_part_2("2x3x4\n1x1x10"), 48);
    }
}
