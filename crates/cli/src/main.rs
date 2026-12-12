use aoc_core::{FileStorage, Task, solutions_registry};
use aoc_solutions as _;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    #[clap(name = "run")]
    Run { year: u16, day: u8 },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Run { year, day }) => {
            let registry = solutions_registry();
            let solution = registry.get(*year, *day);

            if solution.is_none() {
                eprintln!("Solution for year:{}, day:{} was not found", *year, *day);
                std::process::exit(1);
            }

            let storage = FileStorage::new("./var/");
            let results = Task::new(solution.unwrap(), &storage).solve();

            for r in results {
                println!(
                    "Answer: {} computed in {:?}",
                    r.computation_result.unwrap(),
                    r.computation_duration.unwrap()
                );
            }
        }
        None => println!("No command provided"),
    }
}
