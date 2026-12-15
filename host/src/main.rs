use core_host::Host;
use std::io::{self, BufRead, Write};

fn main() {
    let handshake = match handshake_arg() {
        Ok(code) => code,
        Err(detail) => {
            eprintln!("{detail}");
            std::process::exit(2);
        }
    };
    let host = match Host::boot(handshake) {
        Ok(host) => host,
        Err(detail) => {
            eprintln!("{detail}");
            std::process::exit(1);
        }
    };
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{}", host.boot_line());
    for line in io::stdin().lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let _ = writeln!(out, "{}", host.handle(&line));
    }
}

fn handshake_arg() -> Result<i64, String> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => Ok(1),
        Some("--handshake") => match args.next().as_deref() {
            Some("0") => Ok(0),
            Some("1") => Ok(1),
            _ => Err("usage: core-host [--handshake 0|1]".to_string()),
        },
        _ => Err("usage: core-host [--handshake 0|1]".to_string()),
    }
}
