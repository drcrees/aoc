use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn count_lines(filename: &str) -> io::Result<HashMap<String, i32>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut counts = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        *counts.entry(line).or_insert(0) += 1;
    }

    Ok(counts)
}

fn main() -> io::Result<()> {
    let counts = count_lines("./src/input")?;

    let mut sorted_counts: Vec<(String, i32)> = counts.into_iter().collect();
    sorted_counts.sort_by(|a, b| a.1.cmp(&b.1));

    let mut result = 1;
    for (line, _count) in sorted_counts.into_iter().take(3) {
        result = result * line.parse::<i32>().unwrap();
    }

    println!("{result}");
    Ok(())
}
