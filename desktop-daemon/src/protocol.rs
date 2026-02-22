//! Protocol bindings generated from shared/protocol/packets.proto.

pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/supertouchpad.protocol.rs"));
}

pub fn decode_frame(buf: &[u8]) -> Result<pb::Frame, prost::DecodeError> {
    prost::Message::decode(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[test]
    fn round_trip_frame() {
        let frame = pb::Frame {
            seq: 42,
            ts_ms: 1234,
            flags: 1,
            moves: vec![pb::Movement {
                dx: 3,
                dy: -4,
                pressure: 120,
                tool: 1,
            }],
        };

        let bytes = frame.encode_to_vec();
        let decoded = decode_frame(&bytes).expect("decode");
        assert_eq!(decoded.seq, 42);
        assert_eq!(decoded.moves[0].dy, -4);
    }
}
