use symphonia::core::errors::Error as SymphoniaError;

#[derive(Debug, thiserror::Error)]
pub enum DecoderError {
    #[error("Ringbuf error: {0}")]
    Ringbuf(#[from] RingbufError),

    #[error("Pcm sample error: {0}")]
    PcmSample(#[from] PcmSampleError),

    #[error("Symphonia error: {0}")]
    Symphonia(#[from] SymphoniaError),
}

#[derive(Debug, thiserror::Error)]
pub enum RingbufError {
    #[error("Invalid channels: {0}")]
    InvalidChannels(ChannelError),

    #[error("Invalid duration: {0}")]
    InvalidDuration(DurationError),

    #[error("Invalid sample rate: {0}")]
    InvalidSampleRate(SampleRateError),

    #[error("Invalid sample count: {0}")]
    InvalidSampleCount(SampleCountError),
}

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[error("Channel count is zero")]
    ChannelCountIsZero,
}

#[derive(Debug, thiserror::Error)]
pub enum SampleRateError {
    #[error("Sample rate is zero")]
    SampleRateIsZero,
}

#[derive(Debug, thiserror::Error)]
pub enum DurationError {
    #[error("Duration is infinite")]
    DurationIsInfinite,

    #[error("Duration is not positive")]
    DurationIsNotPositive,

    #[error("Duration is not a number")]
    DurationIsNotANumber,
}

#[derive(Debug, thiserror::Error)]
pub enum SampleCountError {
    #[error("Sample count is less than one")]
    SampleCountLessThanOne,

    #[error("Sample count is too large")]
    CapacityTooLarge,
}

#[derive(Debug, thiserror::Error)]
pub enum PcmSampleError {
    #[error("Decoded channel count does not match expected value")]
    DecodedChannelCountMismatch,

    #[error("Decoded sample rate does not match expected value")]
    DecodedSampleRateMismatch,

    #[error("Invalid sample count")]
    InvalidSampleCount,
}
