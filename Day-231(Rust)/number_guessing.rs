use std::io;

fn main() {
    let secret_number = 7;

    println!("===== NUMBER GUESSING GAME =====");
    println!("Guess a number between 1 and 10");

    loop {
        let mut guess = String::new();

        println!("\nEnter your guess:");

        io::stdin()
            .read_line(&mut guess)
            .expect("Input error");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid integer!");
                continue;
            }
        };

        if guess < 1 || guess > 10 {
            println!("Enter a number between 1 and 10!");
            continue;
        }

        if guess < secret_number {
            println!("Too low! Try again.");
        } else if guess > secret_number {
            println!("Too high! Try again.");
        } else {
            println!("Congratulations! You guessed correctly.");
            break;
        }
    }
}