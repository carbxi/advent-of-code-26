use crate::find_points;

fn candidates_for_point(grid: &[Vec<bool>], point: (usize, usize)) -> Vec<(usize, usize, usize)> {
    let mut candidates: Vec<(usize, usize, usize)> = vec![];
    let (x, y) = point;
    let max_length = (grid[0].len() - x).min(grid.len() - y);
    for length in 1..max_length {
        candidates.push((x, y, length));
    }
    candidates
}

fn check_candidate(grid: &[Vec<bool>], candidate: (usize, usize, usize)) -> bool {
    let (x, y, l) = candidate;
    grid[y][x + l] && grid[y + l][x] && grid[y + l][x + l]
}

pub fn part_one(grid: &[Vec<bool>]) -> i32 {
    let points = find_points(grid);
    points
        .into_iter()
        .flat_map(|point| candidates_for_point(grid, point))
        .filter(|point| check_candidate(grid, *point))
        .count() as i32
}
