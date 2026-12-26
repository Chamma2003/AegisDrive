use age::Encryptor;
use age::secrecy::SecretString;
use clap::{Parser, Subcommand};
use std::error::Error;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[derive(Debug, Parser)]
#[command(name = "aegisdrive", version, about = "Cross-platform secure storage")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Encrypt a file into an AegisDrive container.
    Encrypt {
        /// Path to the file to encrypt.
        file_path: PathBuf,
    },
    /// Decrypt an AegisDrive container.
    Decrypt {
        /// Path to the AegisDrive container.
        container_path: PathBuf,
    },
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Command::Encrypt { file_path } => {
            if !file_path.is_file() {
                return Err(
                    format!("'{}' does not exist or is not a file.", file_path.display()).into(),
                );
            }

            let password = rpassword::prompt_password("Create a password: ")?;
            if password.is_empty() {
                return Err("The password cannot be empty.".into());
            }
            let confirmation = rpassword::prompt_password("Type it again: ")?;

            if password != confirmation {
                return Err("The passwords did not match.".into());
            }

            let output_path = encrypt_file(&file_path, SecretString::from(password))?;

            println!("Encrypted file saved as: {}", output_path.display());
            println!("The original file was left unchanged.");
        }
        Command::Decrypt { container_path } => {
            if !container_path.is_file() {
                return Err(format!(
                    "'{}' does not exist or is not a file.",
                    container_path.display()
                )
                .into());
            }

            let password = rpassword::prompt_password("Enter your password: ")?;
            let output_path = decrypt_file(&container_path, SecretString::from(password))?;

            println!("Decrypted file saved as: {}", output_path.display());
            println!("The encrypted container was left unchanged.");
        }
    }

    Ok(())
}

fn encrypt_file(input_path: &Path, password: SecretString) -> Result<PathBuf, Box<dyn Error>> {
    let mut output_name = input_path
        .file_name()
        .ok_or("The input path does not have a file name.")?
        .to_os_string();
    output_name.push(".aegis");

    let output_path = input_path.with_file_name(output_name);

    if output_path.exists() {
        return Err(format!(
            "Output already exists; it was not overwritten: '{}'.",
            output_path.display()
        )
        .into());
    }

    let source_file = File::open(input_path)?;
    let parent = parent_directory(&output_path);
    let mut temporary_file = NamedTempFile::new_in(parent)?;
    let encryptor = Encryptor::with_user_passphrase(password);

    {
        let mut encrypted_writer = encryptor.wrap_output(&mut temporary_file)?;
        let mut source_reader = BufReader::new(source_file);

        io::copy(&mut source_reader, &mut encrypted_writer)?;
        encrypted_writer.finish()?;
    }

    temporary_file
        .persist_noclobber(&output_path)
        .map_err(|error| io::Error::other(error.to_string()))?;

    Ok(output_path)
}

fn decrypt_file(container_path: &Path, password: SecretString) -> Result<PathBuf, Box<dyn Error>> {
    if container_path.extension() != Some(OsStr::new("aegis")) {
        return Err("The container file must end with .aegis.".into());
    }

    let output_path = container_path.with_extension("");

    if output_path.exists() {
        return Err(format!(
            "Output already exists; it was not overwritten: '{}'.",
            output_path.display()
        )
        .into());
    }

    let input_file = File::open(container_path)?;
    let decryptor = age::Decryptor::new(BufReader::new(input_file))?;

    if !decryptor.is_scrypt() {
        return Err("This container was not encrypted with a password.".into());
    }

    let identity = age::scrypt::Identity::new(password);
    let mut decrypted_reader =
        decryptor.decrypt(std::iter::once(&identity as &dyn age::Identity))?;

    let parent = parent_directory(&output_path);
    let mut temporary_file = NamedTempFile::new_in(parent)?;

    io::copy(&mut decrypted_reader, &mut temporary_file)?;

    temporary_file
        .persist_noclobber(&output_path)
        .map_err(|error| io::Error::other(error.to_string()))?;

    Ok(output_path)
}

fn parent_directory(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
