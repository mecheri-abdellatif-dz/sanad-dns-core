//! SANAD-DNS Android JNI Bindings
//!
//! Provides Java/Kotlin interface to the SANAD-DNS core engine.
//! This crate is compiled as a cdylib for Android JNI access.

use std::sync::Arc;
use jni::objects::{JClass, JObject, JString, JByteArray, JLongArray};
use jni::sys::{jlong, jboolean, jint, jstring, jobject};
use jni::JNIEnv;
use tokio::runtime::Runtime;
use tracing::{info, error, debug};
use anyhow::Result;

use config_engine::SanadConfig;
use dns_engine::{SanadDnsEngine, EngineStats, QueryContext, DnsProtocol};
use dns_cache::CacheStatsSnapshot;
use filter_index::FilterStats;
use policy_engine::PolicyEngine;
use query_logger::{QueryLogger, QueryLogParams, QueryLogStats};

/// Global engine instance pointer (managed by Java side)
static mut ENGINE_PTR: Option<Arc<SanadDnsEngine>> = None;
static mut RUNTIME_PTR: Option<Runtime> = None;

/// Initialize the SANAD-DNS engine from config file
/// Returns a handle (pointer) to the engine instance
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_initEngine(
    mut env: JNIEnv,
    _class: JClass,
    config_path: JString,
) -> jlong {
    let config_path: String = env.get_string(&config_path).expect("Invalid config path").into();
    
    debug!("Initializing SANAD-DNS engine with config: {}", config_path);
    
    // Create Tokio runtime
    let runtime = match Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            error!("Failed to create Tokio runtime: {}", e);
            return 0;
        }
    };
    
    // Load config and create engine
    let engine = match runtime.block_on(async {
        let loader = config_engine::ConfigLoader::new();
        let config = loader.load(&config_path).await?;
        SanadDnsEngine::new(config).await
    }) {
        Ok(e) => Arc::new(e),
        Err(e) => {
            error!("Failed to create engine: {}", e);
            return 0;
        }
    };
    
    // Store engine and runtime globally (unsafe but managed by Java lifecycle)
    unsafe {
        ENGINE_PTR = Some(engine.clone());
        RUNTIME_PTR = Some(runtime);
    }
    
    // Return pointer as jlong
    Arc::into_raw(engine) as jlong
}

/// Shutdown the engine and cleanup resources
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_shutdownEngine(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    debug!("Shutting down SANAD-DNS engine");
    
    // Reclaim the Arc and drop it
    unsafe {
        if handle != 0 {
            let _engine = Arc::from_raw(handle as *const SanadDnsEngine);
            ENGINE_PTR = None;
        }
        RUNTIME_PTR = None;
    }
    
    info!("SANAD-DNS engine shutdown complete");
}

/// Process a DNS query (called from Java)
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_processQuery(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    query_bytes: JByteArray,
    client_ip: JString,
    protocol: jint,
) -> JByteArray {
    let runtime = unsafe { RUNTIME_PTR.as_ref() };
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if runtime.is_none() || engine.is_none() {
        error!("Engine not initialized");
        return env.byte_array_from_slice(&[]).unwrap();
    }
    
    let runtime = runtime.unwrap();
    let engine = engine.unwrap();
    
    // Convert input
    let query_data: Vec<u8> = env.convert_byte_array(query_bytes).unwrap_or_default();
    let client_ip_str: String = env.get_string(&client_ip).unwrap_or_default().into();
    let protocol = match protocol {
        0 => DnsProtocol::Udp,
        1 => DnsProtocol::Tcp,
        2 => DnsProtocol::DoH,
        3 => DnsProtocol::DoT,
        4 => DnsProtocol::DoQ,
        _ => DnsProtocol::Udp,
    };
    
    // Parse DNS query
    let query_msg = match hickory_proto::op::Message::from_vec(&query_data) {
        Ok(msg) => msg,
        Err(e) => {
            error!("Failed to parse query: {}", e);
            return env.byte_array_from_slice(&[]).unwrap();
        }
    };
    
    // Create query context
    let client_addr = format!("{}:0", client_ip_str).parse().unwrap_or("0.0.0.0:0".parse().unwrap());
    let context = QueryContext::new(client_addr, protocol, query_msg.clone());
    
    // Process query
    let response = runtime.block_on(async {
        engine.process(query_msg, context).await
    });
    
    // Serialize response
    match response {
        Ok(msg) => {
            let bytes = msg.to_vec().unwrap_or_default();
            env.byte_array_from_slice(&bytes).unwrap()
        }
        Err(e) => {
            error!("Query processing failed: {}", e);
            env.byte_array_from_slice(&[]).unwrap()
        }
    }
}

/// Get engine statistics
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getStats(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("{}").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let stats = engine.stats();
    
    let json = serde_json::to_string(&stats).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Get cache statistics
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getCacheStats(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("{}").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let stats = engine.cache().stats();
    
    let json = serde_json::to_string(&stats).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Get filter statistics
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getFilterStats(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("{}").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let stats = engine.filter_engine().stats();
    
    let json = serde_json::to_string(&stats).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Reload configuration
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_reloadConfig(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    config_path: JString,
) -> jboolean {
    let runtime = unsafe { RUNTIME_PTR.as_ref() };
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if runtime.is_none() || engine.is_none() {
        return 0;
    }
    
    let config_path: String = env.get_string(&config_path).unwrap_or_default().into();
    let runtime = runtime.unwrap();
    let engine = engine.unwrap();
    
    let result = runtime.block_on(async {
        let loader = config_engine::ConfigLoader::new();
        let config = loader.load(&config_path).await?;
        engine.reload_config(config).await
    });
    
    match result {
        Ok(_) => 1,
        Err(e) => {
            error!("Config reload failed: {}", e);
            0
        }
    }
}

/// Clear DNS cache
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_clearCache(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return 0;
    }
    
    engine.cache().clear();
    1
}

/// Prefetch domains into cache
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_prefetchDomains(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    domains: jobject, // String[]
) -> jboolean {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return 0;
    }
    
    let engine = engine.unwrap();
    
    // Convert Java String[] to Vec<String>
    let domain_list = env.get_object_array_elements(domains).unwrap_or_default();
    let mut keys = Vec::new();
    
    for obj in domain_list {
        if let Ok(jstr) = env.get_string(&JString::from(obj)) {
            let domain: String = jstr.into();
            keys.push(dns_cache::DnsCacheKey::simple(&domain, hickory_proto::rr::RecordType::A));
        }
    }
    
    engine.cache().prefetch(keys);
    1
}

/// Query log search
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_queryLog(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    limit: jint,
    offset: jint,
    client_ip: JString,
    domain: JString,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("[]").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let params = QueryLogParams {
        limit: Some(limit as usize),
        offset: Some(offset as usize),
        client_ip: if client_ip.is_null() { None } else { Some(env.get_string(&client_ip).unwrap().into()) },
        domain: if domain.is_null() { None } else { Some(env.get_string(&domain).unwrap().into()) },
        ..Default::default()
    };
    
    let entries = runtime.block_on(async {
        engine.query_logger().query(params).await.unwrap_or_default()
    });
    
    let json = serde_json::to_string(&entries).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Get query log statistics
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getQueryLogStats(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("{}").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let stats = runtime.block_on(async {
        engine.query_logger().stats().await
    });
    
    let json = serde_json::to_string(&stats).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Export query log as CSV
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_exportQueryLogCsv(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    limit: jint,
    offset: jint,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let params = QueryLogParams {
        limit: Some(limit as usize),
        offset: Some(offset as usize),
        ..Default::default()
    };
    
    let csv = runtime.block_on(async {
        engine.query_logger().export_csv(params).await.unwrap_or_default()
    });
    
    env.new_string(csv).unwrap().into_raw()
}

/// Add custom filter rule
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_addCustomRule(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    pattern: JString,
    action: JString,
    comment: JString,
) -> jboolean {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return 0;
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let pattern: String = env.get_string(&pattern).unwrap().into();
    let action: String = env.get_string(&action).unwrap().into();
    let comment: String = env.get_string(&comment).unwrap().into();
    
    let rule = config_engine::FilterRuleConfig {
        rule_type: config_engine::FilterRuleType::Domain,
        pattern,
        action: action.parse().unwrap_or(config_engine::FilterAction::Block),
        comment: Some(comment),
    };
    
    let result = runtime.block_on(async {
        engine.filter_engine().add_rule(&rule).await
    });
    
    match result {
        Ok(_) => 1,
        Err(e) => {
            error!("Failed to add rule: {}", e);
            0
        }
    }
}

/// Remove custom filter rule by index
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_removeCustomRule(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    index: jint,
) -> jboolean {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return 0;
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let result = runtime.block_on(async {
        engine.filter_engine().remove_rule(index as usize).await
    });
    
    match result {
        Ok(_) => 1,
        Err(e) => {
            error!("Failed to remove rule: {}", e);
            0
        }
    }
}

/// Get custom rules list
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getCustomRules(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("[]").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let rules = engine.filter_engine().custom_rules();
    
    let json = serde_json::to_string(&rules).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

/// Update filter list
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_updateFilterList(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    list_name: JString,
) -> jboolean {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return 0;
    }
    
    let engine = engine.unwrap();
    let runtime = unsafe { RUNTIME_PTR.as_ref().unwrap() };
    
    let name: String = env.get_string(&list_name).unwrap().into();
    
    let result = runtime.block_on(async {
        engine.filter_engine().update_list(&name).await
    });
    
    match result {
        Ok(_) => 1,
        Err(e) => {
            error!("Failed to update filter list: {}", e);
            0
        }
    }
}

/// Get filter lists
#[no_mangle]
pub extern "system" fn Java_com_sanad_dns_SanadCore_getFilterLists(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let engine = unsafe { ENGINE_PTR.as_ref() };
    
    if engine.is_none() {
        return env.new_string("[]").unwrap().into_raw();
    }
    
    let engine = engine.unwrap();
    let lists = engine.filter_engine().filter_lists();
    
    let json = serde_json::to_string(&lists).unwrap_or_default();
    env.new_string(json).unwrap().into_raw()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_protocol_mapping() {
        assert_eq!(0, DnsProtocol::Udp as i32);
        assert_eq!(1, DnsProtocol::Tcp as i32);
        assert_eq!(2, DnsProtocol::DoH as i32);
        assert_eq!(3, DnsProtocol::DoT as i32);
        assert_eq!(4, DnsProtocol::DoQ as i32);
    }
}