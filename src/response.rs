use serde_json::json;

#[derive(Debug)]
pub struct Response {
    buf: [u8; 64],
    pub typ: ResponseType
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseType {
    Dump(u8),
    None,
    Query,
    Simple,
}

impl Response {
    pub fn dump(index: u8) -> Self {
        Response { buf: [0; 64], typ: ResponseType::Dump(index) }
    }

    pub fn none() -> Self {
        Response { buf: [0; 64], typ: ResponseType::None }
    }

    pub fn query() -> Self {
        Response { buf: [0; 64], typ: ResponseType::Query }
    }

    pub fn simple() -> Self {
        Response { buf: [0; 64], typ: ResponseType::Simple }
    }

    pub fn report(self) -> (serde_json::Value, bool) {
        let Self { buf, typ } = self;

        let success: bool;
        let report = match typ {
            ResponseType::None => {
                success = true;
                json!({ "success": success })
            }
            ResponseType::Simple => {
                success = buf[2] == 0;
                json!({ "success": success })
            }
            ResponseType::Dump(index) => {
                let mut globals = Vec::new();

                let max = std::cmp::min(15, 32 - index) as usize;
                for i in 0..max {
                    let (start, end) = (i*4 + 3, i*4 + 6);
                    let g = u32::from_le_bytes(buf[start..=end].try_into().unwrap());
                    globals.push((i + index as usize, g));
                }

                success = buf[2] == 0;
                json!({
                    "success": success,
                    "globals": globals
                })
            }
            ResponseType::Query => {
                let (serial_s, serial_e) = (7, 10);
                let (offset_s, offset_e) = (14, 15);
                let (timestamp_s, timestamp_e) = (16, 19);
                let serial = u32::from_le_bytes(buf[serial_s..=serial_e].try_into().unwrap());
                let offset = u16::from_le_bytes(buf[offset_s..=offset_e].try_into().unwrap());
                let timestamp = u32::from_le_bytes(buf[timestamp_s..=timestamp_e].try_into().unwrap());

                success = buf[2] == 0;
                json!({
                    "success": success,
                    "fw_major": buf[3],
                    "fw_minor": buf[4],
                    "fw_patch": buf[5],
                    "hw_revision": buf[6],
                    "serial": serial,
                    "profile": buf[11],
                    "asleep": buf[12] != 0,
                    "rtc_offset": offset,
                    "rtc_timestamp": timestamp
                })
            }
        };

        (report, success)
    }
}

impl std::ops::DerefMut for Response {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buf
    }
}

impl std::ops::Deref for Response {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.buf
    }
}

