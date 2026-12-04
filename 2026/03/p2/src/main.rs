use std::fs;
use std::io;

fn read_grid() -> io::Result<Vec<Vec<char>>> {
    let contents = fs::read_to_string("./src/input")?;

    let grid: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    Ok(grid)
}

fn is_tree(grid: &[Vec<char>], x: usize, y: usize) -> bool {
    grid.get(y).and_then(|row| row.get(x)) == Some(&'#')
}

fn main() -> io::Result<()> {
    let grid = read_grid()?;

    let mut result = 0;

    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);

    for (y, row) in grid.iter().enumerate() {
        for (x, _col) in row.iter().enumerate() {
            let mut n = 1;

            while x + n < width && y + n < height {
                let corners = [(x, y), (x + n, y), (x + n, y + n), (x, y + n)];

                if corners.into_iter().all(|(x, y)| is_tree(&grid, x, y)) {
                    result += 1;
                }

                let mut rotations = 1;
                while rotations <= x && y + n + rotations < height {
                    let corners = [
                        (x, y),
                        (x + n, y + rotations),
                        (x + n - rotations, y + n + rotations),
                        (x - rotations, y + n),
                    ];

                    if corners.into_iter().all(|(x, y)| is_tree(&grid, x, y)) {
                        result += 1;
                    }
                    rotations += 1;
                }
                n += 1;
            }
        }
    }

    println!("{}", result);
    Ok(())
}
