//! Policy Evaluator

use std::sync::Arc;
use anyhow::Result;
use tracing::debug;
use hickory_proto::op::Message;
use hickory_proto::rr::RecordType;

use crate::policy::{ClientPolicy, PolicyResult, PolicyAction};

/// Policy Evaluator
pub struct PolicyEvaluator;

impl PolicyEvaluator {
    pub fn new() -> Self {
        Self
    }
    
    /// Evaluate a query against client policy
    pub fn evaluate(
        &self,
        query: &Message,
        context: &dns_engine::context::QueryContext,
        policy: &ClientPolicy,
    ) -> PolicyResult {
        // Check schedule
        if !policy.check_schedule(chrono::Local::now().fixed_offset()) {
            return PolicyResult {
                action: PolicyAction::Block,
                reason: "Outside allowed schedule".to_string(),
                matched_rule: Some("schedule".to_string()),
            };
        }
        
        // Check filtering disabled
        if !policy.filtering {
            return PolicyResult {
                action: PolicyAction::Allow,
                reason: "Filtering disabled".to_string(),
                matched_rule: None,
            };
        }
        
        // Check each question
        for question in query.queries() {
            let domain = question.name().to_string();
            let qtype = question.query_type();
            
            // Check allowed domains
            if policy.is_domain_allowed(&domain) {
                return PolicyResult {
                    action: PolicyAction::Allow,
                    reason: "Domain in allowlist".to_string(),
                    matched_rule: Some("allowlist".to_string()),
                };
            }
            
            // Check blocked domains
            if !policy.is_domain_allowed(&domain) {
                return PolicyResult {
                    action: PolicyAction::Block,
                    reason: "Domain in blocklist".to_string(),
                    matched_rule: Some("blocklist".to_string()),
                };
            }
            
            // Check parental control
            if policy.parental_control {
                // Would check category database here
            }
            
            // Check safe search
            if policy.safe_search && self.is_search_engine(&domain) {
                return PolicyResult {
                    action: PolicyAction::Redirect(self.get_safe_search_domain(&domain)),
                    reason: "Safe search enforced".to_string(),
                    matched_rule: Some("safe_search".to_string()),
                };
            }
        }
        
        PolicyResult {
            action: PolicyAction::Continue,
            reason: "No policy match".to_string(),
            matched_rule: None,
        }
    }
    
    /// Check if domain is a search engine
    fn is_search_engine(&self, domain: &str) -> bool {
        let search_engines = [
            "google.", "bing.", "duckduckgo.", "yandex.", "yahoo.", "baidu.", "searx.",
        ];
        
        search_engines.iter().any(|se| domain.contains(se))
    }
    
    /// Get safe search domain for a search engine
    fn get_safe_search_domain(&self, domain: &str) -> String {
        if domain.contains("google.") {
            "forcesafesearch.google.com".to_string()
        } else if domain.contains("bing.") {
            "strict.bing.com".to_string()
        } else if domain.contains("duckduckgo.") {
            "duckduckgo.com".to_string() // DDG has safe search param
        } else if domain.contains("youtube.") {
            "restrict.youtube.com".to_string()
        } else {
            domain.to_string()
        }
    }
    
    /// Evaluate response for post-resolution filtering
    pub fn evaluate_response(
        &self,
        response: &Message,
        context: &dns_engine::context::QueryContext,
        policy: &ClientPolicy,
    ) -> PolicyResult {
        // Check CNAME targets
        for answer in response.answers() {
            if answer.record_type() == RecordType::CNAME {
                if let Some(rdata) = answer.data().as_cname() {
                    let target = rdata.to_string();
                    if !policy.is_domain_allowed(&target) {
                        return PolicyResult {
                            action: PolicyAction::Block,
                            reason: format!("CNAME target blocked: {}", target),
                            matched_rule: Some("cname_block".to_string()),
                        };
                    }
                }
            }
        }
        
        PolicyResult {
            action: PolicyAction::Continue,
            reason: "Response allowed".to_string(),
            matched_rule: None,
        }
    }
}

impl Default for PolicyEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    use hickory_proto::rr::{Name, RecordType, RecordClass};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    
    fn create_test_query(domain: &str) -> Message {
        let mut msg = Message::new();
        msg.add_query(hickory_proto::op::Query::query(
            domain.parse().unwrap(),
            RecordType::A,
        ));
        msg
    }
    
    fn create_test_context() -> dns_engine::context::QueryContext {
        dns_engine::context::QueryContext::new(
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)), 12345),
            dns_engine::DnsProtocol::Udp,
            Message::new(),
        )
    }
    
    #[test]
    fn test_evaluate_allow() {
        let evaluator = PolicyEvaluator::new();
        let mut policy = ClientPolicy::default();
        policy.allowed_domains.push("example.com".to_string());
        
        let query = create_test_query("example.com");
        let context = create_test_context();
        
        let result = evaluator.evaluate(&query, &context, &policy);
        assert_eq!(result.action, PolicyAction::Allow);
    }
    
    #[test]
    fn test_evaluate_block() {
        let evaluator = PolicyEvaluator::new();
        let mut policy = ClientPolicy::default();
        policy.blocked_domains.push("bad.com".to_string());
        
        let query = create_test_query("bad.com");
        let context = create_test_context();
        
        let result = evaluator.evaluate(&query, &context, &policy);
        assert_eq!(result.action, PolicyAction::Block);
    }
    
    #[test]
    fn test_is_search_engine() {
        let evaluator = PolicyEvaluator::new();
        
        assert!(evaluator.is_search_engine("www.google.com"));
        assert!(evaluator.is_search_engine("bing.com"));
        assert!(evaluator.is_search_engine("duckduckgo.com"));
        assert!(!evaluator.is_search_engine("example.com"));
    }
}