use std::{env, fs, fs::File, io::Read};
pub struct minigrep_file<'a> {
    pub word_to_search: &'a String,
    pub file_location: &'a String,
}

pub fn parse_config<'a>(args: &'a Vec<String>) -> (&'a String, &'a String) {
    if args.len() < 3 {
        panic!("Not enough arguments provided!");
    };
    (&args[1], &args[0])
}

impl<'a> minigrep_file<'a> {
    pub fn new(args: &'a Vec<String>) -> Self{
        let (word_to_search, file_location) = parse_config(args);
        Self {
            word_to_search,
            file_location,
        }

    }

    pub fn build(args: &'a Vec<String>) -> Result<Self, &'a str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        let (word_to_search, file_location) = parse_config(args);
        Ok(Self {
            word_to_search,
            file_location,
        })
    }
    pub fn if_file_exist(&self) -> bool {
        File::open(&self.file_location).is_ok()
    }
    pub fn if_word_exist(&self) -> bool {
        let content = fs::read_to_string(&self.file_location).expect("Error reading file, check if file exists first!");
        if content.contains(self.word_to_search) {
            true
        }
        else {
            false
        }
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    unimplemented!();
}