package com.sanad.dns

import android.app.Application
import android.content.Context
import android.util.Log
import androidx.lifecycle.ProcessLifecycleOwner
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import timber.log.Timber

class SanadApplication : Application() {
    
    override fun onCreate() {
        super.onCreate()
        
        // Initialize Timber for logging
        if (BuildConfig.DEBUG) {
            Timber.plant(Timber.DebugTree())
        }
        
        // Initialize SanadManager
        SanadManager.getInstance(this)
        
        // Start DNS engine on app startup if enabled
        if (isAutoStartEnabled()) {
            startDnsEngine()
        }
        
        Log.i("SanadApplication", "SANAD-DNS Application initialized")
    }
    
    /**
     * Start DNS engine in background
     */
    private fun startDnsEngine() {
        CoroutineScope(Dispatchers.IO).launch {
            val success = SanadManager.getInstance(this@SanadApplication).start()
            if (success) {
                Log.i("SanadApplication", "SANAD-DNS engine started on boot")
            } else {
                Log.e("SanadApplication", "Failed to start SANAD-DNS engine on boot")
            }
        }
    }
    
    /**
     * Check if auto-start is enabled in preferences
     */
    private fun isAutoStartEnabled(): Boolean {
        return getSharedPreferences("sanad_prefs", Context.MODE_PRIVATE)
            .getBoolean("auto_start", true)
    }
    
    /**
     * Get application context for use in other components
     */
    companion object {
        @Suppress("UNUSED_PARAMETER")
        fun getContext(): Context? = null // Will be set by Application instance
    }
}