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
    print!("Enter a number upto which the periodic table would be practiced >> ");
    stdout().flush()?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Error reading input");
    let range_cap : u32 = input.trim().parse().unwrap();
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

