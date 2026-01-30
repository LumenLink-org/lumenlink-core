# Digital TV Discovery Channel

Digital TV (DVB-T/DTMB) discovery channel implementation for LumenLink.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with MPEG-TS encoding/decoding
**Next:** DTV tuner/SDR integration for signal transmission/reception

## Architecture

```
DtvDiscoveryChannel
    ↓
DtvDecoder (decodes TS packets from DTV signals)
    ↓
GatewayInfo (extracted gateway information)
```

## Implementation Details

### Current Implementation

- ✅ MPEG-TS packet structure
- ✅ Adaptation field encoding/decoding
- ✅ Gateway info serialization
- ✅ Scatter pattern for stealth
- ✅ Python server-side broadcaster
- ⏳ DTV tuner/SDR integration (TODO)
- ⏳ DTV signal demodulation (TODO)
- ⏳ DVB-SI table manipulation (TODO)
- ⏳ Closed caption encoding (TODO)
- ⏳ Field testing (TODO)

### Encoding Methods

**Method 1: Adaptation Field Stuffing**
- MPEG-TS packets have adaptation fields
- Stuffing bytes can carry hidden data
- Scatter pattern (every 13 packets) for stealth
- Up to 183 bytes per packet

**Method 2: DVB-SI Custom Descriptors**
- Network Information Table (NIT)
- Custom descriptor fields
- Looks like legitimate broadcast metadata

**Method 3: Closed Captions**
- Invisible closed caption data
- Embedded in video stream
- Completely transparent to viewers

### MPEG-TS Packet Structure

Each TS packet is 188 bytes:
- Header (4 bytes): Sync byte, PID, flags
- Adaptation Field (optional): Stuffing bytes
- Payload (optional): Video/audio data

### Redundancy

- Data scattered across multiple packets
- Multiple encoding methods
- Error correction via redundancy

## Usage

```rust
use lumenlink_core::discovery::channels::DtvDiscoveryChannel;

// DVB-T
let channel = DtvDiscoveryChannel::new();

// DTMB (China)
let channel = DtvDiscoveryChannel::dtmb();

let gateways = channel.scan().await?;
```

## Encoding Gateway Info (Python)

```python
from server.discovery.dtv_steganography import DtvSteganography

steg = DtvSteganography()
modified_packets = steg.embed_gateway_info(gateway_info, base_packets)
```

## Decoding DTV Signals

```rust
use lumenlink_core::discovery::channels::dtv::DtvDecoder;

let mut decoder = DtvDecoder::new();
decoder.process_packet(packet)?;
let gateway = decoder.decode_gateway_info()?;
```

## Testing

```bash
cd core
cargo test dtv

cd ../server/discovery
python -m pytest dtv/
```

## Requirements

- **DTV Hardware**: DTV tuner or SDR (HackRF One) for signal transmission/reception
- **Standards**: DVB-T (Europe) or DTMB (China)
- **Frequency**: Varies by region (UHF band)

## Performance Targets

- Discovery time: 10-30 seconds
- Success rate: 95%+
- Stealth: ⭐⭐⭐ (looks like legitimate broadcast)
- Power: High (requires DTV transmission)

## References

- [MPEG Transport Stream ISO/IEC 13818-1](https://en.wikipedia.org/wiki/MPEG_transport_stream)
- [DVB-T Standard](https://en.wikipedia.org/wiki/DVB-T)
- [DTMB Standard](https://en.wikipedia.org/wiki/DTMB)
