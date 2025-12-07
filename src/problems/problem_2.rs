#[derive(Debug)]
struct IdRange {
    min: usize,
    max: usize,
    no_invalids: bool,
}

impl IdRange {
    fn from_str(input: &str) -> Self {
        let input: Vec<&str> = input.split("-").collect();
        let min = input[0];
        let max = input[1];
        let no_invalids = min.len() % 2 != 0 && min.len() == max.len();
        Self {
            min: min.parse::<usize>().unwrap(),
            max: max.parse::<usize>().unwrap(),
            no_invalids,
        }
    }
}

fn is_id_valid(id: usize) -> bool {
    let as_string = id.to_string();
    if as_string.len() % 2 == 1 {
        return true;
    }
    let id = as_string.as_bytes();
    let midpoint = id.len() / 2;
    for c_idx in 0..midpoint {
        if id[c_idx] != id[c_idx + midpoint] {
            return true;
        }
    }
    false
}

fn process_ids(input: &Vec<IdRange>) -> usize {
    let mut res = 0;
    for range in input {
        if !range.no_invalids {
            for id in range.min..=range.max {
                if !is_id_valid(id) {
                    res += id;
                }
            }
        }
    }
    res
}

fn is_id_valid_part_two(id: usize) -> bool {
    let as_string = id.to_string();
    let id = as_string.as_bytes().to_vec();
    for width in 1..id.len() {
        if id.len() % width == 0 {
            let prefix = &id[0..width];
            let forged = prefix.repeat(id.len() / prefix.len());
            if forged == id {
                return false
            }
        }
    }
    true
}

fn multiple_repeating_process_ids(input: &Vec<IdRange>) -> usize {
    let mut res = 0;
    for range in input {
        for id in range.min..=range.max {
            if !is_id_valid_part_two(id) {
                res += id;
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use crate::problems::problem_2::{multiple_repeating_process_ids, process_ids, IdRange};

    #[test]
    fn part_one() {
        let input: Vec<IdRange> = include_str!("../../resources/problem_2.txt")
            .split(",")
            .map(IdRange::from_str)
            .collect();
        assert_eq!(15873079081, process_ids(&input));
    }

    #[test]
    fn part_two() {
        let input: Vec<IdRange> = include_str!("../../resources/problem_2.txt")
            .split(",")
            .map(IdRange::from_str)
            .collect();
        println!("{:?}", multiple_repeating_process_ids(&input));
    }
}