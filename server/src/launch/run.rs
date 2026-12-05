use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use super::command_line::{Command, StartOptions};
use super::tunnel::open_tunnel;
use crate::app::router_for;
use crate::backup::nightly::nightly_copies_folder;
use crate::coordinate::Coordinate;
use crate::event_log::output::keep_standard_output_for_mcp;
use crate::mcp::stdio::serve_stdio;
use crate::platform::clock::SystemClock;
use crate::platform::database::Database;
use crate::platform::location::{DatabaseLocation, location_from_environment};

const REMINDER_CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60);

pub async fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Version => {
            println!("coordinate {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Mcp { key, data_folder } => {
            keep_standard_output_for_mcp();
            let coordinate = start_coordinate(open_database(&data_folder).await?).await?;
            let input = tokio::io::BufReader::new(tokio::io::stdin());
            serve_stdio(&coordinate, &key, input, tokio::io::stdout())
                .await
                .map_err(|problem| problem.to_string())
        }
        Command::Start(options) => start(options).await,
    }
}

pub fn home_folder() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

async fn start(options: StartOptions) -> Result<(), String> {
    let database = open_database(&options.data_folder).await?;
    let listening_on = if options.is_shared_on_network {
        [0, 0, 0, 0]
    } else {
        [127, 0, 0, 1]
    };
    let address = SocketAddr::from((listening_on, options.port));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|problem| {
            format!(
                "Port {} is busy ({problem}). Try: coordinate --port {}",
                options.port,
                options.port + 1
            )
        })?;
    let dashboard_address = format!("http://localhost:{}", options.port);
    println!("Coordinate is running at {dashboard_address}");
    println!("Agents connect to {dashboard_address}/mcp. Press Ctrl+C to stop.");
    if options.is_shared_on_network {
        println!(
            "Shared on your home network: others open http://<this computer's name or address>:{}",
            options.port
        );
    }
    if options.opens_browser {
        open_in_browser(&dashboard_address);
    }
    let coordinate = start_coordinate(database).await?;
    let copies_folder = location_from_environment(&options.data_folder)
        .ok()
        .as_ref()
        .and_then(nightly_copies_folder);
    keep_up_with_the_clock(coordinate.clone(), copies_folder);
    let _tunnel = if options.opens_tunnel {
        Some(open_tunnel(&coordinate, options.port)?)
    } else {
        None
    };
    axum::serve(
        listener,
        router_for(coordinate).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .map_err(|problem| problem.to_string())
}

fn keep_up_with_the_clock(coordinate: Coordinate, copies_folder: Option<PathBuf>) {
    tokio::spawn(async move {
        let mut every_minute = tokio::time::interval(REMINDER_CHECK_INTERVAL);
        loop {
            every_minute.tick().await;
            coordinate.send_due_reminders_or_say_why().await;
            if let Some(folder) = &copies_folder
                && let Err(problem) = coordinate.save_nightly_copy(folder).await
            {
                eprintln!("{problem}");
            }
        }
    });
}

async fn start_coordinate(database: Database) -> Result<Coordinate, String> {
    Coordinate::start(database, SystemClock)
        .await
        .map_err(|problem| problem.to_string())
}

async fn open_database(data_folder: &Path) -> Result<Database, String> {
    let location = location_from_environment(data_folder)?;
    if let DatabaseLocation::LocalFile(_) = location {
        fs::create_dir_all(data_folder)
            .map_err(|problem| format!("Can't create {}: {problem}", data_folder.display()))?;
    }
    Database::open(&location)
        .await
        .map_err(|problem| problem.to_string())
}

fn open_in_browser(address: &str) {
    let launched = if cfg!(target_os = "windows") {
        Process::new("cmd")
            .args(["/C", "start", "", address])
            .spawn()
    } else if cfg!(target_os = "macos") {
        Process::new("open").arg(address).spawn()
    } else {
        Process::new("xdg-open").arg(address).spawn()
    };
    if launched.is_err() {
        println!("Open {address} in your browser.");
    }
}
