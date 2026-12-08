pub struct Payload([u8; 64]);

impl Payload {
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

    fn cmd(value: u8) -> Self {
        Payload::new().set(2, value)
    }

    pub fn query() -> Result<Self, PayloadError> {
        Ok(Self::new())
    }

    pub fn goto_number(profile: &u8) -> Result<Self, PayloadError> {
        // TODO what does a 1-indexed profile id even mean??
        // is this even a valid check?
        if *profile == 0 {
            return Err(PayloadError::ProfileIndexOOB)
        }

        Ok(Self::cmd(0x1).set(3, *profile))
    }

    pub fn prev() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x2))
    }

    pub fn next() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x3))
    }

    pub fn set_rgb(led: &u8, rgb: (&u8, &u8, &u8)) -> Result<Self, PayloadError> {
        if *led > 19 {
            return Err(PayloadError::LEDIndexOOB)
        }

        Ok(
            Self::cmd(0x4)
                .set(3, *led)
                .set(4, *rgb.0)
                .set(5, *rgb.1)
                .set(6, *rgb.2)
        )
    }

    pub fn reset() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x14))
    }

    pub fn sleep() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x15))
    }

    pub fn wake() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x16))
    }

    // TODO
    pub fn goto_name() -> Result<Self, PayloadError> {
        todo!()
    }

    // TODO
    pub fn dump_pgv(index: u8) -> Result<Self, PayloadError> {
        todo!()
    }

    // TODO
    pub fn write_pgv() -> Result<Self, PayloadError> {
        todo!()
    }

    pub fn rtc(utc: (u8, u8, u8, u8), offset: (u8, u8)) -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x1A)
            .set(3, utc.0)
            .set(4, utc.1)
            .set(5, utc.2)
            .set(6, utc.3)
            .set(7, offset.0)
            .set(8, offset.1)
        )
    }
}

impl std::ops::Deref for Payload {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub enum PayloadError {
    ProfileIndexOOB,
    ProfileName,
    LEDIndexOOB,
}



