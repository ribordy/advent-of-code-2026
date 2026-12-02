use std::collections::HashMap;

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

const ORDER: &str = "rvbgyo";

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
    let mut char_count: HashMap<char, u64> = HashMap::new();
    let mut total_distance: u64 = 0;
    let mut current_pos = 'r';

    for char in input.chars() {
        if char == '\n' {
            continue;
        }
        char_count.insert(char, char_count.get(&char).unwrap_or_else(|| &0u64) + 1);
    }
    // for entry in char_count.iter() {
    //     println!("{}: {}", entry.0, entry.1);
    // }

    for next_char in ORDER.chars() {
        while char_count.get(&next_char) != None {
            let current_count = char_count.get(&next_char).unwrap();

            if current_pos == next_char {
                total_distance = total_distance + 6 * current_count;
                char_count.remove(&next_char);
                continue;
            }
            let from_pos = get_pos_val(current_pos).unwrap();
            let to_pos = get_pos_val(next_char).unwrap();
            let distance: u64;
            if to_pos <= from_pos {
                distance = u64::from(((to_pos - from_pos) + 6).unsigned_abs());
            } else {
                distance = u64::from((to_pos - from_pos).unsigned_abs());
            }
            // println!(
            //     "At {}, visitng {} to add distance {}",
            //     current_pos, next_char, distance
            // );
            total_distance = total_distance + distance;
            if *current_count == 1_u64 {
                char_count.remove(&next_char);
            } else {
                char_count.insert(next_char, current_count - 1);
            }
            current_pos = next_char;
        }
    }
    Some(total_distance)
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
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));

        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));

        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
