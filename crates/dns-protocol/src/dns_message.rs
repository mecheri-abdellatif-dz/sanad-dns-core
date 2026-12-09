//! DNS Message handling utilities

use hickory_proto::op::{Message, Query};
use hickory_proto::rr::{Name, RecordType, RecordClass};
use hickory_proto::edns::{EdnsOption, EdnsCode};
use std::net::IpAddr;

/// EDNS Client Subnet option
#[derive(Debug, Clone)]
pub struct EcsOption {
    pub address: IpAddr,
    pub source_prefix_length: u8,
    pub scope_prefix_length: u8,
}

impl EcsOption {
    /// Create ECS option from IP address
    pub fn new(address: IpAddr, source_prefix_length: u8) -> Self {
        let scope_prefix_length = match address {
            IpAddr::V4(_) => 0,
            IpAddr::V6(_) => 0,
        };
        Self {
            address,
            source_prefix_length,
            scope_prefix_length,
        }
    }
    
    /// Convert to EDNS option
    pub fn to_edns_option(&self) -> EdnsOption {
        let data = match self.address {
            IpAddr::V4(addr) => {
                let mut data = Vec::new();
                data.push(1); // FAMILY_INET
                data.push(self.source_prefix_length);
                data.push(self.scope_prefix_length);
                data.extend_from_slice(&addr.octets());
                data
            }
            IpAddr::V6(addr) => {
                let mut data = Vec::new();
                data.push(2); // FAMILY_INET6
                data.push(self.source_prefix_length);
                data.push(self.scope_prefix_length);
                data.extend_from_slice(&addr.octets());
                data
            }
        };
        EdnsOption::new(EdnsCode::ClientSubnet, data)
    }
}

/// Extract ECS from message
pub fn extract_ecs(message: &Message) -> Option<EcsOption> {
    if let Some(edns) = message.edns() {
        for option in edns.options() {
            if option.option_code() == EdnsCode::ClientSubnet {
                let data = option.data();
                if data.len() >= 4 {
                    let family = data[0];
                    let source_prefix = data[1];
                    let scope_prefix = data[2];
                    let address_data = &data[4..];
                    
                    let address = match family {
                        1 if address_data.len() == 4 => {
                            IpAddr::V4(std::net::Ipv4Addr::new(
                                address_data[0], address_data[1], address_data[2], address_data[3]
                            ))
                        }
                        2 if address_data.len() == 16 => {
                            let mut octets = [0u8; 16];
                            octets.copy_from_slice(address_data);
                            IpAddr::V6(std::net::Ipv6Addr::from(octets))
                        }
                        _ => continue,
                    };
                    
                    return Some(EcsOption {
                        address,
                        source_prefix_length: source_prefix,
                        scope_prefix_length: scope_prefix,
                    });
                }
            }
        }
    }
    None
}

/// Set ECS in message
pub fn set_ecs(message: &mut Message, ecs: EcsOption) {
    let option = ecs.to_edns_option();
    message.set_edns(Some(hickory_proto::op::Edns::new(
        1232, // UDP payload size
        false, // DO bit
        hickory_proto::op::ExtendedRCode::NoError,
        vec![option],
    )));
}

/// Extract query name and type from message
pub fn extract_query(message: &Message) -> Option<(Name, RecordType)> {
    message.queries().first().map(|q| (q.name().clone(), q.query_type()))
}

/// Create a DNS query message
pub fn create_query(
    id: u16,
    name: Name,
    record_type: RecordType,
    record_class: RecordClass,
    rd: bool,
    do_bit: bool,
) -> Message {
    let mut msg = Message::new();
    msg.set_id(id);
    msg.set_message_type(hickory_proto::op::MessageType::Query);
    msg.set_op_code(hickory_proto::op::OpCode::Query);
    msg.set_recursion_desired(rd);
    msg.set_checking_disabled(do_bit);
    msg.add_query(Query::new(name, record_type, record_class));
    
    if do_bit {
        msg.set_edns(Some(hickory_proto::op::Edns::new(1232, true, hickory_proto::op::ExtendedRCode::NoError, Vec::new())));
    }
    
    msg
}

/// Parse a DNS message from wire format
pub fn parse_message(data: &[u8]) -> anyhow::Result<Message> {
    Message::from_vec(data).map_err(Into::into)
}

/// Serialize a DNS message to wire format
pub fn serialize_message(message: &Message) -> anyhow::Result<Vec<u8>> {
    message.to_vec().map_err(Into::into)
}

/// Check if message is a valid DNS query
pub fn is_valid_query(message: &Message) -> bool {
    message.message_type() == hickory_proto::op::MessageType::Query
        && !message.queries().is_empty()
        && message.op_code() == hickory_proto::op::OpCode::Query
}

/// Get response code from message
pub fn response_code(message: &Message) -> hickory_proto::op::ResponseCode {
    message.response_code()
}

/// Set response code in message
pub fn set_response_code(message: &mut Message, rcode: hickory_proto::op::ResponseCode) {
    message.set_response_code(rcode);
}

/// Add answer records to response
pub fn add_answers(message: &mut Message, records: Vec<hickory_proto::rr::Record>) {
    for record in records {
        message.add_answer(record);
    }
}

/// Add authority records to response
pub fn add_authority(message: &mut Message, records: Vec<hickory_proto::rr::Record>) {
    for record in records {
        message.add_name_server(record);
    }
}

/// Add additional records to response
pub fn add_additional(message: &mut Message, records: Vec<hickory_proto::rr::Record>) {
    for record in records {
        message.add_additional(record);
    }
}

/// Truncate message to fit within size limit (for UDP)
pub fn truncate_message(message: &mut Message, max_size: usize) -> bool {
    let mut data = serialize_message(message).unwrap_or_default();
    if data.len() <= max_size {
        return false;
    }
    
    // Truncate by removing records from additional, then authority, then answer
    while data.len() > max_size {
        let truncated = false;
        
        if !message.additionals().is_empty() {
            message.additionals_mut().pop();
            truncated = true;
        } else if !message.name_servers().is_empty() {
            message.name_servers_mut().pop();
            truncated = true;
        } else if !message.answers().is_empty() {
            message.answers_mut().pop();
            truncated = true;
        } else {
            break;
        }
        
        data = serialize_message(message).unwrap_or_default();
        if truncated {
            message.set_truncated(true);
        }
    }
    
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::rr::{Name, RecordType, RecordClass};
    use std::net::IpAddr;
    
    #[test]
    fn test_create_query() {
        let msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::A,
            RecordClass::IN,
            true,
            true,
        );
        
        assert_eq!(msg.id(), 1234);
        assert!(msg.recursion_desired());
        assert!(msg.checking_disabled());
        assert_eq!(msg.queries().len(), 1);
    }
    
    #[test]
    fn test_ecs_option() {
        let ecs = EcsOption::new("192.0.2.1".parse().unwrap(), 24);
        assert_eq!(ecs.source_prefix_length, 24);
        
        let option = ecs.to_edns_option();
        assert_eq!(option.option_code(), EdnsCode::ClientSubnet);
    }
    
    #[test]
    fn test_extract_query() {
        let mut msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::AAAA,
            RecordClass::IN,
            true,
            false,
        );
        
        let extracted = extract_query(&msg);
        assert!(extracted.is_some());
        let (name, rtype) = extracted.unwrap();
        assert_eq!(name.to_string(), "example.com.");
        assert_eq!(rtype, RecordType::AAAA);
    }
    
    #[test]
    fn test_parse_serialize() {
        let msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::A,
            RecordClass::IN,
            true,
            true,
        );
        
        let data = serialize_message(&msg).unwrap();
        let parsed = parse_message(&data).unwrap();
        
        assert_eq!(parsed.id(), 1234);
        assert_eq!(parsed.queries().len(), 1);
    }
    
    #[test]
    fn test_is_valid_query() {
        let mut msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::A,
            RecordClass::IN,
            true,
            false,
        );
        
        assert!(is_valid_query(&msg));
        
        msg.set_message_type(hickory_proto::op::MessageType::Response);
        assert!(!is_valid_query(&msg));
    }
}