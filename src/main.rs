use std::env;
use std::fs;

struct Config {
    query: String,
    filename: String,
}

impl Config {
    fn new(args: &[String]) -> Self {
        let query = String::from(&args[1]);
        let filename = String::from(&args[2]);
        Config{query, filename}
    }
    
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args);

    println!("Searching for '{}'", config.query);
    println!("In file '{}'", config.filename);
    println!("========================================");
    let content = fs::read_to_string(config.filename).expect("Something went wrong reading the file");
    println!("With content:\n{content}");
}
