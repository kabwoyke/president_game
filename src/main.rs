use std::io;
fn main() {
    let answer = String::from("Jomo");

    loop {
    let mut guess = String::new();
    println!("Enter Guess: ");
    io::stdin().read_line(&mut guess).expect("Failed to readline"); 

    let guess:String = guess.trim().parse().expect("Failed to parse");

    if guess == answer {
        println!("You won!!");
        break;

    } else {

        println!("Try Again");
        continue;
        
    }

   
    }
    
}
