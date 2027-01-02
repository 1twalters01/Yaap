#[derive(Debug, Clone)]
pub struct PcmFormat {
    pub channels: usize,
    pub sample_rate: u32,
}

impl PcmFormat {
    pub fn channels(&self) -> usize {
        self.channels
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}
