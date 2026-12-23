//! The binary of the server. It has two commands yet:
//!
//! ```text
//! scout token create <role> <name> --database <path>
//! scout key create <path>
//! ```
//!
//! The first makes a token (API-rest-on-axum-with-tokens §10). It prints the token's secret once
//! to standard output, and nothing else. It creates the database where none exists at the path,
//! so a mistyped path gives a token of a new database; the usage line says so.
//!
//! The second makes the key file the credentials are sealed under: 32 random bytes in a new file
//! of mode 0600 (SEC-credentials-sealed-in-sqlite §3). It refuses a path that exists, and prints
//! nothing but a reminder to keep the key apart from the database. The command that serves
//! follows with the run.

use std::path::PathBuf;
use std::process::ExitCode;

use core_app::Role;

const USAGE: &str = "usage: scout token create <read|operate|administer> <name> --database <path> \
                     (creates the database where none exists)\n       \
                     scout key create <path> (refuses a path that exists)";

fn run(args: &[String]) -> Result<String, String> {
    match args {
        [key, create, path] if key == "key" && create == "create" => {
            app::create_key(&PathBuf::from(path)).map_err(|e| e.to_string())?;
            Ok(format!(
                "created the key file {path}; back it up apart from the database, since without \
                 it no stored credential opens"
            ))
        }
        [token, create, role, name, flag, database]
            if token == "token" && create == "create" && flag == "--database" =>
        {
            let role = Role::named(role).ok_or(USAGE)?;
            let secret = app::create_token(&PathBuf::from(database), name, role)
                .map_err(|e| e.to_string())?;
            Ok(secret.expose().to_owned())
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("scout: {error}");
            ExitCode::FAILURE
        }
    }
}
