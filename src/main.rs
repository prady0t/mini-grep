use::std::{env, process};
mod utils;
use crate::utils::*; 
fn main() {
    let args: Vec<String> = env::args().collect(); // Check how many arguments are passed if less than 2 then panic
    // let (word_to_search, file_location) = parse_config(&args);
    // let input_info = minigrep_file {
    //     word_to_search,
    //     file_location,
    // }; 
    // let input_info = minigrep_file::new(&args);
    let input_with_care = minigrep_file::build(&args);
    let input_info = input_with_care.unwrap_or_else(|err| {
        println!("{err}");
        process::exit(1);
    });

    if input_info.if_file_exist() {
        if input_info.if_word_exist() {
            println!("Word exists!");
        }
        else {
            println!("Does not exist!");
        }
    }
    else {
        println!("Cant read file");
    }
    // println!("{:#?}", args[1]);
    // for i in args {
    //     println!("{i}");
    // }
    // println!(" {}", args);
}

