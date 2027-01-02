use std::env;
mod filesystem;
mod formatter;
mod install;
mod system;
mod text;
mod utilities;

/// Discription : Command Line Tool Functionlity.
fn main() {
    let args: Vec<String> = env::args_os()
        .map(|arg| {
            arg.into_string().unwrap_or_else(|_| {
                eprintln!("CLI arguments must be valid Unicode.");
                std::process::exit(64);
            })
        })
        .collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "-h" | "--help" => utilities::help(),
            "-v" | "--version" => utilities::version(),
            "-f" | "format" => utilities::format(&args[2..]),
            "install" => install::run(&args[2..]),
            "-r" | "--repl" => utilities::repl(),
            argument if argument.starts_with('-') => {
                eprintln!("Unknown option '{argument}'. Run `vedic --help` for usage.");
                std::process::exit(64);
            }
            path => utilities::run_file(path),
        }
    } else {
        utilities::help();
    }
}
