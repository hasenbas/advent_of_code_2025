#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug)]
struct DialAction {
    direction: Direction,
    amount: i32,
}

impl DialAction {
    fn from_file_line(line: &str) -> Self {
        let first_char = &line[0..1];
        let amount = (&line[1..line.len()]).parse::<i32>().unwrap();
        let direction = match first_char {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("First character of line was invalid '{}'", first_char)
        };


        Self { direction, amount }
    }
}

fn simulate_dial(input: &Vec<DialAction>) -> usize {
    let mut position = 50;
    let mut counter = 0;
    for action in input {
        // resolve the action
        let additional_clicks = (action.amount / 100) as usize;
        counter += additional_clicks;
        let amount = action.amount % 100;
        match action.direction {
            Direction::Left => {
                if position == 0 {
                    position = 100;
                }
                position -= amount;
            },
            Direction::Right => position += amount,
        }

        // Resolve dial state
        if position < 0 {
            position += 100;
            counter += 1;
        } else if position > 99 {
            position %= 100;
            counter += 1;
        } else if position == 0 {
            counter += 1;
        }
        assert!(position >= 0);
        assert!(position < 100);
    }
    counter
}

#[cfg(test)]
mod tests {
    use super::{simulate_dial, DialAction};

    #[test]
    fn full_answer() {
        let input: Vec<DialAction> = include_str!("../../resources/problem_1.txt")
            .lines()
            .map(DialAction::from_file_line)
            .collect();
        assert_eq!(6561, simulate_dial(&input));
    }
}