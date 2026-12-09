package com.sanad.dns

import android.app.Application
import android.content.Context
import android.util.Log
import androidx.lifecycle.ProcessLifecycleOwner
import com.sanad.dns.di.AppModule
import dagger.hilt.android.HiltAndroidApp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

@HiltAndroidApp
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
            val manager = SanadManager.getInstance(this@SanadApplication)
            val configPath = getConfigPath()
            val success = manager.start(configPath)
            if (success) {
                Log.i("SanadApplication", "DNS engine started successfully")
            } else {
                Log.e("SanadApplication", "Failed to start DNS engine")
            }
        }
    }
    
    private fun isAutoStartEnabled(): Boolean {
        return getSharedPreferences("sanad_prefs", Context.MODE_PRIVATE)
            .getBoolean("auto_start", true)
    }
    
    private fun getConfigPath(): String {
        return getSharedPreferences("sanad_prefs", Context.MODE_PRIVATE)
            .getString("config_path", "sanad.yaml") ?: "sanad.yaml"
    }
    
    override fun onTerminate() {
        super.onTerminate()
        // Cleanup
        SanadManager.getInstance(this).stop()
    }
    
    companion object {
        @Volatile
        private var INSTANCE: SanadApplication? = null
        
        fun getInstance(): SanadApplication = INSTANCE!!
        
        fun initialize(instance: SanadApplication) {
            INSTANCE = instance
        }
    }
}