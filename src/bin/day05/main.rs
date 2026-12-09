use std::{collections::HashSet, error::Error};

#[derive(Debug)]
enum Butns {
    Nill,
    Add(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn press(button: &Butns, curr: &mut u32) {
    match button {
        Butns::Nill => (),
        Butns::Add(num) => *curr = *curr * 10 + num,
        Butns::Mult(num) => *curr *= num,
        Butns::Div(num) => *curr /= num,
        Butns::Replace(from, to) => {
            if *curr == 0 && *from == 0 {
                *curr = *to;
                return;
            }
            let mut start = *curr;
            let mut coll = vec![];
            while start > 0 {
                let mut digit = start % 10;
                if digit == *from {
                    digit = *to;
                }
                start /= 10;
                coll.push(digit);
            }
            *curr = coll.iter().rev().fold(0u32, |init: u32, n| init * 10 + *n);
        }
        Butns::Oct => *curr = to_octal(*curr),
        Butns::Bksp => *curr /= 10,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = [
        Butns::Nill,
        Butns::Add(9),        //1
        Butns::Bksp,          // 2
        Butns::Mult(9),       // 3
        Butns::Div(2),        // 4
        Butns::Mult(5),       // 5
        Butns::Oct,           // 6
        Butns::Replace(1, 9), // 7
        Butns::Replace(0, 2), // 8
        Butns::Add(3),        // 9
    ];

    let mut nums = HashSet::new();

    for button1 in &input {
        for button2 in &input {
            for button3 in &input {
                let mut curr = 0;
                press(button1, &mut curr);
                press(button2, &mut curr);
                press(button3, &mut curr);
                // println!("{:?} {:?} {:?} {}", button1, button2, button3, curr);
                nums.insert(curr);
            }
        }
    }
    println!("{}", nums.iter().sum::<u32>());

    // EVERY POSSIBLE NUMBER!!!
    // we can enmerate every single possible state!

    let mut new = vec![0u16];
    let mut nums = HashSet::<u16>::new();
    nums.insert(0);
    loop {
        let mut new2 = Vec::new();
        for button in &input {
            for num in &new {
                let mut after = *num as u32;
                press(button, &mut after);
                println!("{}", after);
                if after < 10000 && !nums.contains(&{ after as u16 }) {
                    nums.insert(after as u16);
                    new2.push(after as u16);
                }
            }
        }
        if new2.is_empty() {
            break;
        }
        new = new2;
    }
    println!("{}", nums.iter().map(|&n| n as u32).sum::<u32>());

    Ok(())
}

fn to_octal(num: u32) -> u32 {
    if num == 0 {
        return 0;
    }

    let mut num = num;
    let mut octal = String::new();

    while num > 0 {
        let remainder = num % 8;
        octal.push_str(&remainder.to_string());
        num /= 8;
    }

    octal.chars().rev().collect::<String>().parse().unwrap()
}
