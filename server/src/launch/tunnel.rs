use std::ffi::OsStr;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::thread;

use crate::coordinate::Coordinate;

const QUICK_TUNNEL_DOMAIN: &str = ".trycloudflare.com";
const TUNNEL_PROGRAM: &str = "cloudflared";

pub fn tunnel_address_in(line: &str) -> Option<String> {
    line.split_whitespace()
        .find(|word| word.starts_with("https://") && word.ends_with(QUICK_TUNNEL_DOMAIN))
        .map(str::to_string)
}

pub fn open_tunnel(coordinate: &Coordinate, port: u16) -> Result<Child, String> {
    open_tunnel_with(TUNNEL_PROGRAM, coordinate, port)
}

pub fn open_tunnel_with(
    program: impl AsRef<OsStr>,
    coordinate: &Coordinate,
    port: u16,
) -> Result<Child, String> {
    let mut tunnel = Command::new(program)
        .args(["tunnel", "--no-autoupdate", "--url", &format!("http://localhost:{port}")])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "--tunnel needs cloudflared. Install it (Windows: winget install --id Cloudflare.cloudflared, Mac: brew install cloudflared) and try again.".to_string())?;
    let output = tunnel.stderr.take().ok_or("cloudflared gave no output")?;
    coordinate.tunnel_opening();
    let coordinate = coordinate.clone();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(address) = tunnel_address_in(&line) {
                println!("Public address for Grok and other web agents: {address}/mcp/<your key>");
                println!("(Copy it with your key from People & agents.)");
                coordinate.set_public_address(address);
            }
        }
        coordinate.tunnel_stopped();
    });
    Ok(tunnel)
}
