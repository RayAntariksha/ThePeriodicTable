// Libraries
use std::io::{self, Result, Write, stdout};
use rand;
use colored::Colorize;

use crate::periodic_table::Element;

// Modules
mod periodic_table;
mod ask_question;

fn main() -> Result<()> {
    // A huge logo to grab attention
    let logo = r#"
 ████████ ██   ██ ███████                               
    ██    ██   ██ ██                                    
    ██    ███████ █████                                 
    ██    ██   ██ ██                                    
    ██    ██   ██ ███████                               
                                                        
 
 ██████  ███████ ██████  ██  ██████  ██████  ██  ██████ 
 ██   ██ ██      ██   ██ ██ ██    ██ ██   ██ ██ ██      
 ██████  █████   ██████  ██ ██    ██ ██   ██ ██ ██      
 ██      ██      ██   ██ ██ ██    ██ ██   ██ ██ ██      
 ██      ███████ ██   ██ ██  ██████  ██████  ██  ██████ 
                                                        
                                                        
 ████████  █████  ██████  ██      ███████               
    ██    ██   ██ ██   ██ ██      ██                    
    ██    ███████ ██████  ██      █████                 
    ██    ██   ██ ██   ██ ██      ██                    
    ██    ██   ██ ██████  ███████ ███████               
                                                        
                                                       
    "#;
    println!("{}", logo);
    println!("| Made by RayAntariksha");
    println!("| Welcome to the periodic table challange!");
    let range_cap: u32;

    loop {
        print!("Enter a number upto which the periodic table would be practiced >> ");
        stdout().flush()?;
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Error reading input");
        let convert_result = convert_input_u32(input.trim());
        match convert_result {
            Ok(num) => {
                range_cap = num;
                break;
            },
            _ => println!("{}",
                "Error converting input to integer. Please enter a valid number".red())
        }

    }

    loop {

        let anser_type = ask_question::ask_question(random_question(range_cap));
        if anser_type == ask_question::Answer::Correct {
            println!("{}", "===================CORRECT==================".green());
        }else {
            println!("{}", "====================WRONG===================".red());
        }
    }
}
// A function that provides random question from the database.
fn random_question(range_cap: u32) -> Element{
    let database = periodic_table::periodic_table();
    let random_number = rand::random_range(0..range_cap);
    let ques = database[random_number as usize].clone();
    return ques;
}
fn convert_input_u32(text: &str) -> std::result::Result<u32, ()> {
    text.trim()
        .parse::<u32>()
        .map_err(|_| ())
}
