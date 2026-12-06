use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::read_to_string,
};

use crate::Type::{Ground, Tree};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("src/bin/day03/input.txt")?;

    let grid = parse(&input);

    println!("{} {}", part1(&grid), part2(&grid));
    Ok(())
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Type {
    Tree,
    Ground,
}

#[derive(Debug, Hash, PartialEq, Eq)]
struct Rect {
    top_left: [i32; 2],
    bot_right: [i32; 2],
}

impl Rect {
    fn is_square(&self) -> bool {
        self.bot_right[0] - self.top_left[0] == self.bot_right[1] - self.top_left[1]
    }
}

fn parse(input: &str) -> Vec<Vec<Type>> {
    input
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| if c == '.' { Ground } else { Tree })
                .collect()
        })
        .collect()
}

fn part1(grid: &Vec<Vec<Type>>) -> u32 {
    //must count Rects, so lets go through each and find trees and then search for others
    let mut rects: HashSet<Rect> = HashSet::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, v) in row.iter().enumerate() {
            if *v == Tree {
                //now we search right and down and left

                //scan right
                for x2 in x + 1..row.len() {
                    if grid[y][x2] == Tree {
                        //scan down
                        for y2 in y + 1..grid.len() {
                            if grid[y2][x2] == Tree {
                                //last one!!!
                                if grid[y2][x] == Tree {
                                    //we got it!
                                    rects.insert(Rect {
                                        top_left: [x as i32, y as i32],
                                        bot_right: [x2 as i32, y2 as i32],
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    rects.iter().filter(|r| r.is_square()).count() as u32
}

fn part2(grid: &Vec<Vec<Type>>) -> u32 {
    // here we just scan hardcore
    //assume kinda sparse

    let mut squares: HashSet<Rect> = HashSet::new();
    let mut coords = HashSet::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, v) in row.iter().enumerate() {
            if *v == Tree {
                coords.insert([x as i32, y as i32]);
            }
        }
    }
    for (y, row) in grid.iter().enumerate() {
        for (x, v) in row.iter().enumerate() {
            if *v == Tree {
                //we check the possible other places IG
                for x2 in x + 1..row.len() {
                    for y2 in y..grid.len() {
                        if coords.contains(&[x2 as i32, y2 as i32]) {
                            // check the two others
                            let dx = (x2 - x) as i32;
                            let dy = (y2 - y) as i32;
                            if coords.contains(&[x2 as i32 - dy, y2 as i32 + dx])
                                && coords.contains(&[x as i32 - dy, y as i32 + dx])
                            {
                                squares.insert(Rect {
                                    top_left: [x as i32, y as i32],
                                    bot_right: [x2 as i32 - dy, y2 as i32 + dx],
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    squares.len() as u32
}
