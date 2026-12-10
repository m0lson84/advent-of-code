advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let total = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(minimum_instructions)
        .sum();
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode: String = input.lines().collect();
    (!barcode.is_empty()).then(|| minimum_instructions(&barcode))
}

fn fits_period(barcode: &str, period: usize) -> bool {
    let mut slots = vec![None; period];

    for (index, color) in barcode.bytes().enumerate() {
        if color == b'?' {
            continue;
        }

        let slot = &mut slots[index % period];
        if slot.is_some_and(|known| known != color) {
            return false;
        }
        *slot = Some(color);
    }

    true
}

fn minimum_instructions(barcode: &str) -> u64 {
    (1..barcode.len())
        .find(|&period| fits_period(barcode, period))
        .unwrap_or(barcode.len()) as u64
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
        assert_eq!(result, Some(29));
    }
}
