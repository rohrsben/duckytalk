use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Search for an OG DuckyPad. Mutually exclusive with --pro
    #[arg(long)]
    pub og: bool,

    /// Search for a DuckyPad Pro. Mutually exclusive with --og
    #[arg(long, conflicts_with = "og")]
    pub pro: bool,

    /// Specify a serial number (for if you have multiple OGs or Pros)
    #[arg(long)]
    pub serial: Option<String>,

    /// List all connected DuckyPads and their serials and exit
    #[arg(long)]
    pub list: bool,

    /// Don't output anything
    #[arg(short, long)]
    pub quiet: bool,

    /// The command to send to the DuckyPad
    #[command(subcommand)]
    pub command: Option<Command>
}


#[derive(Subcommand)]
pub enum Command {
    /// Switch to the next profile
    Next,
    /// Switch to the previous profile
    Prev,
    /// Put the DuckyPad to sleep
    Sleep,
    /// Wake the DuckyPad from sleep
    Wake,

    /// Go to a profile by index
    ByIndex { profile: u8, },
    /// Go to a profile by name
    ByName { profile: Vec<String>, },
    /// Perform a software reset
    Reset {
        /// Reboot into USB MSC mode
        #[arg(long)]
        msc: bool,
    },
}
