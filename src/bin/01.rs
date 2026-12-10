use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids = get_ids(input);
    let counts = count_ids(&ids);
    let ranked = rank_ids(counts);
    let result = ranked.get(..3)?.iter().product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = get_ids(input);
    let counts = count_ids(&ids);
    let ranked = rank_ids(counts);
    let result = ranked.iter().rev().take(3).product();
    Some(result)
}

fn count_ids(ids: &[u64]) -> HashMap<u64, u64> {
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(*id).or_insert(0) += 1;
    }
    counts
}

fn get_ids(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|s| s.trim().parse().unwrap_or(0))
        .collect()
}

fn rank_ids(counts: HashMap<u64, u64>) -> Vec<u64> {
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(_id, count)| Reverse(count));
    ranked.into_iter().map(|(id, _count)| id).collect()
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
