use kernel::Kernel;
use std::io::{self, Read, Write};

fn main() {
    let seed = std::env::var("CORE_SEED").unwrap_or_else(|_| "layer-1-demo-seed".into());
    let mut kernel = Kernel::boot(seed.as_bytes());
    let mut out = io::stdout().lock();
    writeln!(out, "{}", kernel.boot_record()).expect("stdout");
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("stdin");
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        writeln!(out, "{}", kernel.dispatch_json(line)).expect("stdout");
    }
}
