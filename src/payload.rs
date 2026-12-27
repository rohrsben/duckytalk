use crate::cli::Command;
use crate::json::JsonCommand;
use crate::response::Response;

#[derive(Debug)]
pub struct Payload([u8; 64]);

impl Payload {
    pub fn via_cli(command: Command) -> (Self, Response) {
        match command {
            Command::Next  => (Self::next(), Response::simple()),
            Command::Prev  => (Self::prev(), Response::simple()),
            Command::Sleep => (Self::sleep(), Response::simple()),
            Command::Wake  => (Self::wake(), Response::simple()),

            Command::ByIndex { profile } => (Self::by_index(profile), Response::simple()),
            Command::ByName  { profile } => (Self::by_name(profile.join(" ")), Response::simple()),
            Command::Reset   { msc     } => (Self::reset(msc), Response::none()),
        }
    }

    pub fn via_json(json: JsonCommand) -> (Self, Response) {
        match json {
            JsonCommand::Next  => (Self::next(), Response::simple()),
            JsonCommand::Prev  => (Self::prev(), Response::simple()),
            JsonCommand::Query => (Self::query(), Response::query()),
            JsonCommand::Sleep => (Self::sleep(), Response::simple()),
            JsonCommand::Wake  => (Self::wake(), Response::simple()),

            JsonCommand::ByIndex { profile } => (Self::by_index(profile), Response::simple()),
            JsonCommand::ByName  { profile } => (Self::by_name(profile), Response::simple()),
            JsonCommand::Dump    { index   } => (Self::dump(index), Response::dump(index)),
            JsonCommand::Reset   { msc     } => (Self::reset(msc), Response::none()),

            JsonCommand::Rgb   { led,   rgb    } => (Self::rgb(led, rgb), Response::simple()),
            JsonCommand::Rtc   { time,  offset } => (Self::rtc(time, offset), Response::simple()),
            JsonCommand::Write { globals } => (Self::write(globals), Response::simple()),
        }
    }

    // === USED IN CLI ===
    fn by_index(profile: u8) -> Self {
        Self::cmd(0x1)
            .set(3, profile)
    }

    fn prev() -> Self {
        Self::cmd(0x2)
    }

    fn next() -> Self {
        Self::cmd(0x3)
    }

    fn reset(msc: bool) -> Self {
        let payload = Self::cmd(0x14);
        if msc { 
            payload.set(3, 1) 
        } else {
            payload
        }
    }

    fn sleep() -> Self {
        Self::cmd(0x15)
    }

    fn wake() -> Self {
        Self::cmd(0x16)
    }

    fn by_name(profile: String) -> Self {
        let bytes = profile.into_bytes();
        let mut payload = Payload::cmd(0x17);
        for (i, c) in bytes.iter().enumerate() {
            payload.mutate(i + 3, *c);
        }

        payload
    }

    // === JSON ONLY ===
    fn query() -> Self {
        Self::cmd(0)
    }

    fn rgb(led: u8, rgb: (u8, u8, u8)) -> Self {
        Self::cmd(0x04)
            .set(3, led)
            .set(4, rgb.0)
            .set(5, rgb.1)
            .set(6, rgb.2)
    }

    fn dump(index: u8) -> Self {
        Self::cmd(0x18)
            .set(3, index)
    }

    fn write(globals: Vec<(u8, u32)>) -> Self {
        let mut payload = Payload::cmd(0x19);

        for (i, (index, value)) in globals.iter().enumerate() {
            payload.mutate(i*5 + 3, index + 128);
            for (j, b) in value.to_le_bytes().iter().enumerate() {
                payload.mutate(i*5 + j + 4, *b);
            }
        }

        payload
    }

    fn rtc(time: u32, offset: u16) -> Self {
        let time = time.to_le_bytes();
        let offset = offset.to_le_bytes();
        Payload::cmd(0x1a)
            .set(3, time[0])
            .set(4, time[1])
            .set(5, time[2])
            .set(6, time[3])
            .set(7, offset[0])
            .set(8, offset[1])
    }

    // === UTILITY METHODS ===
    fn new() -> Self {
        let mut payload = [0; 64];

        // first byte is always 5
        payload[0] = 0x5;

        Self(payload)
    }

    fn set(mut self, index: usize, value: u8) -> Self {
        self.0[index] = value;
        self
    }

    fn mutate(&mut self, index: usize, value: u8) {
        self.0[index] = value
    }

    fn cmd(value: u8) -> Self {
        Payload::new().set(2, value)
    }
}

impl std::ops::Deref for Payload {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
