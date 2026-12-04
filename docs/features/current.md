# Flac Decoding
## Requirements
- Subsystem: Audio Playback
- Subsystem Requirements Covered:
  - APSSR:
- Software Requirements Created:
  - APHLSR:
  - APLLSR:
- Tests Created:
  - APLLSR:

## High Level Overview
Initialise Flac decoder
Retrieve encoded audio packets
Decode packets into audio samples
Represent decoded samples as a usable format
Handle end of stream
Handle decoding errors
