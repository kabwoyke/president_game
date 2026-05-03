use std::io;
use std::cmp::Ordering;
fn main() {
    let answer = "Jomo";

    loop {
    let mut guess = String::new();
    println!("Enter Guess: ");
    io::stdin().read_line(&mut guess).expect("Failed to readline"); 

    let answer = answer.parse().expect("Failed to parse");

    match guess.cmp(&answer) {
        Ordering::Equal => println!("Correct!"),
        Ordering::Greater => println!("Incorrect"),
        Ordering::Less => println!("incorrect"),
    }    
    }
    
}
