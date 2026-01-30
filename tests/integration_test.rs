//! Integration tests for LumenLink core library

use lumenlink_core::*;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
async fn test_transport_selector_integration() {
    use transports::{TransportSelector, TransportPriority, MasqueTransport, XtlsTransport};
    
    let addr: SocketAddr = "127.0.0.1:443".parse().unwrap();
    
    let selector = TransportSelector::new()
        .add_transport(Arc::new(XtlsTransport::new(addr, "example.com".to_string())))
        .add_transport(Arc::new(MasqueTransport::new(addr, "example.com".to_string())))
        .with_timeout(Duration::from_millis(100));
    
    // Should timeout since transports aren't implemented yet
    let result = selector.race_connect().await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_discovery_scanner_integration() {
    use discovery::{MultiChannelScanner, GatewayInfo};
    use discovery::channels::MockDiscoveryChannel;
    
    let gateway = GatewayInfo::new_test(
        "1.2.3.4".to_string(),
        443,
        vec!["masque".to_string(), "xtls".to_string()],
    );
    
    let scanner = MultiChannelScanner::new()
        .add_channel(Box::new(MockDiscoveryChannel::new(
            "test_channel".to_string(),
            vec![gateway],
        )));
    
    let result = scanner.scan().await.unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].ip_address, "1.2.3.4");
}

#[tokio::test]
async fn test_crypto_integration() {
    use crypto::{KeyManager, HybridKeyExchange};
    
    // Test key manager
    let mut key_manager = KeyManager::new();
    let key1 = key_manager.generate_session_key().unwrap();
    let key2 = key_manager.generate_session_key().unwrap();
    
    // Same key until rotation
    assert_eq!(key1.as_bytes(), key2.as_bytes());
    
    // Force rotation
    key_manager.force_rotation().unwrap();
    let key3 = key_manager.generate_session_key().unwrap();
    assert_ne!(key1.as_bytes(), key3.as_bytes());
    
    // Test hybrid key exchange
    let exchange = HybridKeyExchange::new();
    let session_key = exchange.exchange().await.unwrap();
    assert_eq!(session_key.len(), 32);
}

#[tokio::test]
async fn test_security_features() {
    use security::BurnerIdentity;
    
    let mut identity = BurnerIdentity::new();
    let mac1 = identity.wifi_mac();
    
    // Rotate identity
    identity.rotate();
    let mac2 = identity.wifi_mac();
    
    // MACs should be different after rotation
    assert_ne!(mac1, mac2);
}

#[tokio::test]
async fn test_traffic_shaping() {
    use shaping::{TrafficShaper, TrafficProfile};
    
    let profile = TrafficProfile::zoom_profile();
    let shaper = TrafficShaper::new(profile);
    
    let data = b"test packet data";
    let shaped = shaper.shape_packet(data).unwrap();
    
    // Should return data (placeholder implementation)
    assert_eq!(data, shaped.as_slice());
}

#[tokio::test]
async fn test_dtv_plc_discovery_channels() {
    use discovery::{GatewayInfo, channels::{DtvDiscoveryChannel, PlcDiscoveryChannel}};
    
    // DTV channel: power_metadata
    let dtv = DtvDiscoveryChannel::new();
    let dtv_meta = dtv.power_metadata();
    assert!(dtv_meta.power_mw.is_some());
    assert_eq!(dtv_meta.battery_impact.as_deref(), Some("medium"));
    
    // PLC channel: power_metadata
    let plc = PlcDiscoveryChannel::new();
    let plc_meta = plc.power_metadata();
    assert!(plc_meta.power_mw.is_some());
    assert_eq!(plc_meta.battery_impact.as_deref(), Some("high"));
    
    // DTV/PLC encode-decode roundtrip
    use discovery::channels::dtv::{DtvEncoder, DtvDecoder, TsPacket};
    use discovery::channels::plc::{PlcEncoder, PlcDecoder};
    
    let gateway = GatewayInfo::new_test("10.0.0.1".to_string(), 443, vec!["masque".to_string()]);
    
    // DTV: encode -> decode
    let dtv_encoder = DtvEncoder::new();
    let base_packets: Vec<TsPacket> = (0..50).map(|i| TsPacket::new(0x0010 + (i % 10))).collect();
    let encoded_packets = dtv_encoder.encode_gateway_info(&gateway, &base_packets).unwrap();
    let mut dtv_decoder = DtvDecoder::new();
    for pkt in encoded_packets {
        dtv_decoder.process_packet(pkt).unwrap();
    }
    assert!(dtv_decoder.has_complete_data());
    let dtv_decoded = dtv_decoder.decode_gateway_info().unwrap();
    assert_eq!(dtv_decoded.ip_address, gateway.ip_address);
    
    // PLC: encode -> decode
    let plc_encoder = PlcEncoder::new();
    let plc_frame = plc_encoder.encode_gateway_info(&gateway).unwrap();
    let mut plc_decoder = PlcDecoder::new();
    plc_decoder.process_frame(plc_frame).unwrap();
    assert!(plc_decoder.has_complete_data());
    let plc_decoded = plc_decoder.decode_gateway_info().unwrap();
    assert_eq!(plc_decoded.ip_address, gateway.ip_address);
}
