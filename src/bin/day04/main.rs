use std::{error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("src/bin/day04/input.txt")?;

    let barcodes: Vec<_> = input.lines().map(str::as_bytes).collect();
    println!("{} {}", part1(&barcodes), part2(&barcodes));
    Ok(())
}

fn part1(barcodes: &[&[u8]]) -> u32 {
    barcodes.iter().map(|&code| instructions(code)).sum()
}

fn part2(barcodes: &[&[u8]]) -> u32 {
    instructions(&barcodes.concat())
}

fn instructions(code: &[u8]) -> u32 {
    // Unknown ends do not constrain the period.
    let known = |&color: &u8| color != b'?';
    let Some(first) = code.iter().position(known) else {
        return 1;
    };
    let last = code.iter().rposition(known).unwrap();
    let code = &code[first..=last];

    'candidate: for period in 1..code.len() {
        let mut pattern = code[..period].to_vec();
        for chunk in code[period..].chunks(period) {
            for (slot, &color) in pattern.iter_mut().zip(chunk) {
                if color == b'?' {
                    continue;
                }
                if *slot == b'?' {
                    *slot = color;
                } else if *slot != color {
                    continue 'candidate;
                }
            }
        }
        return period as u32;
    }
    code.len() as u32
}
