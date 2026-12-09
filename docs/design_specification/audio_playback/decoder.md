# Flac File Decoder
## 1. Architecture Overview
The FLAC decoding feature will convert encoded FLAC audio into YAAP's internal 
PCM representation and make the decoded samples available to the downstream 
playback pipeline.

The design will separate audio decoding from PCM storage and transport.
The decoder will be independent of the underlying decoding library through a 
YAAP-defined audio decoder abstraction.

The decoding pipeline will consist of the following components:
- 1. Audio Decoder - Reads encoded audio packets and decodes them into PCM
samples.
- 2. PCM Sample - Represents decoded samples and their associated audio format 
properties.
- 3. PCM Ring Buffer - Provides bounded, thread-safe transport of PCM samples.
- 4. PCM Producer - Writes decoded PCM samples into the playback buffer.
- 5. PCM Consumer - Reads PCM samples for the downstream audio output.

