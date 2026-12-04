use std::fs;
use std::io;

fn process_barcodes(filename: &str) -> io::Result<i32> {
    let contents = fs::read_to_string(filename)?;
    let barcode: String = contents.lines().collect();

    let mut result = 0;
    result += find_shortest(barcode.as_bytes());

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
