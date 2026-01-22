use rand::Rng;
use std::{cmp::Ordering, io};

fn main() {
    println!("---Guess a Number---");

    let mut rng = rand::rng();
    let random_number = rng.random_range(1..101);

    loop {
        println!("please enter your guess");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read line");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Your Guessed number is {guess}");

        match guess.cmp(&random_number) {
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("too great"),
            Ordering::Equal => {
                println!("yay! you win");
                break;
        },
        }
    }
}
