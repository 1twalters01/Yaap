# Flac Decoding
## Requirements
- Subsystem: Audio Playback
- Subsystem Requirements Covered:
  - APSSR: 003, 084, 085
- Software Requirements Created:
  - APHLSR: 010, 011, 012, 013
  - APLLSR: 021, 022, 023, 024, 025, 026, 027, 028, 029, 030, 031, 032
- Tests Created:
  - APLLSR:

## High Level Overview

### Rough Steps
1. Initialise Flac decoder
2. Retrieve encoded audio packets from the media source.
3. Decode the encoded packets into PCM audio samples.
4. Convert decoded samples into YAAP's internal PCM representation.
5. Make decoded PCM samples available to the downstream playback pipeline.
6. Handle end-of-stream conditions.
7. Handle decoding and processing errors.

### Coding Practices
- Implement a trait-based audio decoder abstraction.
  - The abstraction should separate YAAP's audio decoding interface from the 
  underlying decoding library.
  - The abstration should accommodate additional supported audio formats
  without requiring changes to the downstream PCM processing interface.

Struct Ideation:
- PcmSamples: Holds a block of decoded PCM samples and its format.
  - PcmFormat: Describes PCM properties: sample rate, channels, sample type?, 
  channel layout (future)
- PcmRingbuffer: Holds the Ringbuffer
    - PcmProducer: Writes PCM samples into the ring buffer
    - PcmConsumer: Reads PCM samples from the ring buffer

### Design Considerations
- Consider PCM sample representation
- Consider PCM sample precision
  - Converting every decoded sample (e.g. to f32) may introduce precision loss 
  for some source formats
- Interleaved vs non-interleaved PCM
- PCM ring buffer capacity and buffering strategy
- Decoder and audio output thread communication
- End of stream handling
- Buffer underrun handling
- Decoder error propagation
- Avoiding unnecessary allocations and copies

FUTURE:
- Seeking and decoder state management
