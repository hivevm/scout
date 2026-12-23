//! The binary of the server. It has one command yet, which makes a token
//! (API-rest-on-axum-with-tokens §10):
//!
//! ```text
//! scout token create <role> <name> --database <path>
//! ```
//!
//! It prints the token's secret once to standard output, and nothing else. It creates the database
//! where none exists at the path, so a mistyped path gives a token of a new database; the usage
//! line says so. The command that serves follows with the run.

use std::path::PathBuf;
use std::process::ExitCode;

use app::{App, Config};
use core_app::Role;

const USAGE: &str = "usage: scout token create <read|operate|administer> <name> --database <path> \
                     (creates the database where none exists)";

fn run(args: &[String]) -> Result<String, String> {
    let [token, create, role, name, flag, database] = args else {
        return Err(USAGE.into());
    };
    if token != "token" || create != "create" || flag != "--database" {
        return Err(USAGE.into());
    }
    let role = Role::named(role).ok_or(USAGE)?;
    let app = App::open(&Config::new(PathBuf::from(database))).map_err(|e| e.to_string())?;
    let secret = app.create_token(name, role).map_err(|e| e.to_string())?;
    Ok(secret.expose().to_owned())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(secret) => {
            println!("{secret}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("scout: {error}");
            ExitCode::FAILURE
        }
    }
}
