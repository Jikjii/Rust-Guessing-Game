use std::cmp::Ordering;

use std::io;

use rand::Rng;

// The program will generate a random integer between 1 and 100.
//  It will then prompt the player to enter a guess. After a guess
//  is entered, the program will indicate whether the guess is too
//  low or too high. If the guess is correct, the game will print
//  a congratulatory message and exit.

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    //println!("The secret number is: {secret_number}");

    // Allowing Multiple Guesses with Looping:
    loop {
    println!("Please input your guess.");

    // we create a variable to store the user input, like this:
    // In Rust, variables are immutable by default, meaning once
    //  we give the variable a value, the value wont change. 

    let mut guess = String::new();

    // To obtain user input and then print the result as output,
    //  we need to bring the io input/output library into scope. 

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    //  we want to convert the String the program reads as input 
    // into a number type so we can compare it numerically to the
    //  secret number

    // Previosuly valid
    // let guess: u32 = guess.trim().parse().expect("Please type a number!");

    // Handling Invalid Input:
    let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

    println!("You guessed: {guess}");

    // Comparing the Guess to the Secret Number:

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too Small!"),
        Ordering::Greater => println!("Too Big!"),
        

        // Lets program the game to quit when th
        // user wins by adding a break statement:

        Ordering::Equal => {
            println!("You Win!");
            break;
        }
        

    }

    }
}

// Generating a Secret Number:

