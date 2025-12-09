use std::io;
use std::fs;
use std::{str::FromStr};

struct Dial {
    position:i32
}

impl Dial {
    fn new(init_pos:i32) -> Dial {
        Dial { position: init_pos.rem_euclid(100) }
    }

    fn rotate(&mut self, dm:DialMove) -> i32 {
        self.position += match dm {
            DialMove::Left(amount) => -amount,
            DialMove::Right(amount) => amount
        };
        
        self.position = self.position.rem_euclid(100);
        self.position
    }
}

enum DialMove {
    Left(i32),
    Right(i32)
}

impl FromStr for DialMove {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (direction, amount) = s.split_at(1);
        let Ok(amount) = amount.parse() else { return Err(format!("Could not convert '{amount}' to i32!"))};

        match direction {
            "L" => Ok(DialMove::Left(amount)),
            "R" => Ok(DialMove::Right(amount)),
            _ => Err(format!("Unknown direction passed: {direction}"))
        }
    }
}

fn read_input_file(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

fn main() -> Result<(), String> {
    let mut dial = Dial::new(50);
    let Ok(mut buffer) = read_input_file("input.txt") else { return Err(format!("Could not read file.")) };
    let mut zero_count = 0;

    println!("Starting at {}:", dial.position);
    for token in buffer.split_whitespace() {
        match dial.rotate(token.parse()?) {
            0 => zero_count += 1,
            _ => {}
        };
        println!("> {}:\n D{}, cnt: {}", token, dial.position, zero_count)
    }

    buffer.clear();

    println!("Final #0: {zero_count}");

    Ok(())
}

//? Command-line version
//todo Rewrite it as cmdline argument
// fn main() -> Result<(), String> {
//     let mut dial = Dial::new(50);
//     let mut buffer = String::new();
//     let mut zero_count = 0;

//     'outer: while io::stdin().read_line(&mut buffer).is_ok() {
//         for token in buffer.split_whitespace() {
//             if token == "break" { break 'outer; }
//             match dial.rotate(token.parse()?) {
//                 0 => zero_count += 1,
//                 _ => continue
//             };
//             println!("> Dial: {}, #0: {zero_count}", dial.position)
//         }

//         buffer.clear();
//     }

//     println!("Final #0: {zero_count}");

//     Ok(())
// }

