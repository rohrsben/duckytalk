use clap::{Parser};
use hidapi::{HidApi};
use std::io::{self, Read};
use anyhow::Result;
use serde_json::json;
use rustix::event::{poll, PollFd, PollFlags, Timespec};

mod payload;
mod cli;
mod json;
mod response;

use payload::Payload;
use cli::{Cli, Command};
use response::ResponseType;
use json::JsonCommand;


fn main() -> Result<()> {
    let (input, cli, hid) = instantiate()?;
    macro_rules! quiet_bail {
        ($msg:tt) => {{
            if !cli.quiet {
                eprintln!($msg);
            }

            std::process::exit(1);
        }};
    }

    let (v_id, usage) = (0x0483, 0x3a);
    let p_id = if cli.og { 0xd11c } else { 0xd11d };
    let p_filter = cli.og || cli.pro;

    #[allow(clippy::filter_next)] // it just feels cleaner in this specific case
    let duckypad = hid.device_list()
        .filter(|d| d.vendor_id() == v_id && d.usage() == usage)
        .filter(|d| if p_filter { d.product_id() == p_id } else { true })
        .filter(|d| { if let Some(ref s) = cli.serial { s == d.serial_number().unwrap() } else { true } })
        .next()
        .expect("Specified DuckyPad not found in device list")
        .open_device(&hid)?;

    let (payload, mut response) = match input {
        None => {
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
        }
        Some(ref input) => {
            let command = json::parse(input)?;

            match &command {
                JsonCommand::Write { globals } => {
                    if globals.len() > 15 {
                        let json_msg = json!({ "error": "Must be <= 15 values" });
                        quiet_bail!("{json_msg}")
                    }
                    if globals.iter().any(|(index, _)| *index > 31) {
                        let json_msg = json!({ "error": "PGV index must be in 0-31" });
                        quiet_bail!("{json_msg}")
                    }
                }
                JsonCommand::Dump { index } if *index > 31 => {
                    let json_msg = json!({ "error": "PGV index must be in 0-31" });
                    quiet_bail!("{json_msg}")
                }
                _ => ()
            }

            Payload::via_json(command)
        }
    };

    if let Err(e) = duckypad.write(&payload) {
        quiet_bail!("{e}")
    }

    if response.typ != ResponseType::None && let Err(e) = duckypad.read(&mut response) {
        quiet_bail!("{e}")
    };

    let (report, success) = response.report();
    if cli.quiet || input.is_none() {
        if success { std::process::exit(0) } else { std::process::exit(1) }
    } else {
        println!("{}", report)
    }
    
    Ok(())
}

fn instantiate() -> Result<(Option<String>, Cli, HidApi)> {
    let mut stdin = io::stdin();
    let cli = Cli::parse();
    let hid = HidApi::new()?;

    // handle 'duckytalk --list'
    let (v_id, usage) = (0x0483, 0x3a);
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

    // check for input
    let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
    poll(&mut fds, Some(&Timespec { tv_sec: 0, tv_nsec: 0 }))?;

    let mut input = String::new();
    if fds[0].revents().intersects(PollFlags::IN | PollFlags::HUP) {
        stdin.read_to_string(&mut input)?;
        input.retain(|c| c != '\n');
    }

    let input = if input.is_empty() { None } else { Some(input) };

    Ok((input, cli, hid))
}
