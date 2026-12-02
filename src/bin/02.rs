advent_of_code::solution!(2);

const fn get_pos_val(pos: char) -> Option<i32> {
    match pos {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut current_pos = 'r';
    let mut total_distance: u64 = 0;

    for char in input.chars() {
        if char == '\n' {
            continue;
        }
        let distance: u64;
        if char == current_pos {
            distance = 6;
        } else {
            let from_pos = get_pos_val(current_pos).unwrap();
            let to_pos = get_pos_val(char).unwrap();
            if to_pos <= from_pos {
                distance = u64::from(((to_pos - from_pos) + 6).unsigned_abs());
            } else {
                distance = u64::from((to_pos - from_pos).unsigned_abs());
            }
        }
        current_pos = char;
        total_distance = total_distance + distance;
    }
    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));

        let result = part_one("roygbv");
        assert_eq!(result, Some(11));

        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));

        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
