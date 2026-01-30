//! Hybrid Post-Quantum Key Exchange
//!
//! Combines X25519 (Classical) and Kyber768 (Post-Quantum) for key encapsulation.

use anyhow::{Context, Result};
use rand::rngs::OsRng;
use x25519_dalek::{EphemeralSecret, PublicKey as XPublicKey};
use kyber::{self, keypair, encapsulate, decapsulate};
use ring::digest::{self, SHA256};

/// Hybrid key exchange (X25519 + Kyber768)
pub struct HybridKeyExchange;

/// Client side of the hybrid handshake
pub struct ClientHandshake {
    x_secret: EphemeralSecret,
    kyber_secret: [u8; kyber::KYBER_SECRETKEYBYTES],
}

/// Server side of the hybrid handshake
pub struct ServerHandshake {
    x_secret: EphemeralSecret,
}

impl HybridKeyExchange {
    /// Step 1: Client initiates handshake
    pub fn client_init() -> (ClientHandshake, Vec<u8>) {
        let mut rng = OsRng;
        
        // Generate X25519 ephemeral key
        let x_secret = EphemeralSecret::random_from_rng(&mut rng);
        let x_public = XPublicKey::from(&x_secret);
        
        // Generate Kyber768 keypair
        let (kyber_pk, kyber_secret) = keypair(&mut rng);
        
        // Combined client public data: [X25519_PK (32)][Kyber_PK (1184)]
        let mut public_data = Vec::with_capacity(32 + kyber::KYBER_PUBLICKEYBYTES);
        public_data.extend_from_slice(x_public.as_bytes());
        public_data.extend_from_slice(&kyber_pk);
        
        (ClientHandshake { x_secret, kyber_secret }, public_data)
    }

    /// Step 2: Server responds to client initiation
    pub fn server_respond(client_public_data: &[u8]) -> Result<(Vec<u8>, [u8; 32])> {
        if client_public_data.len() < 32 + kyber::KYBER_PUBLICKEYBYTES {
            return Err(anyhow::anyhow!("Invalid client public data length"));
        }
        
        let mut rng = OsRng;
        
        // Extract client public keys
        let (client_x_pk_bytes, client_kyber_pk_bytes) = client_public_data.split_at(32);
        let client_x_pk = XPublicKey::from(*array_ref(client_x_pk_bytes, 0, 32));
        
        // Generate server X25519 key
        let server_x_secret = EphemeralSecret::random_from_rng(&mut rng);
        let server_x_public = XPublicKey::from(&server_x_secret);
        
        // Perform Kyber encapsulation
        let (kyber_ct, kyber_ss) = encapsulate(client_kyber_pk_bytes, &mut rng)
            .map_err(|_| anyhow::anyhow!("Kyber encapsulation failed"))?;
        
        // Derive X25519 shared secret
        let x_ss = server_x_secret.diffie_hellman(&client_x_pk);
        
        // Derive final session key: SHA256(X_SS || Kyber_SS)
        let mut hasher = digest::Context::new(&SHA256);
        hasher.update(x_ss.as_bytes());
        hasher.update(&kyber_ss);
        let mut session_key = [0u8; 32];
        session_key.copy_from_slice(hasher.finish().as_ref());
        
        // Combined server response: [X25519_PK (32)][Kyber_CT (1088)]
        let mut response_data = Vec::with_capacity(32 + kyber::KYBER_CIPHERTEXTBYTES);
        response_data.extend_from_slice(server_x_public.as_bytes());
        response_data.extend_from_slice(&kyber_ct);
        
        Ok((response_data, session_key))
    }

    /// Step 3: Client completes handshake
    pub fn client_complete(handshake: ClientHandshake, server_response: &[u8]) -> Result<[u8; 32]> {
        if server_response.len() < 32 + kyber::KYBER_CIPHERTEXTBYTES {
            return Err(anyhow::anyhow!("Invalid server response length"));
        }
        
        // Extract server public keys
        let (server_x_pk_bytes, server_kyber_ct_bytes) = server_response.split_at(32);
        let server_x_pk = XPublicKey::from(*array_ref(server_x_pk_bytes, 0, 32));
        
        // Decapsulate Kyber secret
        let kyber_ss = decapsulate(server_kyber_ct_bytes, &handshake.kyber_secret)
            .map_err(|_| anyhow::anyhow!("Kyber decapsulation failed"))?;
        
        // Derive X25519 shared secret
        let x_ss = handshake.x_secret.diffie_hellman(&server_x_pk);
        
        // Derive final session key: SHA256(X_SS || Kyber_SS)
        let mut hasher = digest::Context::new(&SHA256);
        hasher.update(x_ss.as_bytes());
        hasher.update(&kyber_ss);
        let mut session_key = [0u8; 32];
        session_key.copy_from_slice(hasher.finish().as_ref());
        
        Ok(session_key)
    }
}

/// Helper to convert slice to array reference
fn array_ref<T, const N: usize>(slice: &[T], offset: usize, _len: usize) -> &[T; N] {
    slice[offset..offset + N].try_into().expect("Slice to array conversion failed")
}

impl HybridKeyExchange {
    /// Create new hybrid key exchange (deprecated, use client_init/server_respond)
    pub fn new() -> Self {
        Self
    }
    
    /// Perform a full local exchange test
    pub async fn exchange(&self) -> Result<[u8; 32]> {
        let (client_hs, client_init_data) = Self::client_init();
        let (server_resp, server_key) = Self::server_respond(&client_init_data)?;
        let client_key = Self::client_complete(client_hs, &server_resp)?;
        
        if client_key == server_key {
            Ok(client_key)
        } else {
            Err(anyhow::anyhow!("Handshake key mismatch"))
        }
    }
}

impl Default for HybridKeyExchange {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_hybrid_key_exchange() {
        let exchange = HybridKeyExchange::new();
        let key = exchange.exchange().await.unwrap();
        
        // Key should be 32 bytes
        assert_eq!(key.len(), 32);
        
        // Key should not be all zeros
        assert!(key.iter().any(|&b| b != 0));
    }
}
