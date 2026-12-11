/**
 * SANAD-DNS JNI Bridge
 * 
 * This C++ bridge connects Java/Kotlin to the Rust library.
 * The actual JNI functions are implemented in Rust (sanad-android crate),
 * this bridge just handles any C++ specific glue if needed.
 */

#include <jni.h>
#include <android/log.h>
#include <string>

#define LOG_TAG "SANAD-JNI"
#define LOGD(...) __android_log_print(ANDROID_LOG_DEBUG, LOG_TAG, __VA_ARGS__)
#define LOGE(...) __android_log_print(ANDROID_LOG_ERROR, LOG_TAG, __VA_ARGS__)
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)

// Forward declarations for Rust JNI functions (implemented in sanad-android crate)
extern "C" {
    // Engine lifecycle
    jlong Java_com_sanad_dns_SanadCore_initEngine(JNIEnv* env, jclass clazz, jstring config_path);
    void Java_com_sanad_dns_SanadCore_shutdownEngine(JNIEnv* env, jclass clazz, jlong handle);
    
    // Query processing
    jbyteArray Java_com_sanad_dns_SanadCore_processQuery(JNIEnv* env, jclass clazz, jlong handle, jbyteArray query_bytes, jstring client_ip, jint protocol);
    
    // Statistics
    jstring Java_com_sanad_dns_SanadCore_getStats(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_getCacheStats(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_getFilterStats(JNIEnv* env, jclass clazz, jlong handle);
    
    // Configuration
    jboolean Java_com_sanad_dns_SanadCore_reloadConfig(JNIEnv* env, jclass clazz, jlong handle, jstring config_path);
    
    // Cache management
    jboolean Java_com_sanad_dns_SanadCore_clearCache(JNIEnv* env, jclass clazz, jlong handle);
    jboolean Java_com_sanad_dns_SanadCore_prefetchDomains(JNIEnv* env, jclass clazz, jlong handle, jobject domains);
    
    // Query log
    jstring Java_com_sanad_dns_SanadCore_queryLog(JNIEnv* env, jclass clazz, jlong handle, jint limit, jint offset, jstring client_ip, jstring domain);
    jstring Java_com_sanad_dns_SanadCore_getQueryLogStats(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_exportQueryLogCsv(JNIEnv* env, jclass clazz, jlong handle, jint limit, jint offset);
    
    // Filter rules
    jboolean Java_com_sanad_dns_SanadCore_addCustomRule(JNIEnv* env, jclass clazz, jlong handle, jstring pattern, jstring action, jstring comment);
    jboolean Java_com_sanad_dns_SanadCore_removeCustomRule(JNIEnv* env, jclass clazz, jlong handle, jint index);
    jstring Java_com_sanad_dns_SanadCore_getCustomRules(JNIEnv* env, jclass clazz, jlong handle);
    
    // Filter lists
    jboolean Java_com_sanad_dns_SanadCore_updateFilterList(JNIEnv* env, jclass clazz, jlong handle, jstring list_name);
    jstring Java_com_sanad_dns_SanadCore_getFilterLists(JNIEnv* env, jclass clazz, jlong handle);
    
    // Diagnostics
    jstring Java_com_sanad_dns_SanadCore_getDiagnosticsStatus(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_runDiagnostics(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_listDiagnosticsFindings(JNIEnv* env, jclass clazz, jlong handle);
    jstring Java_com_sanad_dns_SanadCore_getDiagnosticsHotspots(JNIEnv* env, jclass clazz, jlong handle);
}

// JNI_OnLoad - called when library is loaded
JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void* reserved) {
    LOGI("SANAD-DNS JNI library loaded");
    JNIEnv* env;
    if (vm->GetEnv(reinterpret_cast<void**>(&env), JNI_VERSION_1_6) != JNI_OK) {
        LOGE("Failed to get JNI environment");
        return JNI_ERR;
    }
    return JNI_VERSION_1_6;
}

// JNI_OnUnload - called when library is unloaded
JNIEXPORT void JNICALL JNI_OnUnload(JavaVM* vm, void* reserved) {
    LOGI("SANAD-DNS JNI library unloaded");
}