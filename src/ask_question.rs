// Libraries
use colored::Colorize;
use std::io::{self, Write, stdout};
// Modules
use crate::periodic_table::Element;
// A function that asks the question and matches the answer
#[derive(PartialEq)]
pub enum Answer {
    Correct,
    Wrong
}
pub fn ask_question(ques: Element) -> Answer{
    let random_que = rand::random_range(0..=2);
    let mut correct_answer = String::new();
    match random_que {
        // Ask Valency
        0 => {
            println!("What is the valency of {}?", ques.name);
        correct_answer = ques.valency.to_string();
        },
        // Ask atomic number
        1 => {
            println!("What is the atomic number of {}?", ques.name);
        correct_answer = ques.atomic_number.to_string();
        },
        2 => {
            println!("What is the symbol of {}?", ques.name);
        correct_answer = ques.symbol;
        },
        _ => println!("Error getting question")
    }
    let mut answer_type: Answer = Answer::Wrong;
    print!(">> ");
    stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read answer");
    let input = input.trim().to_string();

    //Check is the anser is correct
    if input == correct_answer{
        answer_type = Answer::Correct;
    }else {
        println!("Correct Answer was: {}", correct_answer.blue().bold());
    }
    return answer_type;
}
