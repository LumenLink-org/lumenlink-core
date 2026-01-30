# Parasite Protocol Implementation

Parasite Protocol implementation for LumenLink using HTTP header smuggling.

**Website:** [lumenlink.org](https://lumenlink.org) · [Documentation](https://lumenlink.org/en/docs) · **API:** [api.lumenlink.org](https://api.lumenlink.org)

## Status

**Current:** Foundation implementation with HTTP header smuggling
**Next:** Optimize batching and add more CDN reflectors

## Architecture

```
ParasiteTransport
    ↓
ParasiteClient (HTTP client with header smuggling)
    ↓
ParasiteConnection (Request-based connection)
```

## Implementation Details

### Current Implementation

- ✅ HTTP header encoding/decoding (Base64 URL-safe)
- ✅ CDN reflector client with reqwest
- ✅ Automatic retry with different CDNs
- ✅ Header length validation
- ✅ Data chunking support
- ✅ Connection structure
- ⏳ Optimize batching logic (TODO)
- ⏳ Add more CDN reflectors (TODO)
- ⏳ Traffic shaping for stealth (TODO)

### How It Works

1. **Encoding**: Data is Base64 URL-safe encoded
2. **Request**: Encoded data is placed in `If-None-Match` HTTP header
3. **Reflection**: Request is sent to a CDN reflector (looks like cache validation)
4. **Response**: Server responds with data in `ETag` header
5. **Decoding**: Data is extracted and decoded from `ETag`

### Stealth Features

- Mimics legitimate browser cache validation requests
- Uses real CDN endpoints (jsdelivr, Cloudflare, unpkg)
- Standard HTTP headers (ETag/If-None-Match)
- Browser-like User-Agent
- Automatic retry across multiple CDNs

## Usage

```rust
use lumenlink_core::transports::ParasiteTransport;

// Default configuration
let transport = ParasiteTransport::new();

// Custom reflectors
let transport = ParasiteTransport::with_reflectors(vec![
    "https://cdn.example.com/resource".to_string(),
]);

let connection = transport.connect().await?;
```

## Configuration

```rust
use lumenlink_core::transports::parasite::ParasiteConfig;

let config = ParasiteConfig::default()
    .add_reflector("https://cdn.example.com".to_string());
```

## Testing

```bash
cd core
cargo test parasite
```

## Limitations

- HTTP headers have size limits (~4KB per request)
- Request-based (not persistent connection)
- Requires reflector server support
- Slower than direct connections

## References

- [HTTP/1.1 ETag Specification](https://www.rfc-editor.org/rfc/rfc7232.html)
- [Base64 URL-safe Encoding](https://www.rfc-editor.org/rfc/rfc4648.html)
