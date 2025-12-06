use nom::{
    IResult, Parser,
    character::complete::{self, char},
    multi::separated_list1,
    sequence::separated_pair,
};

pub fn part1(input: &str) -> i64 {
    find_total_invalid_ids(input)
}

pub fn part2(input: &str) -> i64 {
    find_total_invalid_ids(input)
}

fn find_total_invalid_ids(input: &str) -> i64 {
    let ranges = parse_product_ids(input);
    let mut total = 0;

    for item in ranges.into_iter() {
        // For each range, increment start to end and for each item,
        // check if it is an invalid id
        let start = item.0;
        let end = item.1;

        for i in start..=end {
            if !is_valid_id(i) {
                total += i;
            }
        }
    }

    total
}

fn is_valid_id(id: i64) -> bool {
    // Naive approach, convert number to string then split it half, then compare
    let str_id = id.to_string();
    let id_len = str_id.len();

    if id_len > 0 && id_len % 2 == 0 {
        let half_len = str_id.len() / 2;
        let first_half = &str_id[..half_len];
        let second_half = &str_id[half_len..];

        return first_half != second_half;
    }

    true
}

fn parse_product_ids(lines: &str) -> Vec<(i64, i64)> {
    if let Ok((_, items)) = separated_list1(char(','), range_parser).parse(lines) {
        return items;
    }
    vec![]
}

fn range_parser(line: &str) -> IResult<&str, (i64, i64)> {
    separated_pair(complete::i64, char('-'), complete::i64).parse(line)
}

#[cfg(test)]
mod tests {
    use input::get_puzzle_input;

    use super::*;

    #[test]
    fn test_part1() {
        let input = get_puzzle_input("02-sample");
        let total = find_total_invalid_ids(input.as_str());
        assert_eq!(total, 1227775554);
    }

    #[test]
    fn test_part2() {
        let input = get_puzzle_input("02-sample");
        let total = find_total_invalid_ids(input.as_str());
        assert_eq!(total, 1227775554);
    }
}
