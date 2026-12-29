use std::env;
use std::fs;
use std::process;

struct Config {
    query: String,
    filename: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }
        let query = String::from(&args[1]);
        let filename = String::from(&args[2]);
        Ok(Config{query, filename})
    }
    
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for '{}'", config.query);
    println!("In file '{}'", config.filename);
    println!("========================================");
    let content = fs::read_to_string(config.filename).expect("Something went wrong reading the file");
    println!("With content:\n{content}");
}
