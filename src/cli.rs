use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Operate on an OG DuckyPad instead of the Pro
    #[arg(long)]
    pub og: bool,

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
