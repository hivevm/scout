//! The binary of the server. It has three commands:
//!
//! ```text
//! scout serve --config <path>
//! scout token create <role> <name> --database <path>
//! scout key create <path>
//! ```
//!
//! `token create` makes a token (API-rest-on-axum-with-tokens §10). It prints the token's secret once
//! to standard output, and nothing else. It creates the database where none exists at the path,
//! so a mistyped path gives a token of a new database; the usage line says so.
//!
//! `key create` makes the key file the credentials are sealed under: 32 random bytes in a new file
//! of mode 0600 (SEC-credentials-sealed-in-sqlite §3). It refuses a path that exists, and prints
//! nothing but a reminder to keep the key apart from the database.
//!
//! `serve` serves the API from a configuration file, which `app::ServeConfig` describes, with the
//! collector of SNMP wired in. It prints the address it listens on once it does, and refuses to
//! start, and says why, where the configuration names an address other than loopback without a
//! certificate (API-rest-on-axum-with-tokens §4).

use std::path::PathBuf;
use std::process::ExitCode;

use core_app::Role;

const USAGE: &str = "usage: scout serve --config <path>\n       \
                     scout token create <read|operate|administer> <name> --database <path> \
                     (creates the database where none exists)\n       \
                     scout key create <path> (refuses a path that exists)";

/// What the command prints on standard output, where it prints anything.
fn run(args: &[String]) -> Result<Option<String>, String> {
    match args {
        [serve, flag, path] if serve == "serve" && flag == "--config" => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("the configuration {path} does not read: {e}"))?;
            let config = app::ServeConfig::parse(&text).map_err(|e| e.to_string())?;
            app::serve(&config, |address| {
                println!("listening on {address}");
            })
            .map_err(|e| e.to_string())?;
            Ok(None)
        }
        [key, create, path] if key == "key" && create == "create" => {
            app::create_key(&PathBuf::from(path)).map_err(|e| e.to_string())?;
            Ok(Some(format!(
                "created the key file {path}; back it up apart from the database, since without \
                 it no stored credential opens"
            )))
        }
        [token, create, role, name, flag, database]
            if token == "token" && create == "create" && flag == "--database" =>
        {
            let role = Role::named(role).ok_or(USAGE)?;
            let secret = app::create_token(&PathBuf::from(database), name, role)
                .map_err(|e| e.to_string())?;
            Ok(Some(secret.expose().to_owned()))
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            if let Some(output) = output {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("scout: {error}");
            ExitCode::FAILURE
        }
    }
}
