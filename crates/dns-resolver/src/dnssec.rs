//! DNSSEC Validation Implementation

use anyhow::{Context, Result};
use hickory_proto::dnssec::rdata::DNSSECRData;
use hickory_proto::dnssec::SupportedAlgorithms;
use hickory_proto::op::{Message, ResponseCode};
use hickory_proto::rr::{RData, Record, RecordType};
use tracing::debug;

use crate::resolver::{DnssecConfig, TrustAnchor};

/// DNSSEC Validator
pub struct DnssecValidator {
    config: DnssecConfig,
    trust_anchors: Vec<TrustAnchor>,
    algorithms: SupportedAlgorithms,
    enabled: bool,
}

impl DnssecValidator {
    pub fn new(config: DnssecConfig) -> Self {
        let algorithms = if config.enabled && config.validate {
            SupportedAlgorithms::all()
        } else {
            SupportedAlgorithms::default()
        };

        Self {
            trust_anchors: config.root_keys.clone(),
            algorithms,
            enabled: config.enabled && config.validate,
            config,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Validate DNSSEC for a response
    pub fn validate(&self, response: &Message) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        // Check if response has DNSSEC records
        let has_dnssec = response.answers.iter().any(|r| {
            matches!(
                r.record_type(),
                RecordType::RRSIG
                    | RecordType::DNSKEY
                    | RecordType::DS
                    | RecordType::NSEC
                    | RecordType::NSEC3
            )
        }) || response.authorities.iter().any(|r| {
            matches!(
                r.record_type(),
                RecordType::RRSIG
                    | RecordType::DNSKEY
                    | RecordType::DS
                    | RecordType::NSEC
                    | RecordType::NSEC3
            )
        });

        if !has_dnssec {
            // No DNSSEC records - check if we should validate
            if self.config.strict {
                return Err(anyhow::anyhow!(
                    "DNSSEC validation required but no DNSSEC records present"
                ));
            }
            return Ok(());
        }

        // Verify the response
        // Note: Full DNSSEC validation requires the full chain of trust
        // This is a simplified implementation
        debug!("DNSSEC validation requested for response");

        // For now, we'll do basic validation
        self.basic_validation(response)?;

        Ok(())
    }

    /// Basic DNSSEC validation
    fn basic_validation(&self, response: &Message) -> Result<()> {
        // Check for RRSIG on answer records
        for answer in response.answers.iter() {
            let rrsigs: Vec<&Record> = response
                .additionals
                .iter()
                .filter(|r| r.record_type() == RecordType::RRSIG)
                .filter(|r| {
                    if let RData::DNSSEC(DNSSECRData::RRSIG(rrsig)) = &r.data {
                        rrsig.input().type_covered == answer.record_type()
                    } else {
                        false
                    }
                })
                .collect();

            if rrsigs.is_empty() && self.config.strict {
                return Err(anyhow::anyhow!(
                    "No RRSIG found for record {} in strict mode",
                    answer.name
                ));
            }
        }

        // Validate NSEC/NSEC3 for negative responses
        if response.metadata.response_code == ResponseCode::NXDomain
            || (response.metadata.response_code == ResponseCode::NoError
                && response.answers.is_empty())
        {
            self.validate_negative_proof(response)?;
        }

        Ok(())
    }

    /// Validate negative proof (NSEC/NSEC3)
    fn validate_negative_proof(&self, response: &Message) -> Result<()> {
        let has_nsec = response
            .authorities
            .iter()
            .any(|r| matches!(r.record_type(), RecordType::NSEC));
        let has_nsec3 = response
            .authorities
            .iter()
            .any(|r| matches!(r.record_type(), RecordType::NSEC3));

        if !has_nsec && !has_nsec3 && self.config.strict {
            return Err(anyhow::anyhow!(
                "Negative response missing NSEC/NSEC3 proof in strict mode"
            ));
        }

        Ok(())
    }

    /// Add a trust anchor
    pub fn add_trust_anchor(&mut self, anchor: TrustAnchor) {
        self.trust_anchors.push(anchor);
    }

    /// Get trust anchors
    pub fn trust_anchors(&self) -> &[TrustAnchor] {
        &self.trust_anchors
    }
}

/// Validate a single record with its RRSIG
pub fn validate_record_rrsig(_record: &Record, _rrsig: &Record, _dnskey: &Record) -> Result<bool> {
    // This would use hickory-proto's crypto verification
    // For now, return Ok(true) as placeholder
    Ok(true)
}

/// Extract DNSKEY records from message
pub fn extract_dnskeys(message: &Message) -> Vec<Record> {
    message
        .answers
        .iter()
        .chain(message.authorities.iter())
        .chain(message.additionals.iter())
        .filter(|r| r.record_type() == RecordType::DNSKEY)
        .cloned()
        .collect()
}

/// Extract RRSIG records from message
pub fn extract_rrsigs(message: &Message) -> Vec<Record> {
    message
        .answers
        .iter()
        .chain(message.authorities.iter())
        .chain(message.additionals.iter())
        .filter(|r| r.record_type() == RecordType::RRSIG)
        .cloned()
        .collect()
}

/// Extract DS records from message
pub fn extract_ds(message: &Message) -> Vec<Record> {
    message
        .answers
        .iter()
        .chain(message.authorities.iter())
        .chain(message.additionals.iter())
        .filter(|r| r.record_type() == RecordType::DS)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::{Message, MessageType, OpCode};

    #[test]
    fn test_dnssec_validator_disabled() {
        let config = DnssecConfig {
            enabled: false,
            validate: false,
            strict: false,
            trust_anchors: Vec::new(),
            root_keys: Vec::new(),
        };

        let validator = DnssecValidator::new(config);
        assert!(!validator.is_enabled());
    }

    #[test]
    fn test_dnssec_validator_enabled() {
        let config = DnssecConfig {
            enabled: true,
            validate: true,
            strict: false,
            trust_anchors: Vec::new(),
            root_keys: Vec::new(),
        };

        let validator = DnssecValidator::new(config);
        assert!(validator.is_enabled());
    }

    #[test]
    fn test_extract_dnskeys() {
        let msg = Message::new(0, MessageType::Query, OpCode::Query);
        let keys = extract_dnskeys(&msg);
        assert!(keys.is_empty());
    }

    #[test]
    fn test_extract_rrsigs() {
        let msg = Message::new(0, MessageType::Query, OpCode::Query);
        let rrsigs = extract_rrsigs(&msg);
        assert!(rrsigs.is_empty());
    }
}
