advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    Some(count_aligned_squares(&grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    Some(count_aligned_squares(&grid) + count_rotated_squares(&grid))
}

fn count_aligned_squares(grid: &[&[u8]]) -> u64 {
    (0..grid.len()).map(|top| count_squares(grid, top)).sum()
}

fn count_squares(grid: &[&[u8]], top: usize) -> u64 {
    let trees = find_trees(grid[top]);
    let mut count = 0;

    for (i, &left) in trees.iter().enumerate() {
        for &right in &trees[i + 1..] {
            let side = right - left;
            let Some(bottom) = grid.get(top + side) else {
                break;
            };

            if bottom[left] == b'#' && bottom[right] == b'#' {
                count += 1;
            }
        }
    }

    count
}

fn count_rotated_squares(grid: &[&[u8]]) -> u64 {
    let mut trees = Vec::new();
    for (row, cells) in grid.iter().enumerate() {
        for col in find_trees(cells) {
            trees.push((row as isize, col as isize));
        }
    }

    let mut count = 0;
    for (i, &(row, col)) in trees.iter().enumerate() {
        for &(next_row, next_col) in &trees[i + 1..] {
            let dr = next_row - row;
            let dc = next_col - col;

            // Use the unique clockwise side that goes down and right.
            if dr <= 0 || dc <= 0 {
                continue;
            }

            // A clockwise quarter-turn maps (dr, dc) to (dc, -dr).
            if has_tree(grid, row + dc, col - dr) && has_tree(grid, next_row + dc, next_col - dr) {
                count += 1;
            }
        }
    }

    count
}

fn has_tree(grid: &[&[u8]], row: isize, col: isize) -> bool {
    let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else {
        return false;
    };

    grid.get(row).and_then(|cells| cells.get(col)) == Some(&b'#')
}

fn find_trees(row: &[u8]) -> Vec<usize> {
    row.iter()
        .enumerate()
        .filter_map(|(col, &cell)| (cell == b'#').then_some(col))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
