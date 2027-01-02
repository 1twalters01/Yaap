use symphonia::core::{
    errors::Error as SymphoniaError, formats::FormatReader,
};

use crate::decoder::{
    audio_decoder_trait::AudioDecoder,
    errors::DecoderError,
    pcm::{PcmFormat, PcmSamples},
};

pub struct SymphoniaAudioDecoder<'a> {
    reader: Box<dyn FormatReader + 'a>,
    decoder: Box<dyn symphonia::core::codecs::audio::AudioDecoder>,
    track_id: u32,
    pcm_format: PcmFormat,
}

impl AudioDecoder for SymphoniaAudioDecoder<'_> {
    fn pcm_format(&self) -> &PcmFormat {
        &self.pcm_format
    }

    fn decode(
        &mut self,
    ) -> Result<Option<PcmSamples>, crate::decoder::errors::DecoderError> {
        loop {
            let packet = match self.reader.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => return Ok(None),
                Err(error) => {
                    return Err(DecoderError::Symphonia(error));
                }
            };

            if packet.track_id != self.track_id {
                continue;
            }

            let decoded_packet = match self.decoder.decode(&packet) {
                Ok(decoded_packet) => decoded_packet,
                Err(SymphoniaError::DecodeError(_)) => continue,
                Err(error) => {
                    return Err(DecoderError::Symphonia(error));
                }
            };

            let pcm_samples =
                PcmSamples::from_symphonia(decoded_packet, &self.pcm_format)?;

            if pcm_samples.samples.is_empty() {
                continue;
            }

            return Ok(Some(pcm_samples));
        }
    }
}

