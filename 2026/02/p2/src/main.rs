use std::fs;
use std::io;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> io::Result<()> {
    let contents = fs::read_to_string("./src/input")?;
    let mut chars: Vec<char> = contents.trim().chars().collect();

    chars.sort_by_key(|&c| {
        let group = match c {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => 6,
        };
        (group, c)
    });

    let mut result = 0;
    let mut curr = 0;

    for c in chars {
        let dest = WAYPOINTS.iter().position(|&x| x == c).expect("bad input") as i32;

        let distance = (dest - curr - 1).rem_euclid(WAYPOINTS.len() as i32) + 1;

        curr = dest;
        result += distance;
    }
    println!("{result}");

    Ok(())
}
