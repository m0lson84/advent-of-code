advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut instructions = input.trim().chars();
    let mut current = 'r';
    instructions.try_fold(0_u64, |acc, next| {
        let step = calculate_distance(current, next)?;
        current = next;
        Some(acc + step)
    })
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut instructions: Vec<char> = input.trim().chars().collect();

    let mut distance = 0;
    let mut current = 'r';
    while !instructions.is_empty() {
        let (index, _) = find_max(current, instructions.clone())?;
        distance += calculate_distance(current, instructions[index])?;
        current = instructions.remove(index);
    }
    Some(distance)
}

fn calculate_distance(current: char, next: char) -> Option<u64> {
    let path = "roygbv";

    let a = path.find(current)? as u64;
    let mut b = path.find(next)? as u64;

    if b <= a {
        b += 6;
    }

    Some(b - a)
}

fn find_max(start: char, instructions: Vec<char>) -> Option<(usize, u64)> {
    let mut index: usize = 0;
    let mut max: u64 = 0;

    for (i, c) in instructions.iter().enumerate() {
        let dist = calculate_distance(start, *c)?;
        if dist == 6 {
            return Some((i, dist));
        }
        if dist > max {
            max = dist;
            index = i;
        }
    }

    Some((index, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(25));
    }
}
