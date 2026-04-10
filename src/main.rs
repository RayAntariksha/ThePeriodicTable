// Libraries
use std::{io::{self, Result, Write, stdout}, ops::Range};
use rand::{self, random};

use crate::periodic_table::element;

// Modules
mod periodic_table;
fn main() -> Result<()> {
    println!("Welcome to the periodic table memorization challange!");
    print!("Enter a number upto which the periodic table would be practiced: ");
    stdout().flush()?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Error reading input");
    let range_cap : u32 = input.trim().parse().unwrap();
    loop {

        let anser_type = ask_question(random_question(range_cap));
        if anser_type == answer::Correct {
            println!("===========CORRECT===========");
        }else {
            println!("============WRONG============");
        }
    }
    Ok(())
}
// A function that provides random question from the database.
fn random_question(range_cap: u32) -> element{
    let database = periodic_table::periodic_table();
    let random_number = rand::random_range(0..range_cap);
    let ques = database[random_number as usize].clone();
    return ques;
}

// A function that asks the question and matches the answer
#[derive(PartialEq)]
enum answer {
    Correct,
    Wrong
}
fn ask_question(ques: element) -> answer{
    let random_que = rand::random_range(0..=1);
    let mut correct_answer = 0;
    match random_que {
        // Ask Valency
        0 => {
            println!("What is the valency of {}?", ques.name);
        correct_answer = ques.valency;
        },
        // Ask atomic number
        1 => {
            println!("What is the atomic number of {}?", ques.name);
        correct_answer = ques.atomic_number;
        },
        _ => println!("Error getting question")
    }
    let mut answer_type: answer = answer::Wrong;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read answer");
    let input: u32 = input.trim().parse().unwrap();

    //Check is the anser is correct
    if input == correct_answer{
        answer_type = answer::Correct;
    }
    return answer_type;
}
