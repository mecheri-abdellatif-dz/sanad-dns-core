//! DNS Message handling utilities

use std::net::IpAddr;

use hickory_proto::op::{Edns, Message, Query};
use hickory_proto::rr::{DNSClass, Name, RecordType};
use hickory_proto::rr::rdata::opt::{ClientSubnet, EdnsCode, EdnsOption};

/// EDNS Client Subnet option
#[derive(Debug, Clone)]
pub struct EcsOption {
    pub address: IpAddr,
    pub source_prefix_length: u8,
    pub scope_prefix_length: u8,
}

impl EcsOption {
    /// Create ECS option from IP address
    pub fn new(address: std::net::IpAddr, source_prefix_length: u8) -> Self {
        Self {
            address,
            source_prefix_length,
            scope_prefix_length: 0,
        }
    }
    
    /// Convert to Hickory's typed EDNS client-subnet option.
    pub fn to_edns_option(&self) -> EdnsOption {
        EdnsOption::Subnet(ClientSubnet::new(
            self.address,
            self.source_prefix_length,
            self.scope_prefix_length,
        ))
    }
}

/// Extract ECS from message
pub fn extract_ecs(message: &Message) -> Option<EcsOption> {
    let edns = message.edns.as_ref()?;
    let EdnsOption::Subnet(subnet) = edns.options().get(EdnsCode::Subnet)? else {
        return None;
    };

    Some(EcsOption {
        address: subnet.addr(),
        source_prefix_length: subnet.source_prefix(),
        scope_prefix_length: subnet.scope_prefix(),
    })
}

/// Set ECS in message while preserving the existing EDNS flags and options.
pub fn set_ecs(message: &mut Message, ecs: EcsOption) {
    let option = ecs.to_edns_option();
    if let Some(edns) = message.edns.as_mut() {
        edns.options_mut().remove(EdnsCode::Subnet);
        edns.options_mut().insert(option);
    } else {
        let mut edns = Edns::new();
        edns.set_max_payload(1232);
        edns.options_mut().insert(option);
        message.set_edns(edns);
    }
}

/// Extract query name and type from message
pub fn extract_query(message: &Message) -> Option<(Name, RecordType)> {
    message.queries.first().map(|q| (q.name().clone(), q.query_type()))
}

/// Create a DNS query message
pub fn create_query(
    id: u16,
    name: Name,
    record_type: RecordType,
    record_class: DNSClass,
    rd: bool,
    do_bit: bool,
) -> Message {
    let mut msg = Message::new(
        id,
        hickory_proto::op::MessageType::Query,
        hickory_proto::op::OpCode::Query,
    );
    msg.metadata.recursion_desired = rd;

    let mut query = Query::query(name, record_type);
    query.set_query_class(record_class);
    msg.add_query(query);
    
    if do_bit {
        let mut edns = Edns::new();
        edns.set_max_payload(1232);
        edns.set_dnssec_ok(true);
        msg.set_edns(edns);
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
    message.metadata.message_type == hickory_proto::op::MessageType::Query
        && !message.queries.is_empty()
        && message.metadata.op_code == hickory_proto::op::OpCode::Query
}

/// Get response code from message
pub fn response_code(message: &Message) -> hickory_proto::op::ResponseCode {
    message.metadata.response_code
}

/// Set response code in message
pub fn set_response_code(message: &mut Message, rcode: hickory_proto::op::ResponseCode) {
    message.metadata.response_code = rcode;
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
        message.add_authority(record);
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
        let mut truncated = false;
        
        if !message.additionals.is_empty() {
            message.additionals.pop();
            truncated = true;
        } else if !message.authorities.is_empty() {
            message.authorities.pop();
            truncated = true;
        } else if !message.answers.is_empty() {
            message.answers.pop();
            truncated = true;
        } else {
            break;
        }
        
        data = serialize_message(message).unwrap_or_default();
        if truncated {
            message.metadata.truncation = true;
        }
    }
    
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::rr::{Name, RecordType, DNSClass};
    use std::net::IpAddr;
    
    #[test]
    fn test_create_query() {
        let msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::A,
            DNSClass::IN,
            true,
            true,
        );
        
        assert_eq!(msg.metadata.id, 1234);
        assert!(msg.metadata.recursion_desired);
        assert!(!msg.metadata.checking_disabled);
        assert!(msg.edns.as_ref().is_some_and(|edns| edns.flags().dnssec_ok));
        assert_eq!(msg.queries.len(), 1);
    }
    
    #[test]
    fn test_ecs_option() {
        let ecs = EcsOption::new("192.0.2.1".parse().unwrap(), 24);
        assert_eq!(ecs.source_prefix_length, 24);
        
        let option = ecs.to_edns_option();
        assert!(matches!(option, EdnsOption::Subnet(_)));
    }
    
    #[test]
    fn test_extract_query() {
        let mut msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::AAAA,
            DNSClass::IN,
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
            DNSClass::IN,
            true,
            true,
        );
        
        let data = serialize_message(&msg).unwrap();
        let parsed = parse_message(&data).unwrap();
        
        assert_eq!(parsed.metadata.id, 1234);
        assert_eq!(parsed.queries.len(), 1);
    }
    
    #[test]
    fn test_is_valid_query() {
        let mut msg = create_query(
            1234,
            "example.com".parse().unwrap(),
            RecordType::A,
            DNSClass::IN,
            true,
            false,
        );
        
        assert!(is_valid_query(&msg));
        
        msg.metadata.message_type = hickory_proto::op::MessageType::Response;
        assert!(!is_valid_query(&msg));
    }
}