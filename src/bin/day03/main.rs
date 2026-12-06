use std::{error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("src/bin/day03/input.txt")?;

    let grid = parse(&input);

    println!("{} {}", part1(&grid), part2(&grid));
    Ok(())
}

#[derive(PartialEq, Eq)]
enum Tile {
    Tree,
    Ground,
}

fn parse(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|tile| {
                    if tile == '.' {
                        Tile::Ground
                    } else {
                        Tile::Tree
                    }
                })
                .collect()
        })
        .collect()
}

fn part1(grid: &[Vec<Tile>]) -> u32 {
    let mut squares = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if *tile != Tile::Tree {
                continue;
            }

            for side in 1..(row.len() - x).min(grid.len() - y) {
                let right = x + side;
                let bottom = &grid[y + side];
                if row[right] == Tile::Tree
                    && bottom.get(x) == Some(&Tile::Tree)
                    && bottom.get(right) == Some(&Tile::Tree)
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(grid: &[Vec<Tile>]) -> u32 {
    let mut trees = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if *tile == Tile::Tree {
                trees.push((x as i32, y as i32));
            }
        }
    }

    let mut squares = 0;
    for (index, &(x, y)) in trees.iter().enumerate() {
        for &(right_x, right_y) in &trees[index + 1..] {
            let dx = right_x - x;
            let dy = right_y - y;
            if dx > 0
                && has_tree(grid, x - dy, y + dx)
                && has_tree(grid, right_x - dy, right_y + dx)
            {
                squares += 1;
            }
        }
    }
    squares
}

fn has_tree(grid: &[Vec<Tile>], x: i32, y: i32) -> bool {
    grid.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&Tile::Tree)
}
