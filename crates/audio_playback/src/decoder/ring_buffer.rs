use cpal::Sample;
use ringbuf::{
    HeapCons, HeapProd, HeapRb,
    traits::{Consumer, Observer, Producer, Split},
};

use crate::decoder::{
    errors::{
        ChannelError, DecoderError, DurationError, RingbufError,
        SampleCountError, SampleRateError,
    },
    pcm::PcmFormat,
};

pub struct PcmProducer {
    producer: HeapProd<f32>,
    format: PcmFormat,
}

impl PcmProducer {
    pub fn push_slice(&mut self, samples: &[f32]) -> usize {
        let channels = self.format.channels;

        let input_len = samples.len() - samples.len() % channels;
        let writable_len = input_len.min(self.vacant_len());

        let written = self.producer.push_slice(&samples[..writable_len]);

        debug_assert_eq!(written % channels, 0);

        written
    }

    /// Get the raw vacant length of the Producer.
    /// Note that this may not be channel-aligned.
    pub fn raw_vacant_len(&self) -> usize {
        self.producer.vacant_len()
    }

    pub fn vacant_len(&self) -> usize {
        let channels = self.format.channels;
        let capacity = self.producer.vacant_len();

        capacity - (capacity % channels)
    }

    pub fn format(&self) -> &PcmFormat {
        &self.format
    }
}

pub struct PcmConsumer {
    consumer: HeapCons<f32>,
    format: PcmFormat,
}

impl PcmConsumer {
    pub fn pop_into_or_silence(&mut self, out: &mut [f32]) {
        let channels = self.format.channels;
        let aligned_len = out.len() - (out.len() % channels);

        let read = self.consumer.pop_slice(&mut out[..aligned_len]);

        debug_assert_eq!(read % channels, 0);

        out[read..].fill(f32::EQUILIBRIUM);
    }

    pub fn clear(&mut self) {
        self.consumer.clear();
    }

    pub fn format(&self) -> &PcmFormat {
        &self.format
    }
}

pub struct PcmRingBuffer {
    producer: PcmProducer,
    consumer: PcmConsumer,
}

impl PcmRingBuffer {
    pub fn with_duration_capacity(
        format: PcmFormat,
        seconds: f64,
    ) -> Result<Self, DecoderError> {
        Self::validate_format(&format)?;
        Self::validate_seconds(seconds)?;

        let total_samples = Self::calculate_capacity(&format, seconds)?;

        let rb = HeapRb::<f32>::new(total_samples);
        let (prod, cons) = rb.split();

        let producer = PcmProducer {
            producer: prod,
            format: format.clone(),
        };
        let consumer = PcmConsumer {
            consumer: cons,
            format,
        };

        Ok(Self { producer, consumer })
    }

    fn validate_format(format: &PcmFormat) -> Result<(), DecoderError> {
        if format.channels == 0 {
            return Err(DecoderError::Ringbuf(RingbufError::InvalidChannels(
                ChannelError::ChannelCountIsZero,
            )));
        }

        if format.sample_rate == 0 {
            return Err(DecoderError::Ringbuf(
                RingbufError::InvalidSampleRate(
                    SampleRateError::SampleRateIsZero,
                ),
            ));
        }

        Ok(())
    }

    fn validate_seconds(seconds: f64) -> Result<(), DecoderError> {
        if seconds.is_infinite() {
            return Err(DecoderError::Ringbuf(RingbufError::InvalidDuration(
                DurationError::DurationIsInfinite,
            )));
        }

        if seconds.is_nan() {
            return Err(DecoderError::Ringbuf(RingbufError::InvalidDuration(
                DurationError::DurationIsNotANumber,
            )));
        }

        if seconds <= 0.0 {
            return Err(DecoderError::Ringbuf(RingbufError::InvalidDuration(
                DurationError::DurationIsNotPositive,
            )));
        }

        Ok(())
    }

    fn calculate_capacity(
        format: &PcmFormat,
        seconds: f64,
    ) -> Result<usize, DecoderError> {
        let sample_count =
            format.sample_rate as f64 * format.channels as f64 * seconds;

        if !sample_count.is_finite() || sample_count >= usize::MAX as f64 {
            return Err(DecoderError::Ringbuf(
                RingbufError::InvalidSampleCount(
                    SampleCountError::CapacityTooLarge,
                ),
            ));
        }

        let total_samples = sample_count.floor() as usize;

        let aligned_samples =
            total_samples - (total_samples % format.channels);

        if aligned_samples == 0 {
            return Err(DecoderError::Ringbuf(
                RingbufError::InvalidSampleCount(
                    SampleCountError::SampleCountLessThanOne,
                ),
            ));
        }

        Ok(aligned_samples)
    }

    pub fn split(self) -> (PcmProducer, PcmConsumer) {
        (self.producer, self.consumer)
    }
}
