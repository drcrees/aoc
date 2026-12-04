use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn process_barcodes(filename: &str) -> io::Result<i32> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut result = 0;
    for line in reader.lines() {
        let line = line?;

        let barcode: &[u8] = line.trim().as_bytes();
        result += find_shortest(barcode);
    }

    Ok(result)
}

fn find_shortest(barcode: &[u8]) -> i32 {
    for length in 1..=barcode.len() {
        let mut instructions = vec![None; length];
        let mut matches = true;

        for (i, &color) in barcode.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = &mut instructions[i % length];
            if slot.is_some_and(|existing| existing != color) {
                matches = false;
                break;
            }
            *slot = Some(color);
        }
        if matches {
            return length as i32;
        }
    }

    1
}

fn main() -> io::Result<()> {
    println!("{}", process_barcodes("./src/input")?);
    Ok(())
}
