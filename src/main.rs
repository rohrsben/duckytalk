use clap::{Parser};
use hidapi::{HidApi};
use std::io::{self, IsTerminal};
use anyhow::Result;
use serde_json::json;

mod payload;
mod cli;
mod json;
mod response;

use payload::Payload;
use cli::{Cli, Command};
use response::ResponseType;
use json::JsonCommand;


fn main() -> Result<()> {
    let stdin = io::stdin();
    let cli = Cli::parse();
    let hid = HidApi::new()?;
    let (v_id, usage) = (0x0483, 0x3a);
    macro_rules! quiet_bail {
        ($msg:tt) => {{
            if !cli.quiet {
                eprintln!($msg);
            }

            std::process::exit(1);
        }};
    }

    if cli.list {
        for d in hid.device_list() {
            if d.vendor_id() == v_id && d.usage() == usage {
                match d.product_id() {
                    0xd11c => println!("OG DuckyPad, serial {}", d.serial_number().unwrap_or("<No Serial>")),
                    0xd11d => println!("DuckyPad Pro, serial {}", d.serial_number().unwrap_or("<No Serial>")),
                    _ => println!("A mysterious new dekuNukem product???")
                }
            }
        }
        std::process::exit(0)
    }

    let p_id = if cli.og { 0xd11c } else { 0xd11d };
    let p_filter = cli.og || cli.pro;

    let duckypad = hid.device_list()
        .filter(|d| d.vendor_id() == v_id && d.usage() == usage)
        .filter(|d| if p_filter { d.product_id() == p_id } else { true })
        .filter(|d| { if let Some(ref s) = cli.serial { s == d.serial_number().unwrap() } else { true } })
        .next()
        .expect("Specified DuckyPad not found in device list")
        .open_device(&hid)?;

    
    let (payload, mut response) = if stdin.is_terminal() {
        let command = match cli.command {
            Some(c) => c,
            None => quiet_bail!("Command is required if not piping in json")
        };

        match command {
            Command::ByIndex { profile } => {
                if profile == 0 || profile > 64 {
                    quiet_bail!("Profile index must be between 1 and 64 (inclusive)")
                }
            }
            Command::ByName { ref profile } => {
                for s in profile {
                    if !s.is_ascii() {
                        quiet_bail!("Profile name must be ASCII-only")
                    }
                }
            }
            _ => ()
        }

        Payload::via_cli(command)
    } else {
        let mut input = String::new();
        stdin.read_line(&mut input)?;
        let command = json::parse(&input)?;

        match &command {
            JsonCommand::Write { globals } => {
                if globals.len() > 15 {
                    let json_msg = json!({
                        "error": "Must be <= 15 values"
                    });
                    quiet_bail!("{json_msg}")
                }
                if globals.iter().any(|(index, _)| *index > 31) {
                    let json_msg = json!({
                        "error": "PGV index must be in 0-31"
                    });
                    quiet_bail!("{json_msg}")
                }
            }
            JsonCommand::Dump { index } => {
                if *index > 31 {
                    let json_msg = json!({
                        "error": "PGV index must be in 0-31"
                    });
                    quiet_bail!("{json_msg}")
                }
            }

            _ => ()
        }

        Payload::via_json(command)
    };

    match duckypad.write(&payload) {
        Err(e) => quiet_bail!("{e}"),
        _ => ()
    }

    if response.typ != ResponseType::None {
        match duckypad.read(&mut response) {
            Err(e) => quiet_bail!("{e}"),
            _ => ()
        }
    }

    let (report, success) = response.report();
    if cli.quiet || stdin.is_terminal() {
        if success { std::process::exit(0) } else { std::process::exit(1) }
    } else {
        println!("{}", report.to_string())
    }
    
    Ok(())
}

