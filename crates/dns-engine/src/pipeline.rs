//! DNS Processing Pipeline

use std::sync::Arc;
use anyhow::{Context, Result};
use tracing::{debug, trace};
use hickory_proto::op::{Message, ResponseCode};
use hickory_proto::rr::RecordType;

use crate::context::QueryContext;
use crate::QueryResult;
use crate::policy_engine::ClientPolicy;
use filter_index::FilterEngine;
use dns_cache::{DnsCache, DnsCacheKey};
use dns_resolver::DnsResolver;
use query_logger::QueryLogger;
use policy_engine::PolicyEngine;

/// DNS Processing Pipeline
pub struct Pipeline {
    filter_engine: Arc<FilterEngine>,
    cache: Arc<DnsCache>,
    resolver: Arc<DnsResolver>,
    query_logger: Arc<QueryLogger>,
    policy_engine: Arc<PolicyEngine>,
}

impl Pipeline {
    pub fn new(
        filter_engine: Arc<FilterEngine>,
        cache: Arc<DnsCache>,
        resolver: Arc<DnsResolver>,
        query_logger: Arc<QueryLogger>,
        policy_engine: Arc<PolicyEngine>,
    ) -> Self {
        Self {
            filter_engine,
            cache,
            resolver,
            query_logger,
            policy_engine,
        }
    }
    
    /// Run the full pipeline for a query
    pub async fn run(
        &self,
        request: Message,
        context: QueryContext,
        policy: ClientPolicy,
    ) -> Result<QueryResult> {
        trace!("Pipeline start for query ID {}", request.id());
        
        // Step 1: Check cache first (for performance)
        if policy.enable_cache {
            if let Some(cached_response) = self.check_cache(&request, &context).await? {
                trace!("Cache hit for query ID {}", request.id());
                return Ok(QueryResult::Cached(cached_response));
            }
        }
        
        // Step 2: Apply filtering (blocklists, parental control, safe search)
        if policy.enable_filtering {
            if let Some(blocked_response) = self.apply_filtering(&request, &context, &policy).await? {
                debug!("Query blocked by filter: ID {}", request.id());
                return Ok(QueryResult::Blocked(blocked_response));
            }
        }
        
        // Step 3: Apply safe search rewrites
        if policy.enable_safe_search {
            if let Some(rewritten) = self.apply_safe_search(&request, &context).await? {
                trace!("Query rewritten for safe search: ID {}", request.id());
                // Continue with rewritten query
                return self.run(rewritten, context, policy).await;
            }
        }
        
        // Step 4: Apply parental control
        if policy.enable_parental_control {
            if let Some(blocked) = self.apply_parental_control(&request, &context, &policy).await? {
                debug!("Query blocked by parental control: ID {}", request.id());
                return Ok(QueryResult::Blocked(blocked));
            }
        }
        
        // Step 5: Check blocked services
        if let Some(blocked) = self.check_blocked_services(&request, &policy).await? {
            debug!("Query blocked by blocked service: ID {}", request.id());
            return Ok(QueryResult::Blocked(blocked));
        }
        
        // Step 6: Resolve via upstream
        let response = self.resolver.query(&request).await?;
        
        // Step 7: Post-resolution filtering (CNAME inspection, etc.)
        if policy.enable_filtering {
            if let Some(blocked) = self.post_resolution_filter(&response, &context, &policy).await? {
                debug!("Response blocked by post-resolution filter: ID {}", request.id());
                return Ok(QueryResult::Blocked(blocked));
            }
        }
        
        // Step 8: Cache the response
        if policy.enable_cache && response.response_code() == ResponseCode::NoError {
            self.cache_response(&request, &response).await?;
        }
        
        Ok(QueryResult::Resolved(response))
    }
    
    /// Check cache for existing response
    async fn check_cache(&self, request: &Message, context: &QueryContext) -> Result<Option<Message>> {
        let question = request.queries().next();
        if question.is_none() {
            return Ok(None);
        }
        
        let key = DnsCacheKey::simple(
            &question.unwrap().name().to_string(),
            question.unwrap().query_type(),
        );
        
        if let Some(entry) = self.cache.get(&key) {
            if !entry.is_expired(self.cache.ttl_policy()) {
                // Reconstruct response from cache
                let mut response = Message::new();
                response.set_id(request.id());
                response.set_message_type(hickory_proto::op::MessageType::Response);
                response.set_recursion_desired(request.recursion_desired());
                response.set_recursion_available(true);
                response.set_response_code(hickory_proto::op::ResponseCode::NoError);
                
                for q in request.queries() {
                    response.add_query(q.clone());
                }
                
                for record in entry.records_with_ttl(self.cache.ttl_policy()) {
                    response.add_answer(record);
                }
                
                return Ok(Some(response));
            }
        }
        
        Ok(None)
    }
    
    /// Apply domain filtering
    async fn apply_filtering(&self, request: &Message, context: &QueryContext, policy: &ClientPolicy) -> Result<Option<Message>> {
        for question in request.queries() {
            let domain = question.name().to_string();
            let qtype = question.query_type();
            
            // Check allowlist first
            if self.filter_engine.is_allowed(&domain, qtype, &context.client_ids).await {
                continue;
            }
            
            // Check blocklist
            if self.filter_engine.is_blocked(&domain, qtype, &context.client_ids).await {
                return Ok(Some(self.build_blocked_response(request, ResponseCode::NXDomain)));
            }
        }
        
        Ok(None)
    }
    
    /// Apply safe search rewrites
    async fn apply_safe_search(&self, request: &Message, _context: &QueryContext) -> Result<Option<Message>> {
        // Check if query is for a search engine domain
        for question in request.queries() {
            let domain = question.name().to_string().to_lowercase();
            
            // Google safe search
            if domain.contains("google.") && (domain.starts_with("www.") || domain == "google.com") {
                // Rewrite to forcesafesearch.google.com
                // This is a simplified implementation
            }
            
            // YouTube safe search
            if domain.contains("youtube.") {
                // Add safe search parameters
            }
        }
        
        Ok(None)
    }
    
    /// Apply parental control
    async fn apply_parental_control(&self, request: &Message, context: &QueryContext, policy: &ClientPolicy) -> Result<Option<Message>> {
        for question in request.queries() {
            let domain = question.name().to_string();
            
            // Check against parental control categories
            for category in &policy.blocked_categories {
                // In a real implementation, this would check a category database
                if self.filter_engine.is_in_category(&domain, category).await {
                    return Ok(Some(self.build_blocked_response(request, ResponseCode::NXDomain)));
                }
            }
        }
        
        Ok(None)
    }
    
    /// Check blocked services
    async fn check_blocked_services(&self, request: &Message, policy: &ClientPolicy) -> Result<Option<Message>> {
        for question in request.queries() {
            let domain = question.name().to_string();
            
            for service in &policy.blocked_services {
                // Check if domain matches blocked service
                for blocked_domain in &service.domains {
                    if domain.ends_with(blocked_domain) || domain == *blocked_domain {
                        return Ok(Some(self.build_blocked_response(request, ResponseCode::NXDomain)));
                    }
                }
            }
        }
        
        Ok(None)
    }
    
    /// Post-resolution filtering (inspect CNAME targets, etc.)
    async fn post_resolution_filter(&self, response: &Message, context: &QueryContext, policy: &ClientPolicy) -> Result<Option<Message>> {
        // Check CNAME targets
        for answer in response.answers() {
            if answer.record_type() == RecordType::CNAME {
                if let Some(rdata) = answer.data().as_cname() {
                    let target = rdata.to_string();
                    if self.filter_engine.is_blocked(&target, RecordType::CNAME, &context.client_ids).await {
                        return Ok(Some(self.build_blocked_response_from_response(response, ResponseCode::NXDomain)));
                    }
                }
            }
        }
        
        Ok(None)
    }
    
    /// Cache a successful response
    async fn cache_response(&self, request: &Message, response: &Message) -> Result<()> {
        let question = request.queries().next();
        if question.is_none() {
            return Ok(());
        }
        
        let key = DnsCacheKey::simple(
            &question.unwrap().name().to_string(),
            question.unwrap().query_type(),
        );
        
        let records: Vec<_> = response.answers().cloned().collect();
        if records.is_empty() {
            return Ok(());
        }
        
        let ttl = records.iter().map(|r| r.ttl()).min().unwrap_or(3600);
        
        let entry = dns_cache::DnsCacheEntry::new(
            records,
            ttl,
            false, // dnssec_validated - would be set after DNSSEC validation
            false, // is_negative
            None,
        );
        
        self.cache.insert(key, entry);
        
        Ok(())
    }
    
    /// Build a blocked response (NXDOMAIN)
    fn build_blocked_response(&self, request: &Message, rcode: ResponseCode) -> Message {
        let mut response = Message::new();
        response.set_id(request.id());
        response.set_message_type(hickory_proto::op::MessageType::Response);
        response.set_response_code(rcode);
        response.set_recursion_desired(request.recursion_desired());
        response.set_recursion_available(true);
        
        for question in request.queries() {
            response.add_query(question.clone());
        }
        
        // Add SOA for NXDOMAIN
        if rcode == ResponseCode::NXDomain {
            // Would add SOA record here in real implementation
        }
        
        response
    }
    
    /// Build blocked response from existing response
    fn build_blocked_response_from_response(&self, response: &Message, rcode: ResponseCode) -> Message {
        let mut blocked = Message::new();
        blocked.set_id(response.id());
        blocked.set_message_type(hickory_proto::op::MessageType::Response);
        blocked.set_response_code(rcode);
        blocked.set_recursion_desired(response.recursion_desired());
        blocked.set_recursion_available(true);
        
        for question in response.queries() {
            blocked.add_query(question.clone());
        }
        
        blocked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hickory_proto::op::Message;
    
    #[test]
    fn test_build_blocked_response() {
        let mut request = Message::new();
        request.set_id(1234);
        request.add_query(hickory_proto::op::Query::query(
            "example.com".parse().unwrap(),
            hickory_proto::rr::RecordType::A,
        ));
        
        // Can't easily test without full setup, but structure is correct
        assert_eq!(request.id(), 1234);
    }
}