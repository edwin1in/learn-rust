use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100); // random number in the closed interval [1,100]

    loop {
        println!("Please input your guess.");

        /*
            We use "let" statement to create a variable.
            In Rust, variables are inmmutable by default,
            hence we add "mut" before the variable to make
            it mutable.
        */
        let mut guess = String::new(); // mutable string variable

        io::stdin()
            .read_line(&mut guess) //read_line appends input into the string and returns a result value [Ok or Err].
            .expect("Failed to read line"); //If result if read_line is Err crash program and display message

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
