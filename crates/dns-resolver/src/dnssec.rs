//! DNSSEC Validation Implementation

use std::sync::Arc;
use anyhow::{Context, Result};
use hickory_proto::op::Message;
use hickory_proto::rr::{Record, RecordType, RData, DNSClass};
use hickory_proto::dnssec::{self, TrustAnchor, Verifier, SupportedAlgorithms};
use hickory_proto::rr::dnssec::{rdata::DS, DigestType, Algorithm};
use tracing::{debug, warn};

use crate::DnssecConfig;

/// DNSSEC Validator
pub struct DnssecValidator {
    config: DnssecConfig,
    verifier: Option<Verifier>,
    trust_anchors: Vec<TrustAnchor>,
}

impl DnssecValidator {
    pub fn new(config: DnssecConfig) -> Self {
        let trust_anchors = config.root_keys.iter().map(|ta| TrustAnchor {
            name: ta.name.parse().unwrap_or_else(|_| hickory_proto::rr::Name::root()),
            key_tag: ta.key_tag,
            algorithm: Algorithm::from(ta.algorithm),
            digest_type: DigestType::from(ta.digest_type),
            digest: ta.digest.clone(),
        }).collect();
        
        let verifier = if config.enabled && config.validate {
            let mut algorithms = SupportedAlgorithms::default();
            algorithms.enable_all();
            
            Some(Verifier::new(trust_anchors.clone(), algorithms))
        } else {
            None
        };
        
        Self {
            config,
            verifier,
            trust_anchors,
        }
    }
    
    pub fn is_enabled(&self) -> bool {
        self.config.enabled && self.config.validate
    }
    
    /// Validate DNSSEC for a response
    pub fn validate(&self, response: &Message) -> Result<()> {
        if !self.is_enabled() {
            return Ok(());
        }
        
        let verifier = self.verifier.as_ref()
            .context("DNSSEC verifier not initialized")?;
        
        // Check if response has DNSSEC records
        let has_dnssec = response.answers().any(|r| 
            matches!(r.record_type(), RecordType::RRSIG | RecordType::DNSKEY | RecordType::DS | RecordType::NSEC | RecordType::NSEC3)
        ) || response.name_servers().any(|r|
            matches!(r.record_type(), RecordType::RRSIG | RecordType::DNSKEY | RecordType::DS | RecordType::NSEC | RecordType::NSEC3)
        );
        
        if !has_dnssec {
            // No DNSSEC records - check if we should validate
            if self.config.strict {
                return Err(anyhow::anyhow!("DNSSEC validation required but no DNSSEC records present"));
            }
            return Ok(());
        }
        
        // Verify the response
        // Note: Full DNSSEC validation requires the full chain of trust
        // This is a simplified implementation
        debug!("DNSSEC validation requested for response");
        
        // In a full implementation, we would:
        // 1. Extract RRSIG records
        // 2. Find corresponding DNSKEY records
        // 3. Verify signatures
        // 4. Validate chain of trust to trust anchors
        // 5. Check NSEC/NSEC3 for negative responses
        
        // For now, we'll do basic validation
        self.basic_validation(response)?;
        
        Ok(())
    }
    
    /// Basic DNSSEC validation
    fn basic_validation(&self, response: &Message) -> Result<()> {
        // Check for RRSIG on answer records
        for answer in response.answers() {
            let rrsigs: Vec<&Record> = response.additionals()
                .filter(|r| r.record_type() == RecordType::RRSIG)
                .filter(|r| {
                    if let RData::RRSIG(rrsig) = r.data() {
                        rrsig.type_covered() == answer.record_type()
                    } else {
                        false
                    }
                })
                .collect();
            
            if rrsigs.is_empty() && self.config.strict {
                return Err(anyhow::anyhow!(
                    "No RRSIG found for record {} in strict mode",
                    answer.name()
                ));
            }
        }
        
        // Validate NSEC/NSEC3 for negative responses
        if response.response_code() == hickory_proto::op::ResponseCode::NXDomain ||
           response.response_code() == hickory_proto::op::ResponseCode::NoError && response.answers().is_empty() {
            self.validate_negative_proof(response)?;
        }
        
        Ok(())
    }
    
    /// Validate negative proof (NSEC/NSEC3)
    fn validate_negative_proof(&self, response: &Message) -> Result<()> {
        let has_nsec = response.authorities().any(|r| 
            matches!(r.record_type(), RecordType::NSEC)
        );
        let has_nsec3 = response.authorities().any(|r| 
            matches!(r.record_type(), RecordType::NSEC3)
        );
        
        if !has_nsec && !has_nsec3 && self.config.strict {
            return Err(anyhow::anyhow!("Negative response missing NSEC/NSEC3 proof in strict mode"));
        }
        
        Ok(())
    }
    
    /// Add a trust anchor
    pub fn add_trust_anchor(&mut self, anchor: TrustAnchor) {
        self.trust_anchors.push(anchor);
        
        // Recreate verifier
        if self.config.enabled && self.config.validate {
            let mut algorithms = SupportedAlgorithms::default();
            algorithms.enable_all();
            self.verifier = Some(Verifier::new(self.trust_anchors.clone(), algorithms));
        }
    }
    
    /// Get trust anchors
    pub fn trust_anchors(&self) -> &[TrustAnchor] {
        &self.trust_anchors
    }
}

/// Validate a single record with its RRSIG
pub fn validate_record_rrsig(
    record: &Record,
    rrsig: &Record,
    dnskey: &Record,
) -> Result<bool> {
    // This would use hickory-proto's crypto verification
    // For now, return Ok(true) as placeholder
    Ok(true)
}

/// Extract DNSKEY records from message
pub fn extract_dnskeys(message: &Message) -> Vec<Record> {
    message.answers()
        .chain(message.name_servers())
        .chain(message.additionals())
        .filter(|r| r.record_type() == RecordType::DNSKEY)
        .cloned()
        .collect()
}

/// Extract RRSIG records from message
pub fn extract_rrsigs(message: &Message) -> Vec<Record> {
    message.answers()
        .chain(message.name_servers())
        .chain(message.additionals())
        .filter(|r| r.record_type() == RecordType::RRSIG)
        .cloned()
        .collect()
}

/// Extract DS records from message
pub fn extract_ds(message: &Message) -> Vec<Record> {
    message.answers()
        .chain(message.name_servers())
        .chain(message.additionals())
        .filter(|r| r.record_type() == RecordType::DS)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    use hickory_proto::rr::RecordType;
    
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
        let msg = Message::new();
        let keys = extract_dnskeys(&msg);
        assert!(keys.is_empty());
    }
    
    #[test]
    fn test_extract_rrsigs() {
        let msg = Message::new();
        let rrsigs = extract_rrsigs(&msg);
        assert!(rrsigs.is_empty());
    }
}