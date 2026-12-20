use clap::{Parser};
use hidapi::{HidApi};
use std::io::{self, IsTerminal};
use anyhow::{Result, bail};

mod payload;
mod cli;
mod json;

use payload::Payload;
use cli::{Cli, Command};

fn main() -> Result<()> {
    let stdin = io::stdin();
    let cli = Cli::parse();
    let hid = HidApi::new()?;

    let p_id = if cli.og { 0xd11c } else { 0xd11d };
    let (v_id, usage) = (0x0483, 0x3a);

    let duckypad = hid.device_list()
        .find(|d| d.vendor_id() == v_id && d.product_id() == p_id && d.usage() == usage)
        .expect("DuckyPad not found in device list")
        .open_device(&hid)?;

    
    let payload = if stdin.is_terminal() {
        let command = match cli.command {
            Some(c) => c,
            None => bail!("Command is required if not piping in json")
        };

        match command {
            Command::ByIndex { profile } => {
                if profile == 0 || profile > 64 {
                    bail!("Profile index must be between 1 and 64 (inclusive)");
                }
            }
            Command::ByName { ref profile } => {
                for s in profile {
                    if !s.is_ascii() {
                        bail!("Profile name must be ASCII-only");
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

        Payload::via_json(command)
    };

    let _send_result = duckypad.write(&payload)?;
    Ok(())
}
