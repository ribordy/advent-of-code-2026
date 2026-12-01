use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut id_to_count: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let line_as_num = line.parse::<u64>().unwrap();
        let count = id_to_count.get(&line_as_num);
        let _z = match count {
            Some(existing) => id_to_count.insert(line_as_num, existing + 1),
            None => id_to_count.insert(line_as_num, 1),
        };
    }

    let mut test = id_to_count.iter().collect::<Vec<_>>();

    test.sort_by(|a, b| b.1.cmp(a.1));
    Some(test[0].0 * test[1].0 * test[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut id_to_count: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let line_as_num = line.parse::<u64>().unwrap();
        let count = id_to_count.get(&line_as_num);
        let _z = match count {
            Some(existing) => id_to_count.insert(line_as_num, existing + 1),
            None => id_to_count.insert(line_as_num, 1),
        };
    }

    let mut test = id_to_count.iter().collect::<Vec<_>>();

    test.sort_by(|a, b| a.1.cmp(b.1));
    Some(test[0].0 * test[1].0 * test[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
