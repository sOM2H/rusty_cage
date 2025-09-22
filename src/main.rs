mod tasks;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "RakeRs", about = "Rust-based task runner (like rake)")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    BuildImages,
    RunCode,
    CompileRunCode
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::BuildImages => {
            match tasks::build_images::run().await {
                Ok(_result) => println!("✅ Images builded successuly"),
                Err(err) => eprintln!("❌ Something went wrong: {:?}", err)
            }
        },
        Commands::RunCode => {
            match tasks::run_code::run().await {
                Ok(_result) => println!("✅ Done"),
                Err(err) => eprintln!("❌ Something went wrong: {:?}", err)
            }
        },
        Commands::CompileRunCode => {
            match tasks::compile_run_code::run().await {
                Ok(_result) => println!("✅ Done"),
                Err(err) => eprintln!("❌ Something went wrong: {:?}", err)
            }
        }
    }
}
