pub enum DecoderError {
    Ringbuf(RingbufError),
}

pub enum RingbufError {
    InvalidChannels(ChannelError),
    InvalidSampleRate(SampleRateError),
    InvalidDuration(DurationError),
    InvalidSampleCount(SampleCountError),
}

pub enum ChannelError {
    ChannelCountIsZero,
}

pub enum SampleRateError {
    SampleRateIsZero,
}

pub enum DurationError {
    DurationIsInfinite,
    DurationIsNotPositive,
    DurationIsNotANumber,
}

pub enum SampleCountError {
    SampleCountLessThanOne,
    CapacityTooLarge,
}
