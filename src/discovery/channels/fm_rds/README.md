# FM RDS Discovery Channel

FM RDS (Radio Data System) discovery channel implementation for LumenLink.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with RDS group encoding/decoding
**Next:** SDR integration for signal transmission/reception

## Architecture

```
FmRdsDiscoveryChannel
    ↓
FmRdsDecoder (decodes RDS groups from FM signals)
    ↓
GatewayInfo (extracted gateway information)
```

## Implementation Details

### Current Implementation

- ✅ RDS group structures (0A, 2A, 4A)
- ✅ Program ID (PI) encoding/decoding
- ✅ Radio Text (RT) encoding/decoding
- ✅ Clock Time (CT) encoding/decoding
- ✅ Group encoder/decoder
- ✅ Gateway info serialization
- ⏳ SDR integration (HackRF One) (TODO)
- ⏳ FM signal demodulation (TODO)
- ⏳ RDS subcarrier extraction (TODO)
- ⏳ Field testing (TODO)

### Encoding Methods

**Method 1: Program ID (PI) - Group 0A**
- 16-bit PI code
- Encodes IP address (first two octets)
- Looks like legitimate station identifier

**Method 2: Radio Text (RT) - Group 2A**
- 64 characters per group
- Base64-encoded gateway JSON
- Appears as "Now Playing" text

**Method 3: Clock Time (CT) - Group 4A**
- Time offset encoding
- Encodes port number
- Looks like legitimate time broadcast

### RDS Group Structure

Each RDS group contains:
- Block 1: Program ID (16 bits)
- Block 2: Group type + PTY (16 bits)
- Block 3 & 4: Group-specific data (16 bits each)

### Redundancy

- Multiple Group 2A messages for large data
- PI and CT provide backup encoding
- Error correction via redundancy

## Usage

```rust
use lumenlink_core::discovery::channels::FmRdsDiscoveryChannel;

let channel = FmRdsDiscoveryChannel::new(88.5); // 88.5 MHz
let gateways = channel.scan().await?;
```

## Encoding Gateway Info

```rust
use lumenlink_core::discovery::channels::fm_rds::FmRdsEncoder;

let encoder = FmRdsEncoder::new(88.5);
let groups = encoder.encode_gateway_info(&gateway)?;
```

## Decoding RDS Signals

```rust
use lumenlink_core::discovery::channels::fm_rds::FmRdsDecoder;

let mut decoder = FmRdsDecoder::new();
decoder.process_group(group)?;
let gateway = decoder.decode_gateway_info()?;
```

## Testing

```bash
cd core
cargo test fm_rds
```

## Requirements

- **SDR Hardware**: HackRF One or RTL-SDR for signal transmission/reception
- **FM Frequency**: 88-108 MHz (varies by region)
- **RDS Subcarrier**: 57 kHz above carrier

## Performance Targets

- Discovery time: 30-60 seconds
- Success rate: 90%+
- Stealth: ⭐⭐⭐⭐ (looks like legitimate radio station)
- Power: Medium

## References

- [RDS Standard EN 50067](https://en.wikipedia.org/wiki/Radio_Data_System)
- [RDS Group Types](https://en.wikipedia.org/wiki/Radio_Data_System#RDS_group_types)
- [HackRF One](https://greatscottgadgets.com/hackrf/)
