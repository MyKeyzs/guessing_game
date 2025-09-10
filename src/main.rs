use std::io; // standard library
use rand::Rng; // RandomNumberGenerator library
use std::cmp::Ordering; //Ordering type is another enum and has the variants Less, Greater, and Equal. These are the three outcomes that are possible when you compare two values.

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=10);

  //println!("The secret number is: {secret_number}");
  loop{
      println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    /*The trim method on a String instance will eliminate any whitespace at the beginning and end,
       which we must do before we can convert the string to a u32, which can only contain numerical data */
    let guess: u32 = match guess.trim().parse(){
        Ok(num) => num,
        Err(_) => continue,
    };
     

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small."),
        Ordering::Greater => println!("Too big."),
        Ordering::Equal => {
            println!("You win!");
            break; // end program
        }
    }
  }   
}
