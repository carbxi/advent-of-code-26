use crate::find_points;

//For a point, assume it is the "top left" corner of a rotated square
//Generates all candidate sqaures using the defining characterstics (x, y, alpha, beta)
//alpha and beta are defined such that (x + alpha, y + beta) is the "top right" corner.
//k is alpha + beta and represents the side length of the unrotated square
fn candidates_for_point(
    grid: &[Vec<bool>],
    point: (usize, usize),
) -> Vec<(usize, usize, usize, usize)> {
    let (x, y) = point;
    let mut candidates: Vec<(usize, usize, usize, usize)> = vec![];
    let max_alpha = (grid[0].len() - x).min(grid.len() - y);
    let max_k = grid.len() - y;
    for k in 1..max_k {
        let mut alpha = k.min(max_alpha - 1);
        let mut beta = k - alpha;
        while beta <= x && alpha > 0 {
            candidates.push((x, y, alpha, beta));
            alpha -= 1;
            beta += 1;
        }
    }
    candidates
}

fn check_candidate(grid: &[Vec<bool>], candidate: &(usize, usize, usize, usize)) -> bool {
    let (x, y, alpha, beta) = candidate;
    grid[y + beta][x + alpha]
        && grid[y + alpha][x - beta]
        && grid[y + alpha + beta][x + alpha - beta]
}

pub fn part_two(grid: &[Vec<bool>]) -> i32 {
    let points = find_points(grid);
    points
        .into_iter()
        .flat_map(|point| candidates_for_point(grid, point))
        .filter(|candidate| check_candidate(grid, candidate))
        .count() as i32
}
