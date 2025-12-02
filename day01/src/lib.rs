enum Direction {
    Left,
    Right,
}

struct TurnItem {
    direction: Direction,
    value: i32,
}

pub fn part1(input: &str) -> i32 {
    find_total_zero_placements(input)
}

pub fn part2(input: &str) -> i32 {
    find_total_zero_placements_clicks(input)
}

fn find_total_zero_placements(input: &str) -> i32 {
    let items = parse_turns(input);
    let mut zero_hits: i32 = 0;
    let mut current_pos: i32 = 50;

    for turn in items.into_iter() {
        let pos = match turn.direction {
            Direction::Left => current_pos - turn.value,
            Direction::Right => current_pos + turn.value,
        };

        if pos > 99 {
            // Could be several times over 100
            let moves = pos % 100;
            current_pos = moves;
        } else if pos < 0 {
            let moves = pos.abs() % 100;
            current_pos = 100 - moves;
        } else {
            current_pos = pos;
        }

        if current_pos == 100 {
            current_pos = 0;
        }

        if current_pos == 0 {
            zero_hits += 1;
        }
    }

    return zero_hits;
}

fn find_total_zero_placements_clicks(input: &str) -> i32 {
    let items = parse_turns(input);
    let mut zero_hits: i32 = 0;
    let mut current_pos: i32 = 50;

    for turn in items.into_iter() {
        let pos = match turn.direction {
            Direction::Left => current_pos - turn.value,
            Direction::Right => current_pos + turn.value,
        };

        if pos > 99 {
            let extra = pos / 100;
            if extra > 0 {
                zero_hits += extra;
            }

            current_pos = pos % 100;
        } else if pos <= 0 {
            zero_hits += 1;

            if current_pos == 0 || current_pos == 100 {
                // No need to count if starting at zero
                zero_hits -= 1;
            }

            let moves = pos.abs() % 100;
            current_pos = 100 - moves;

            let extra = pos.abs() / 100;
            if extra > 0 {
                zero_hits += extra;
            }
        } else {
            current_pos = pos;
        }

        if current_pos == 100 {
            current_pos = 0;
        }
    }

    return zero_hits;
}

fn parse_turns(lines: &str) -> Vec<TurnItem> {
    lines.lines().map(|line| turn_parser(line)).collect()
}

fn turn_parser(line: &str) -> TurnItem {
    let ch = &line[0..1];
    let value_str = &line[1..];

    let direction = match ch {
        "L" => Direction::Left,
        "R" => Direction::Right,
        _ => panic!("Invalid direction"),
    };

    let value = value_str.parse::<i32>().unwrap();

    TurnItem { direction, value }
}

#[cfg(test)]
mod tests {
    use input::get_puzzle_input;

    use super::*;

    #[test]
    fn test_part1() {
        let input = get_puzzle_input("01-sample");
        let total = find_total_zero_placements(input.as_str());
        assert_eq!(total, 3);
    }

    #[test]
    fn test_part2() {
        let input = get_puzzle_input("01-sample");
        let total = find_total_zero_placements_clicks(input.as_str());
        assert_eq!(total, 6);
    }
}
