use serde::Deserialize;
use anyhow::Result;

pub fn parse(input: &str) -> Result<JsonCommand> {
    let result: JsonCommand = serde_json::from_str(input)?;
    Ok(result)
}

#[derive(Deserialize, Debug)]
#[serde(tag = "command", rename_all = "kebab-case")]
pub enum JsonCommand {
    Next,
    Prev,
    Query,
    Sleep,
    Wake,

    ByIndex {
        profile: u8
    },
    ByName {
        profile: String,
    },
    Dump {
        index: u8,
    },
    Reset {
        #[serde(default)]
        msc: bool,
    },

    Rgb {
        led: u8,
        rgb: (u8, u8, u8),
    },
    Rtc {
        time: u32,
        offset: (u8, u8)
    },
    Write {
        index: u8,
        values: Vec<u32>
    },
}
