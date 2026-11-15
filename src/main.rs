use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "aegisdrive", version, about = "Cross-platform secure storage")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Prepare to encrypt a file (encryption is not implemented yet).
    Encrypt {
        /// Path to the file to encrypt.
        file_path: PathBuf,
    },
    /// Prepare to decrypt an AegisDrive container (decryption is not implemented yet).
    Decrypt {
        /// Path to the AegisDrive container.
        container_path: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Encrypt { file_path } => {
            if !file_path.is_file() {
                eprintln!(
                    "Error: '{}' does not exist or is not a file.",
                    file_path.display()
                );
                std::process::exit(1);
            }

            println!("Encryption is not implemented yet.");
            println!("Requested file: {}", file_path.display());
        }
        Command::Decrypt { container_path } => {
            if !container_path.is_file() {
                eprintln!(
                    "Error: '{}' does not exist or is not a file.",
                    container_path.display()
                );
                std::process::exit(1);
            }

            println!("Decryption is not implemented yet.");
            println!("Requested container: {}", container_path.display());
        }
    }
}
