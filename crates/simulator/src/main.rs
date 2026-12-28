//! The binary of the load test and of the recordings of real devices. It has three commands:
//!
//! ```text
//! simulator serve --devices <n> --first <address> --port <port> --community <c> --seed <s>
//!                  [--endpoints <k>]
//! simulator census --database <path>
//! simulator record --database <path> --origin <text>
//! ```
//!
//! `serve` answers SNMPv2c for the generated network of `simulator::network` until it is killed.
//! `--endpoints`, from 0 to 255 and 0 where it is not given, gives each device that many endpoints
//! and, above 0, a forwarding and a resolution table.
//! Each device has a UDP socket of its own, bound to its loopback address and the one UDP port they
//! all use, and tokio waits on all of them by epoll. A socket per device answers from the address
//! it was asked at without a control message; 50,000 of them need a soft limit of open files above
//! 50,000 (`ulimit -n`), which `scripts/load-test.sh` checks before it starts. It prints one line
//! once every socket is bound.
//!
//! `census` prints the observations a database of the server stores, one line per kind, as
//! `<count> <kind>`, and the total last, as `<count> total`.
//!
//! `record` prints the recording of the observations a database of the server stores, anonymized
//! as `simulator::recording` says, with the origin given; it refuses where what it would print
//! still looks like real data. It opens the database as the server does, which migrates it to the
//! schema of this build, so it is given a copy.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use adapter_snmp::simulator::{Objects, respond};
use adapter_sqlite::{SqliteRepository, SystemClock};
use simulator::recording;

const USAGE: &str = "usage: simulator serve --devices <n> --first <address> --port <port> \
                     --community <community> --seed <seed> [--endpoints <k>]\n       \
                     simulator census --database <path>\n       \
                     simulator record --database <path> --origin <text>";

/// The largest request the agents read; an SNMP request of the adapter is far smaller.
const REQUEST_BYTES: usize = 4_096;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("simulator: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [command, flag, path] if command == "census" && flag == "--database" => census_of(path),
        [command, flag, path, origin_flag, origin]
            if command == "record" && flag == "--database" && origin_flag == "--origin" =>
        {
            record(path, origin)
        }
        [command, rest @ ..] if command == "serve" => {
            let get = |name: &str| -> Result<&str, String> {
                rest.chunks(2)
                    .find(|pair| pair.len() == 2 && pair[0] == name)
                    .map(|pair| pair[1].as_str())
                    .ok_or_else(|| format!("{name} is missing\n{USAGE}"))
            };
            let parse = |name: &str| -> Result<u64, String> {
                get(name)?
                    .parse()
                    .map_err(|_| format!("{name} must be a whole number"))
            };
            let endpoints = match rest.len() {
                10 => 0,
                12 => u8::try_from(parse("--endpoints")?)
                    .map_err(|_| "--endpoints must lie from 0 to 255".to_owned())?,
                _ => return Err(USAGE.into()),
            };
            let count = usize::try_from(parse("--devices")?).map_err(|e| e.to_string())?;
            let first: Ipv4Addr = get("--first")?
                .parse()
                .map_err(|_| "--first must be an IPv4 address".to_owned())?;
            let port = u16::try_from(parse("--port")?)
                .ok()
                .filter(|&p| p != 0)
                .ok_or("--port must be a port")?;
            let community = get("--community")?.as_bytes().to_vec();
            let network = simulator::network(count, first, parse("--seed")?, endpoints)
                .map_err(|e| e.to_string())?;
            serve(network, port, community)
        }
        _ => Err(USAGE.into()),
    }
}

fn census_of(path: &str) -> Result<(), String> {
    let path = Path::new(path);
    if !path.is_file() {
        return Err(format!("no database at {}", path.display()));
    }
    let census = SqliteRepository::open(path, Arc::new(SystemClock))
        .and_then(|repository| repository.census())
        .map_err(|e| e.to_string())?;
    for (kind, count) in &census {
        println!("{count} {kind}");
    }
    println!("{} total", census.values().sum::<u64>());
    Ok(())
}

/// Binds a socket for each device, says so, and answers until the process is killed.
fn serve(network: simulator::Network, port: u16, community: Vec<u8>) -> Result<(), String> {
    let count = network.devices.len();
    let (Some(first), Some(last)) = (
        network.devices.first().map(|d| d.0),
        network.devices.last().map(|d| d.0),
    ) else {
        return Err("--devices must not be zero".into());
    };
    let mut bound = Vec::with_capacity(count);
    for (address, objects) in network.objects() {
        let at = SocketAddr::from((address, port));
        let socket =
            std::net::UdpSocket::bind(at).map_err(|e| format!("{at} does not bind: {e}"))?;
        socket.set_nonblocking(true).map_err(|e| e.to_string())?;
        bound.push((socket, objects));
    }
    let community: Arc<[u8]> = community.into();
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    runtime.block_on(async move {
        let mut tasks = Vec::with_capacity(count);
        for (socket, objects) in bound {
            let socket = tokio::net::UdpSocket::from_std(socket).map_err(|e| e.to_string())?;
            tasks.push(tokio::spawn(answer(socket, community.clone(), objects)));
        }
        println!(
            "serving {count} devices from {first} to {last} on port {port}, stride {}",
            network.stride
        );
        for task in tasks {
            task.await.map_err(|e| e.to_string())??;
        }
        Ok(())
    })
}

/// Answers each request at the socket, until the socket fails.
async fn answer(
    socket: tokio::net::UdpSocket,
    community: Arc<[u8]>,
    objects: Objects,
) -> Result<(), String> {
    let mut buffer = vec![0u8; REQUEST_BYTES];
    loop {
        let (size, from) = socket
            .recv_from(&mut buffer)
            .await
            .map_err(|e| e.to_string())?;
        if let Some(response) = respond(&community, &objects, &buffer[..size]) {
            // A response lost on loopback is the client's to retry, as on a network.
            let _ = socket.send_to(&response, from).await;
        }
    }
}

fn record(path: &str, origin: &str) -> Result<(), String> {
    let path = Path::new(path);
    if !path.is_file() {
        return Err(format!("no database at {}", path.display()));
    }
    let observations = SqliteRepository::open(path, Arc::new(SystemClock))
        .and_then(|repository| repository.every_observation())
        .map_err(|e| e.to_string())?;
    let anonymous = recording::anonymize(&observations).map_err(|e| e.to_string())?;
    let suspicious = recording::suspicious(&anonymous);
    if !suspicious.is_empty() {
        return Err(format!(
            "the recording still looks like real data:\n{}",
            suspicious.join("\n")
        ));
    }
    print!("{}", recording::render(origin, &anonymous));
    Ok(())
}
