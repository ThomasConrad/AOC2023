use std::{cmp::Reverse, collections::HashSet, error::Error, fs::read};

const COLS: [u8; 256] = {
    let mut table = [0u8; 256];
    table[b'r' as usize] = 0;
    table[b'o' as usize] = 1;
    table[b'y' as usize] = 2;
    table[b'g' as usize] = 3;
    table[b'b' as usize] = 4;
    table[b'v' as usize] = 5;
    table
};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read("src/bin/day02/input.txt")?;
    println!("{} {}", part1(&input), part2(&input));
    Ok(())
}

fn part1(input: &[u8]) -> u32 {
    input
        .iter()
        .fold((b'r', 0u32), |(last, len), &next| {
            let dist = (COLS[next as usize] + 5 - COLS[last as usize]) % 6 + 1;
            (next, len + dist as u32)
        })
        .1
}

fn part2(input: &[u8]) -> u32 {
    let unique: HashSet<_> = input.iter().copied().collect();
    let mut nodes: Vec<_> = unique.into_iter().collect();
    nodes.sort_by_key(|&color| Reverse((COLS[color as usize] as i32 - 1).rem_euclid(6)));

    (input.len() - nodes.len()) as u32 * 6 + part1(&nodes)
}
