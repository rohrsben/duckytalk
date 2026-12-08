use clap::{Parser, Subcommand};
use hidapi::{HidApi};

mod payload;

use payload::{Payload, PayloadError};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands {
    /// Query the DuckyPad settings
    Query,

    /// Put the DuckyPad to sleep
    Sleep,

    /// Wake the DuckyPad from sleep
    Wake,

    /// Switch to the previous profile
    Prev,

    /// Switch to the next profile
    Next,

    /// Change the color of an LED
    Led {
        index: u8,
        r: u8,
        g: u8,
        b: u8
    },

    /// Perform a software reset
    Reset,

    /// Go to a profile by index
    ByIndex {
        profile: u8,
    },


}

fn main() {
    let cli = Cli::parse();

    let hid = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            println!("HidApi error: {e}");
            std::process::exit(1)
        }
    };

    let duckypad = hid.device_list()
        .find(|d| d.vendor_id() == 0x0483 && d.product_id() == 0xd11d && d.usage() == 0x3a)
        .expect("DuckPad Pro not found!")
        .open_device(&hid)
        .expect("Could not open HID");

    let payload = match &cli.command {
        Commands::Query => Payload::query(),
        Commands::Sleep => Payload::sleep(),
        Commands::Wake => Payload::wake(),
        Commands::Prev => Payload::prev(),
        Commands::Next => Payload::next(),
        Commands::Led { index, r, g, b } => Payload::set_rgb(index, (r, g, b)),
        Commands::Reset => Payload::reset(),
        Commands::ByIndex { profile } => Payload::goto_number(profile),
    };

    let payload = match payload {
        Ok(payload) => payload,
        Err(e) => {
            let msg = match e {
                PayloadError::ProfileIndexOOB => "Profile index must be between 1 and 64",
                PayloadError::ProfileName => "Profile name not found",
                PayloadError::LEDIndexOOB => "LED index must be between 0 and 19"
            };

            println!("Error: {msg}");
            std::process::exit(1)
        }
    };

    let result = duckypad.write(&payload);
    if let Err(e) = result {
        println!("Failed to deliver payload: {e}");
        std::process::exit(1)
    }
}

