use crate::decoder::{errors::DecoderError, pcm::PcmFormat};

pub trait AudioDecoder {
    fn pcm_format(&self) -> &PcmFormat;

    fn decode(&mut self) -> Result<Option<PcmSamples>, DecoderError>;
}
