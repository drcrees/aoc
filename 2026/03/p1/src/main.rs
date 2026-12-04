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

fn main() -> io::Result<()> {
    let grid = read_grid()?;

    let mut result = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if col.eq(&'#') {
                for (dy, r2) in grid[y + 1..].iter().enumerate() {
                    if r2.get(x).expect("where tree").eq(&'#') {
                        if r2.get(x + dy + 1).is_some_and(|c| c.eq(&'#')) {
                            if row.get(x + dy + 1).is_some_and(|c| c.eq(&'#')) {
                                result += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("{}", result);
    Ok(())
}
