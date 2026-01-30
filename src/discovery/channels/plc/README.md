# Power Line Communication Discovery Channel

Power Line Communication (PLC) discovery channel implementation for LumenLink.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with PLC frame encoding/decoding
**Next:** G3-PLC modem integration for signal transmission/reception

## Architecture

```
PlcDiscoveryChannel
    ↓
PlcDecoder (decodes PLC frames from power line signals)
    ↓
GatewayInfo (extracted gateway information)
```

## Implementation Details

### Current Implementation

- ✅ PLC frame structure
- ✅ Smart meter data encoding/decoding
- ✅ G3-PLC protocol support
- ✅ CENELEC A/B/D band support
- ✅ Gateway info serialization
- ✅ Frame CRC calculation
- ⏳ G3-PLC modem integration (TODO)
- ⏳ PLC signal modulation/demodulation (TODO)
- ⏳ Multi-frequency transmission (TODO)
- ⏳ Hardware testing (TODO)
- ⏳ Field testing (TODO)

### Encoding Methods

**Method 1: Fake Smart Meter Readings**
- Gateway data embedded in smart meter payload
- Format: [timestamp][energy_kwh][gateway_data]
- Looks like legitimate utility meter reading
- Broadcast addressing for wide distribution

**Method 2: Multi-Frequency Transmission**
- Transmit on multiple CENELEC frequencies
- Increases success rate
- Redundancy across bands

### PLC Frame Structure

Each PLC frame contains:
- Frame Control (1 byte): Data/Ack/Beacon
- Addressing (1 byte): Unicast/Broadcast/Multicast
- Source Address (2 bytes): Smart meter ID
- Destination Address (2 bytes): Target address
- Payload Length (2 bytes)
- Payload: Smart meter reading data
- CRC (2 bytes): Frame integrity

### CENELEC Bands

**CENELEC A (Europe):** 3-95 kHz
- Most common band
- Recommended frequencies: 40 kHz, 70 kHz, 100 kHz

**CENELEC B (Europe):** 95-125 kHz
- Secondary band
- Recommended frequencies: 100 kHz, 110 kHz

**CENELEC D (Europe):** 125-140 kHz
- Tertiary band
- Recommended frequencies: 130 kHz, 135 kHz

**FCC (US):** 10-490 kHz
- US standard
- Recommended frequencies: 100 kHz, 200 kHz, 300 kHz

**ARIB (Japan):** 10-450 kHz
- Japanese standard
- Recommended frequencies: 100 kHz, 200 kHz, 300 kHz

## Usage

```rust
use lumenlink_core::discovery::channels::PlcDiscoveryChannel;

// Default (CENELEC A)
let channel = PlcDiscoveryChannel::new();

// Specific band
let channel = PlcDiscoveryChannel::with_band(CenelecBand::A);

let gateways = channel.scan().await?;
```

## Encoding Gateway Info

```rust
use lumenlink_core::discovery::channels::plc::PlcEncoder;

let encoder = PlcEncoder::new();
let frame = encoder.encode_gateway_info(&gateway)?;
```

## Decoding PLC Signals

```rust
use lumenlink_core::discovery::channels::plc::PlcDecoder;

let mut decoder = PlcDecoder::new();
decoder.process_frame(frame)?;
let gateway = decoder.decode_gateway_info()?;
```

## Testing

```bash
cd core
cargo test plc
```

## Requirements

- **PLC Hardware**: G3-PLC modem for signal transmission/reception
- **Standards**: CENELEC A/B/D (Europe), FCC (US), ARIB (Japan)
- **Frequency**: 3-490 kHz (varies by region)

## Performance Targets

- Discovery time: 1-2 minutes
- Success rate: 70%+
- Stealth: ⭐⭐⭐⭐⭐ (looks like legitimate smart meter data)
- Power: Low (uses existing power lines)

## References

- [G3-PLC Standard](https://en.wikipedia.org/wiki/G3-PLC)
- [CENELEC Standard](https://en.wikipedia.org/wiki/CENELEC)
- [Power Line Communication](https://en.wikipedia.org/wiki/Power-line_communication)
