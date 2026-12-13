use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Operate on an OG DuckyPad instead of the Pro
    #[arg(long)]
    pub og: bool,

    /// The command to send to the DuckyPad
    #[command(subcommand)]
    pub command: Command
}


#[derive(Subcommand)]
pub enum Command {
    /// Put the DuckyPad to sleep
    Sleep,

    /// Wake the DuckyPad from sleep
    Wake,

    /// Switch to the previous profile
    Prev,

    /// Switch to the next profile
    Next,

    /// Perform a software reset
    Reset,

    /// Go to a profile by index
    ByIndex {
        profile: u8,
    },

    /// Go to a profile by name
    ByName {
        profile: Vec<String>,
    }
}
