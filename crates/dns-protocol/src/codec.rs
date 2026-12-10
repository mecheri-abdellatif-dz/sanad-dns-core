//! DNS Codec for encoding/decoding messages

use bytes::{Buf, BytesMut};
use hickory_proto::op::Message;
use std::io;
use tokio_util::codec::{Decoder, Encoder};

/// DNS UDP Codec
pub struct DnsUdpCodec;

impl Decoder for DnsUdpCodec {
    type Item = Message;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.is_empty() {
            return Ok(None);
        }

        match Message::from_vec(src) {
            Ok(msg) => {
                src.clear();
                Ok(Some(msg))
            }
            Err(e) => Err(io::Error::new(io::ErrorKind::InvalidData, e)),
        }
    }
}

impl Encoder<Message> for DnsUdpCodec {
    type Error = io::Error;

    fn encode(&mut self, item: Message, dst: &mut BytesMut) -> Result<(), Self::Error> {
        let buf = item
            .to_vec()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        dst.extend_from_slice(&buf);
        Ok(())
    }
}

/// DNS TCP Codec (length-prefixed)
pub struct DnsTcpCodec;

impl Decoder for DnsTcpCodec {
    type Item = Message;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.len() < 2 {
            return Ok(None);
        }

        let len = u16::from_be_bytes([src[0], src[1]]) as usize;
        if src.len() < 2 + len {
            return Ok(None);
        }

        let data = &src[2..2 + len];
        let msg =
            Message::from_vec(data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        src.advance(2 + len);
        Ok(Some(msg))
    }
}

impl Encoder<Message> for DnsTcpCodec {
    type Error = io::Error;

    fn encode(&mut self, item: Message, dst: &mut BytesMut) -> Result<(), Self::Error> {
        let buf = item
            .to_vec()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let len = (buf.len() as u16).to_be_bytes();
        dst.extend_from_slice(&len);
        dst.extend_from_slice(&buf);
        Ok(())
    }
}

/// DNS DoH Codec (HTTP message body)
pub struct DnsDohCodec;

impl DnsDohCodec {
    pub fn decode_request(body: &[u8]) -> Result<Message, io::Error> {
        Message::from_vec(body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn encode_response(msg: &Message) -> Result<Vec<u8>, io::Error> {
        msg.to_vec()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// DNS DoT Codec (same as TCP)
pub type DnsDotCodec = DnsTcpCodec;

/// DNS DoQ Codec (length-prefixed on QUIC streams)
pub struct DnsDoqCodec;

impl DnsDoqCodec {
    pub fn decode(data: &[u8]) -> Result<Message, io::Error> {
        if data.len() < 2 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Message too short",
            ));
        }

        let len = u16::from_be_bytes([data[0], data[1]]) as usize;
        if data.len() < 2 + len {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Incomplete message",
            ));
        }

        let msg_data = &data[2..2 + len];
        Message::from_vec(msg_data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn encode(msg: &Message) -> Result<Vec<u8>, io::Error> {
        let buf = msg
            .to_vec()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let mut result = Vec::with_capacity(2 + buf.len());
        let len = (buf.len() as u16).to_be_bytes();
        result.extend_from_slice(&len);
        result.extend_from_slice(&buf);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;
    use hickory_proto::op::Message;
    use hickory_proto::rr::{Name, RecordClass, RecordType};

    fn create_test_message() -> Message {
        let mut msg = Message::new();
        msg.set_id(1234);
        msg.set_message_type(hickory_proto::op::MessageType::Query);
        msg.add_query(hickory_proto::op::Query::query(
            "example.com".parse().unwrap(),
            RecordType::A,
        ));
        msg
    }

    #[test]
    fn test_udp_codec_encode_decode() {
        let msg = create_test_message();
        let mut codec = DnsUdpCodec;
        let mut buf = BytesMut::new();

        codec.encode(msg.clone(), &mut buf).unwrap();
        let decoded = codec.decode(&mut buf).unwrap().unwrap();

        assert_eq!(decoded.id(), msg.id());
        assert_eq!(decoded.queries().len(), msg.queries().len());
    }

    #[test]
    fn test_tcp_codec_encode_decode() {
        let msg = create_test_message();
        let mut codec = DnsTcpCodec;
        let mut buf = BytesMut::new();

        codec.encode(msg.clone(), &mut buf).unwrap();
        let decoded = codec.decode(&mut buf).unwrap().unwrap();

        assert_eq!(decoded.id(), msg.id());
        assert_eq!(decoded.queries().len(), msg.queries().len());
    }

    #[test]
    fn test_doq_codec() {
        let msg = create_test_message();
        let encoded = DnsDoqCodec::encode(&msg).unwrap();
        let decoded = DnsDoqCodec::decode(&encoded).unwrap();

        assert_eq!(decoded.id(), msg.id());
    }
}
