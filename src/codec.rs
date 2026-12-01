use crate::gcounter::Delta;
use crate::multikey::KeyDelta;
use std::net::SocketAddr;

pub fn encode_delta(delta: &Delta) -> postcard::Result<Vec<u8>> { postcard::to_allocvec(delta) }
pub fn decode_delta(bytes: &[u8]) -> postcard::Result<Delta> { postcard::from_bytes(bytes) }
pub fn encode_key_delta(d: &KeyDelta) -> postcard::Result<Vec<u8>> { postcard::to_allocvec(d) }
pub fn decode_key_delta(bytes: &[u8]) -> postcard::Result<KeyDelta> { postcard::from_bytes(bytes) }

pub fn encode_peers(peers: &[SocketAddr]) -> postcard::Result<Vec<u8>> {
    postcard::to_allocvec(peers)
}

pub fn decode_peers(bytes: &[u8]) -> postcard::Result<Vec<SocketAddr>> {
    postcard::from_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_compact_bytes() {
        let delta = vec![(1, 42), (2, 100)];
        let bytes = encode_delta(&delta).unwrap();
        assert!(bytes.len() < 16);
        assert_eq!(decode_delta(&bytes).unwrap(), delta);
    }
}
