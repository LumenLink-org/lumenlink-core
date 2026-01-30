# LumenLink Core Library

The shared Rust library used by mobile applications and server components.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · [Architecture](https://lumenlink.org/en/about) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Modules

- **transports**: Transport protocols (MASQUE, XTLS, Parasite, SSH)
- **discovery**: Multi-channel unblockable discovery system
- **crypto**: Hybrid post-quantum cryptography
- **security**: Burner identities, compromise detection
- **shaping**: Traffic profiling and mimicry
- **mixnet**: Sphinx/Nym integration

## Building

```bash
cd core
cargo build
cargo test
```

## Usage

### Transport Selector

```rust
use lumenlink_core::transports::{TransportSelector, MasqueTransport, XtlsTransport};
use std::sync::Arc;
use std::net::SocketAddr;

let addr: SocketAddr = "1.2.3.4:443".parse().unwrap();

let selector = TransportSelector::new()
    .add_transport(Arc::new(XtlsTransport::new(addr, "example.com".to_string())))
    .add_transport(Arc::new(MasqueTransport::new(addr, "example.com".to_string())));

let connection = selector.race_connect().await?;
```

### Discovery Scanner

```rust
use lumenlink_core::discovery::MultiChannelScanner;

let scanner = MultiChannelScanner::new()
    .add_channel(Box::new(gps_channel))
    .add_channel(Box::new(fm_rds_channel));

let gateways = scanner.scan().await?;
```

### Cryptography

```rust
use lumenlink_core::crypto::{KeyManager, HybridKeyExchange};

let mut key_manager = KeyManager::new();
let session_key = key_manager.generate_session_key()?;

let exchange = HybridKeyExchange::new();
let shared_key = exchange.exchange().await?;
```

## Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_transport_selector
```

## Documentation

Generate documentation:

```bash
cargo doc --open
```

## Status

**Current Version:** 0.1.0

**Implementation Status:**
- ✅ Module structure complete
- ✅ Transport traits and placeholders
- ✅ Discovery system structure
- ✅ Cryptography structure
- ✅ Security features structure
- ⏳ Full transport implementations (in progress)
- ⏳ Full discovery channel implementations (in progress)
