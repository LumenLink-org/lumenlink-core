# SSH Transport Implementation

SSH and Obfuscated-SSH transport implementation for LumenLink.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with obfuscation layer
**Next:** Complete SSH handshake and authentication

## Architecture

```
SshTransport
    ↓
SshClient (creates SSH connection)
    ↓
SshConnection (SSH channel with obfuscation)
```

## Implementation Details

### Current Implementation

- ✅ SSH connection structure
- ✅ Obfuscation layer (XOR mask + padding)
- ✅ Configuration system
- ✅ TCP connection handling
- ⏳ Complete SSH handshake (TODO)
- ⏳ Key exchange (TODO)
- ⏳ Authentication (password/key) (TODO)
- ⏳ Channel management (TODO)
- ⏳ Connection pooling (TODO)

### Obfuscation Layer

The obfuscation layer adds:
- **XOR Mask**: Cyclic XOR with a key to randomize data
- **Random Padding**: Variable-length padding at start and end
- **Protocol Obfuscation**: Makes SSH handshake look like random data

### Features

- Standard SSH tunneling
- Obfuscated-SSH with XOR mask
- Password and key authentication support
- Connection pooling ready
- Port forwarding ready

## Usage

```rust
use lumenlink_core::transports::SshTransport;

// Standard SSH
let transport = SshTransport::new(
    "1.2.3.4:22".parse().unwrap(),
    "example.com".to_string(),
    "username".to_string()
);

// Obfuscated SSH
let transport = SshTransport::new_obfuscated(
    "1.2.3.4:22".parse().unwrap(),
    "example.com".to_string(),
    "username".to_string(),
    vec![0x42, 0x13, 0x37] // Obfuscation key
);

let connection = transport.connect().await?;
```

## Configuration

```rust
use lumenlink_core::transports::ssh::SshConfig;

let config = SshConfig::new(addr, "example.com".to_string(), "user".to_string())
    .with_password("password".to_string())
    .with_obfuscation(vec![1, 2, 3, 4]);
```

## Testing

```bash
cd core
cargo test ssh
```

## Next Steps

1. **SSH Handshake**
   - Implement SSH version exchange
   - Key exchange (Diffie-Hellman)
   - Authentication

2. **Channel Management**
   - Open channels
   - Port forwarding
   - Data transfer

3. **Connection Pooling**
   - Reuse connections
   - Connection lifecycle management

## References

- [SSH Protocol RFC 4253](https://www.rfc-editor.org/rfc/rfc4253.html)
- [Obfuscated OpenSSH](https://github.com/brl/obfuscated-openssh)
