pub mod ascii;
pub mod cli;
pub mod image;
pub mod term;

pub fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    cli::run(&args)
}
