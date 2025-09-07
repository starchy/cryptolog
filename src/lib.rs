use clap::{App, Arg};
use std::error::Error;

#[derive(Debug)]
pub struct Config {
    input: String,
    fields: Vec<i32>,
    output: String,
    comand: String,
    saltfile: String,
    json: bool,
    delimiter: String,
}

pub fn get_args() -> Result<T, Box<dyn Error>> {
    let matches = App::new("cryptolog")
        .version("0.1.0")
        .author("Starchy Grant <starchy@eff.org>")
        .about("A log filter that reads from standard input and writes to either a file or the standard input of another program. The filter takes a given field(s) or token(s), often the IP address, and encrypts it, throwing away the key.")
        .arg(
            Arg::with_name("input")
            .value_name("INPUT")
            .help("File to read from, or STDIN")
            .default_value("-"),
        )
        .arg(

        )
}
