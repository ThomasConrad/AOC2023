use std::{error::Error, fs::read_to_string, iter::zip};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("src/bin/day04/input.txt")?;

    let barcodes = parse(&input);
    println!("{} {}", part1(&barcodes), part2(&barcodes));
    Ok(())
}

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .map(|line| line.chars().map(|b| b.try_into().unwrap()).collect())
        .collect()
}

fn part1(barcodes: &[Vec<u8>]) -> u32 {
    barcodes.iter().map(instructions).sum()
}

fn part2(barcodes: &[Vec<u8>]) -> u32 {
    instructions(&barcodes.concat())
}

fn instructions(code: &Vec<u8>) -> u32 {
    // trim ? in ends
    let mut first = 0;
    let mut last = code.len();
    for (i, c) in code.iter().enumerate() {
        if *c == b'?' { first = i + 1 } else { break }
    }
    for (i, c) in code.iter().enumerate().rev() {
        if *c == b'?' { last = i } else { break }
    }
    if first >= last {
        return 1;
    };

    let trimmed: Vec<u8> = code
        .iter()
        .skip(first)
        .take(last - first)
        .cloned()
        .collect();
    //find repeating pattern
    'outer: for n in 1..=trimmed.len() {
        let mut w0 = trimmed.iter().take(n).cloned().collect::<Vec<_>>();
        for w in trimmed.chunks(n).skip(1) {
            for (source, test) in zip(&mut w0, w) {
                if *test == b'?' {
                    continue;
                }
                if *source == b'?' {
                    *source = *test;
                } else if *source != *test {
                    continue 'outer;
                }
            }
        }
        // this must mean it's a minimal split
        return n as u32;
    }
    trimmed.len() as u32
}
