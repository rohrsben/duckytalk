use clap::{Parser};
use hidapi::{HidApi};

mod payload;
mod receive;
mod cli;

use payload::{Payload, PayloadError};
use cli::{Cli, Command};

fn main() {
    let cli = Cli::parse();

    let hid = match HidApi::new() {
        Ok(api) => api,
        Err(e) => error_out(format!("HidApi error: {e}")),
    };

    let p_id = if cli.og { 0xd11c } else { 0xd11d };
    let duckypad = hid.device_list()
        .find(|d| d.vendor_id() == 0x0483 && d.product_id() == p_id && d.usage() == 0x3a)
        .expect("DuckyPad not found")
        .open_device(&hid)
        .expect("Could not open HID");

    let payload = match cli.command {
        Command::Sleep => Payload::sleep(),
        Command::Wake => Payload::wake(),
        Command::Prev => Payload::prev(),
        Command::Next => Payload::next(),
        Command::Reset => Payload::reset(),
        Command::ByIndex { profile } => Payload::by_index(profile),
        Command::ByName { profile } => Payload::by_name(profile.join(" ")),
    };

    let payload = match payload {
        Ok(payload) => payload,
        Err(e) => match e {
            PayloadError::ProfileIndexOOB => error_out("Profile index must be between 1 and 64"),
            PayloadError::ProfileNameNonASCII => error_out("Profile name must be ASCII-only"),
            PayloadError::ProfileNameTooLong => error_out("Profile name must be 60 characters or fewer")
        },
    };

    let send_result = duckypad.write(&payload);
    if let Err(e) = send_result {
        error_out(format!("Failed to send command: {e}"));
    }
}

fn error_out<T: AsRef<str> + std::fmt::Display>(msg: T) -> ! {
    println!("{msg}");
    std::process::exit(1);
}
