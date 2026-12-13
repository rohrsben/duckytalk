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

    fn mutate(&mut self, index: usize, value: u8) {
        self.0[index] = value
    }

    fn cmd(value: u8) -> Self {
        Payload::new().set(2, value)
    }

    // === USED IN CLI ===
    pub fn by_index(profile: u8) -> Result<Self, PayloadError> {
        // TODO what does a 1-indexed profile id even mean??
        // is this even a valid check?
        if profile == 0 {
            return Err(PayloadError::ProfileIndexOOB)
        }

        Ok(Self::cmd(0x1).set(3, profile))
    }

    pub fn prev() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x2))
    }

    pub fn next() -> Result<Self, PayloadError> {
        Ok(Self::cmd(0x3))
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

    pub fn by_name(profile: String) -> Result<Self, PayloadError> {
        let bytes = profile.into_bytes();
        if !bytes.iter().all(|c| c.is_ascii()) {
            return Err(PayloadError::ProfileNameNonASCII);
        }
        if bytes.len() > 60 {
            return Err(PayloadError::ProfileNameTooLong);
        }

        let mut payload = Payload::cmd(0x17);
        for (i, c) in bytes.iter().enumerate() {
            // add 3 to not overwrite the existing stuff
            payload.mutate(i + 3, *c);
        }

        Ok(payload)
    }

    // === JSON ONLY ===
}

impl std::ops::Deref for Payload {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub enum PayloadError {
    ProfileIndexOOB,
    ProfileNameNonASCII,
    ProfileNameTooLong
}



