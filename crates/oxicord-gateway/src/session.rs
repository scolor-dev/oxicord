//! Session information remembered for Resume.

/// Information remembered for Resume.
#[derive(Debug, Default)]
pub(crate) struct Session {
    pub id: Option<String>,
    pub resume_url: Option<String>,
    pub seq: Option<u64>,
}

impl Session {
    pub fn can_resume(&self) -> bool {
        self.id.is_some() && self.seq.is_some()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
