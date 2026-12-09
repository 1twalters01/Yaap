# Flac File Decoder
## 1. Architecture Overview
The FLAC decoding feature will convert encoded FLAC audio into YAAP's internal 
PCM representation and make the decoded samples available to the downstream 
playback pipeline.

The design will separate audio decoding from PCM storage and transport.
The decoder will be independent of the underlying decoding library through a 
YAAP-defined audio decoder abstraction.

The decoding pipeline will consist of the following components:
1. Audio Decoder - Reads encoded audio packets and decodes them into PCM
samples.
2. PCM Sample - Represents decoded samples and their associated audio format 
properties.
3. PCM Ring Buffer - Provides bounded, thread-safe transport of PCM samples.
4. PCM Producer - Writes decoded PCM samples into the playback buffer.
5. PCM Consumer - Reads PCM samples for the downstream audio output.

## 2. Decoding and Playback Flow
1. Initialise the FLAC decoder.
2. Retrieve the next encoded audio packet from the media source.
3. Submit the packet to the decoder.
4. Retrieve the decoded PCM samples.
5. Convert the decoded samples into YAAP's internal PCM representation.
6. Submit the PCM samples to the PCM producer.
7. The PCM producer writes the samples into the ring buffer.
8. The PCM consumer retrieves samples from the ring buffer for audio output.
9. Repeat until the decoder reaches the end of the audio stream.

## 3. Design Decisions
The decoder and producer will operate independently of the audio output 
consumer. The ring buffer will provide the intermediate transport between these 
execution contexts.

## 4. Audio Decoder Abstraction

## 5. PCM Representation

### 5.1 PCM Format

### 5.2 PCM Samples

## 6. PCM Buffering and Transport

## 6.1 PCM Ring Buffer

## 6.2 PCM Producer

## 6.3 PCM Consumer

## 7. End-of-Stream Handling

## 8. Error Handling

## 9. Future Considerations

