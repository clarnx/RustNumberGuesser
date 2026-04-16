// number guessing game — super small, for class
// i am still getting used to rust so i kept this flat and easy to read

use rand::Rng;
use std::io::{self, Write};

// top of the range (i did not want to mess with user-chosen ranges yet)
const TOP_NUMBER: i32 = 100;

// how many real guesses you get (after you type a valid number)
const MAX_GUESSES: u32 = 10;

// picks one random int from 1 through TOP_NUMBER
fn secret_number() -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(1..=TOP_NUMBER)
}

// grabs a line from the keyboard and tries to parse it
// if someone types letters we just show an error and let them try again
fn read_guess_from_keyboard() -> Result<i32, String> {
    let mut line = String::new();

    match io::stdin().read_line(&mut line) {
        Ok(_) => {}
        Err(_) => return Err(String::from("could not read line")),
    }

    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(String::from("you did not type anything"));
    }

    match trimmed.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(String::from("that needs to be a whole number")),
    }
}

// prints too low / too high / win message
// returns true if the guess matched the secret
fn check_guess(secret: i32, guess: i32) -> bool {
    if guess < secret {
        println!("too low");
        false
    } else if guess > secret {
        println!("too high");
        false
    } else {
        println!("correct");
        true
    }
}

// prints everything you already guessed (vec is borrowed, not moved)
fn show_past_guesses(guesses: &Vec<i32>) {
    if guesses.is_empty() {
        println!("(no guesses yet)");
        return;
    }

    print!("your guesses so far: ");
    let mut first = true;
    for n in guesses {
        if !first {
            print!(", ");
        }
        print!("{}", n);
        first = false;
    }
    println!();
}

// little helper so i remember to flush after print!
fn flush_stdout() {
    let _ = io::stdout().flush();
}

// entry point
fn main() {
    println!();
    println!("guess my number (1 to {})", TOP_NUMBER);
    println!("you get {} tries after you enter valid guesses", MAX_GUESSES);
    println!();

    let answer = secret_number();
    let mut guesses: Vec<i32> = Vec::new();
    let mut tries_used: u32 = 0;

    while tries_used < MAX_GUESSES {
        print!("type a guess: ");
        flush_stdout();

        let guess = match read_guess_from_keyboard() {
            Ok(num) => num,
            Err(msg) => {
                println!("{}", msg);
                continue;
            }
        };

        if guess < 1 || guess > TOP_NUMBER {
            println!("please stay between 1 and {}", TOP_NUMBER);
            continue;
        }

        guesses.push(guess);
        tries_used = tries_used + 1;

        let won = check_guess(answer, guess);
        if won {
            println!();
            println!("nice, you won.");
            println!("it took {} good guesses", guesses.len());
            show_past_guesses(&guesses);
            return;
        }

        if tries_used < MAX_GUESSES {
            println!("tries left: {}", MAX_GUESSES - tries_used);
            show_past_guesses(&guesses);
            println!();
        }
    }

    println!();
    println!("out of tries. the number was {}", answer);
    show_past_guesses(&guesses);
}
