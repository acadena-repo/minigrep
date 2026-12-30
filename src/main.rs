use std::env;
use std::fs;
use std::process;
use std::error::Error;
use minigrep::search;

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

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(config.filename)?;
    for line in search(&config.query, &content) {
        println!("{line}");
    }
    Ok(())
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
    
    if let Err(e) = run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
