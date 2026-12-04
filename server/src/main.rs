use coordinate::launch::command_line::parse_command;
use coordinate::launch::run::{home_folder, run};

#[tokio::main]
async fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match parse_command(&words, home_folder()) {
        Ok(command) => run(command).await,
        Err(message) => Err(message),
    };
    if let Err(message) = outcome {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
