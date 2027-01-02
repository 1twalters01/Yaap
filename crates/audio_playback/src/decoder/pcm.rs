use symphonia::core::audio::GenericAudioBufferRef;

use crate::decoder::errors::{DecoderError, PcmSampleError};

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

#[derive(Debug, Clone)]
pub struct PcmSamples {
    pub samples: Vec<f32>,
    pub pcm_format: PcmFormat,
}

impl PcmSamples {
    pub fn from_symphonia(
        decoded_packet: GenericAudioBufferRef<'_>,
        pcm_format: &PcmFormat,
    ) -> Result<Self, DecoderError> {
        let audio_spec = decoded_packet.spec();

        if audio_spec.channels().count() != pcm_format.channels {
            return Err(DecoderError::PcmSample(
                PcmSampleError::DecodedChannelCountMismatch,
            ));
        }

        if audio_spec.rate() != pcm_format.sample_rate() {
            return Err(DecoderError::PcmSample(
                PcmSampleError::DecodedSampleRateMismatch,
            ));
        }

        let mut samples = Vec::new();
        decoded_packet.copy_to_vec_interleaved(&mut samples);

        if samples.len() % pcm_format.channels() != 0 {
            return Err(DecoderError::PcmSample(
                PcmSampleError::InvalidSampleCount,
            ));
        }

        Ok(PcmSamples {
            samples,
            pcm_format: pcm_format.clone(),
        })
    }
}
