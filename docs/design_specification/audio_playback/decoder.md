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
YAAP will define a PCM sample format for further use downstream that is consistent and independent of the source audio encoding.

### 5.1 PCM Format
Describes the properties of a PCM audio block.

The format will contain:
* Sample rate
* Number of audio channels
* PCM sample representation

Channel layout may be introduced if needed by downstream processing.

### 5.2 PCM Samples
Represents a block of decoded PCM audio samples and its associated PCM Format.

The representation will:
* Preserve the temporal ordering of decoded samples
* Preserve the association between samples and their audio channels
* Maintain sufficient numerical precision to meet APLLSR 030
* Provide samples in a format suitable for playback and subsequent processing

Conversion to a lower precision representation must not discard sample information.

## 6. PCM Buffering and Transport
Decoded PCM samples will be transferred to the downstream playback pipeline through a bounded single producer, single consumer ring buffer.

The initial implementation will use a heap allocated ring buffer provided by the ringbuf crate.

## 6.1 PCM Ring Buffer
Responsible for creating and splitting the underlying ring buffer into its producer and consumer endpoints.

The number of channels will be taken into consideration when calculating the corresponding sample capacity.

The buffer will be preallocated to avoid runtime allocation during normal playback.

The ring buffer will always contain complete frames.


## 6.2 PCM Producer
Encapsulates the producer endpoint of the ring buffer.

Its responsibilities will include:
* Accepting decoded PCM sample blocks
* Writing samples to the ring buffer
* Maintaining complete audio frame boundaries when writing samples
* Handling insufficient buffer capacity

## 6.3 PCM Consumer
Encapsulates the consumer endpoint of the ring buffer.

Its responsibilities will include:
* Reading PCM samples from the ring buffer
* Maintaining complete audio frame boundaries when reading samples

## 7. End-of-Stream Handling
The decoder will indicate when the source audio stream has been fully decoded.

End of stream handling will distinguish between:
* No more encoded packets being available from the source
* All packets having been decoded
* All decoded PCM samples having been consumed by the downstream pipeline.

The absence of further decoded packets do not necessarily mean that all buffered PCM samples have already been played.

## 8. Error Handling
Errors may occur during;
* Decoder initialisation
* Encoded packet retrieval
* Packet decoding
* PCM conversion
* PCM buffer submission

The implementation should distinguish between decoding errors and errors associated with PCM transport.

## 9. Threading and Synchronisation
The decoder and audio output consumer will operate in separate execution contexts.

The ring buffer should provide non blocking, single producer, single consumer communication.

The audio output callback must not perform blocking operations, file I/O or unnecessary memory allocation.

The producer and consumer must maintain the integrity of complete PCM audio frames when transferring samples.

## 10. Future Considerations
The initial implementation will not include seeking.

Future work will consider:
* Seeking ot a specific playback position
* Decoder state management during seeking
* Discarding stale buffered PCM samples after a seek
* Coordinating decoder and consumer state during playback transitions.
