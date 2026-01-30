# GPS/GNSS Discovery Channel

GPS discovery channel implementation for LumenLink that embeds gateway information in GPS L1 C/A signals.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with frame encoding/decoding
**Next:** SDR integration for signal transmission/reception

## Architecture

```
GpsDiscoveryChannel
    ↓
GpsDecoder (decodes frames from GPS signals)
    ↓
GatewayInfo (extracted gateway information)
```

## Implementation Details

### Current Implementation

- ✅ GPS frame structure (GnssFrame)
- ✅ Parity bit encoding/decoding
- ✅ Telemetry reserved bit encoding
- ✅ Frame encoder/decoder
- ✅ Gateway info serialization
- ⏳ SDR integration (HackRF One) (TODO)
- ⏳ GPS signal demodulation (TODO)
- ⏳ FEC encoding (Reed-Solomon) (TODO)
- ⏳ Field testing (TODO)

### Encoding Methods

**Method 1: Handover Word Parity Bits**
- GPS HOW word has 6 parity bits
- Can encode ~2 bytes per subframe
- Does not affect timing accuracy
- Uses Hamming code modifications

**Method 2: Telemetry Reserved Bits**
- GPS telemetry word has reserved bits
- Can encode ~1 byte per subframe
- Completely invisible to navigation

### Frame Structure

Each GPS frame contains:
- PRN code (1-32)
- Subframe number (1-5)
- Handover Word (30 bits)
- Telemetry word (30 bits)
- Data words (10 × 30 bits)

### Redundancy

- Encodes across all 32 PRN codes
- Multiple subframes per gateway
- Error correction via redundancy

## Usage

```rust
use lumenlink_core::discovery::channels::GpsDiscoveryChannel;

let channel = GpsDiscoveryChannel::new();
let gateways = channel.scan().await?;
```

## Encoding Gateway Info

```rust
use lumenlink_core::discovery::channels::gps::GpsEncoder;

let encoder = GpsEncoder::new();
let frames = encoder.encode_gateway_info(&gateway)?;
```

## Decoding GPS Signals

```rust
use lumenlink_core::discovery::channels::gps::GpsDecoder;

let mut decoder = GpsDecoder::new();
decoder.process_frame(frame)?;
let gateway = decoder.decode_gateway_info()?;
```

## Testing

```bash
cd core
cargo test gps
```

## Requirements

- **SDR Hardware**: HackRF One or RTL-SDR for signal transmission/reception
- **GPS L1 Frequency**: 1575.42 MHz
- **Sampling Rate**: 2.048 MHz

## Performance Targets

- Discovery time: 1-5 minutes
- Success rate: 85%+
- Stealth: ⭐⭐⭐⭐⭐ (invisible to censors)
- Power: Low (passive reception)

## References

- [GPS Interface Specification IS-GPS-200](https://www.gps.gov/technical/icwg/)
- [GPS L1 C/A Signal Structure](https://en.wikipedia.org/wiki/GPS_signals)
- [HackRF One](https://greatscottgadgets.com/hackrf/)
