use std::{collections::HashMap, error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("src/bin/day01/input.txt")?;

    let mut counts = HashMap::new();
    input.lines().for_each(|ln| {
        counts
            .entry(ln.parse::<u32>().unwrap())
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });
    let mut nodes = counts.into_iter().collect::<Vec<(_, _)>>();
    nodes.sort_by_key(|a| a.1);
    let part1 = nodes
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, (_key, _)| acc * _key);

    let part2 = nodes
        .iter()
        .take(3)
        .fold(1, |acc, (_key, _)| acc * _key);
    println!("{} {}", part1, part2);
    Ok(())
}
