package com.sanad.dns

import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.view.Menu
import android.view.MenuItem
import android.view.View
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.lifecycle.lifecycleScope
import com.google.android.material.snackbar.Snackbar
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainActivity : AppCompatActivity() {
    
    private val TAG = "MainActivity"
    private var sanadManager: SanadManager? = null
    private var isRunning = false
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        
        setSupportActionBar(findViewById(R.id.toolbar))
        
        sanadManager = SanadManager.getInstance(this)
        
        setupUI()
        observeEngineState()
        refreshStats()
    }
    
    private fun setupUI() {
        // Start/Stop button
        btn_start_stop.setOnClickListener {
            if (isRunning) {
                stopEngine()
            } else {
                startEngine()
            }
        }
        
        // VPN button
        btn_vpn.setOnClickListener {
            toggleVpn()
        }
        
        // Quick action buttons
        btn_filter_lists.setOnClickListener {
            startActivity(Intent(this, FilterListsActivity::class.java))
        }
        
        btn_custom_rules.setOnClickListener {
            startActivity(Intent(this, CustomRulesActivity::class.java))
        }
        
        btn_query_log.setOnClickListener {
            startActivity(Intent(this, QueryLogActivity::class.java))
        }
        
        btn_dns_settings.setOnClickListener {
            startActivity(Intent(this, DnsSettingsActivity::class.java))
        }
        
        btn_parental_control.setOnClickListener {
            startActivity(Intent(this, ParentalControlActivity::class.java))
        }
        
        btn_settings.setOnClickListener {
            startActivity(Intent(this, SettingsActivity::class.java))
        }
        
        // FAB refresh
        fab_refresh.setOnClickListener {
            refreshStats()
        }
    }
    
    private fun observeEngineState() {
        lifecycleScope.launch {
            sanadManager?.addStatsListener(object : SanadManager.OnStatsListener {
                override fun onStatsUpdate(stats: SanadManager.EngineStats) {
                    runOnUiThread {
                        updateStatsUI(stats)
                    }
                }
                
                override fun onCacheStatsUpdate(stats: SanadManager.CacheStats) {
                    runOnUiThread {
                        updateCacheStatsUI(stats)
                    }
                }
            })
        }
    }
    
    private fun startEngine() {
        lifecycleScope.launch {
            val success = sanadManager?.start() ?: false
            runOnUiThread {
                if (success) {
                    isRunning = true
                    updateEngineUI()
                    Snackbar.make(findViewById(android.R.id.content), "SANAD-DNS started", Snackbar.LENGTH_SHORT).show()
                } else {
                    Snackbar.make(findViewById(android.R.id.content), "Failed to start SANAD-DNS", Snackbar.LENGTH_LONG).show()
                }
            }
        }
    }
    
    private fun stopEngine() {
        lifecycleScope.launch {
            sanadManager?.stop()
            runOnUiThread {
                isRunning = false
                updateEngineUI()
                Snackbar.make(findViewById(android.R.id.content), "SANAD-DNS stopped", Snackbar.LENGTH_SHORT).show()
            }
        }
    }
    
    private fun toggleVpn() {
        if (SanadVpnService.isVpnActive(this)) {
            SanadVpnService.stopVpn(this)
            Snackbar.make(findViewById(android.R.id.content), "VPN stopped", Snackbar.LENGTH_SHORT).show()
        } else {
            SanadVpnService.startVpn(this)
        }
    }
    
    private fun updateEngineUI() {
        val statusChip = findViewById<com.google.android.material.chip.Chip>(R.id.status_chip)
        val startStopBtn = findViewById<com.google.android.material.button.MaterialButton>(R.id.btn_start_stop)
        
        if (isRunning) {
            statusChip.text = getString(R.string.status_running)
            statusChip.chipBackgroundColor = android.content.res.ColorStateList.valueOf(
                getColor(R.color.status_running)
            )
            statusChip.setTextColor(getColor(R.color.on_success))
            startStopBtn.text = getString(R.string.stop)
            startStopBtn.setIconResource(R.drawable.ic_stop)
        } else {
            statusChip.text = getString(R.string.status_stopped)
            statusChip.chipBackgroundColor = android.content.res.ColorStateList.valueOf(
                getColor(R.color.status_stopped)
            )
            statusChip.setTextColor(getColor(R.color.on_error))
            startStopBtn.text = getString(R.string.start)
            startStopBtn.setIconResource(R.drawable.ic_play)
        }
        
        // Update VPN button
        val vpnBtn = findViewById<com.google.android.material.button.MaterialButton>(R.id.btn_vpn)
        val vpnActive = SanadVpnService.isVpnActive(this)
        vpnBtn.text = if (vpnActive) "Stop VPN" else "Start VPN"
        vpnBtn.setIconResource(if (vpnActive) R.drawable.ic_vpn_off else R.drawable.ic_vpn)
    }
    
    private fun updateStatsUI(stats: SanadManager.EngineStats) {
        runOnUiThread {
            tv_total_queries.text = formatNumber(stats.totalQueries)
            tv_blocked.text = formatNumber(stats.blocked)
            tv_allowed.text = formatNumber(stats.allowed)
        }
    }
    
    private fun updateCacheStatsUI(stats: SanadManager.CacheStats) {
        runOnUiThread {
            tv_cache_hit_rate.text = String.format("%.1f%%", stats.hitRate * 100)
        }
    }
    
    private fun refreshStats() {
        lifecycleScope.launch {
            val stats = withContext(Dispatchers.IO) {
                sanadManager?.getStats()
            }
            stats?.let { updateStatsUI(it) }
            
            val cacheStats = withContext(Dispatchers.IO) {
                sanadManager?.getCacheStats()
            }
            cacheStats?.let { updateCacheStatsUI(it) }
        }
    }
    
    private fun formatNumber(num: Long): String {
        return when {
            num >= 1_000_000 -> String.format("%.1fM", num / 1_000_000.0)
            num >= 1_000 -> String.format("%.1fK", num / 1_000.0)
            else -> num.toString()
        }
    }
    
    override fun onCreateOptionsMenu(menu: Menu?): Boolean {
        menuInflater.inflate(R.menu.menu_main, menu)
        return true
    }
    
    override fun onOptionsItemSelected(item: MenuItem): Boolean {
        return when (item.itemId) {
            R.id.action_about -> {
                startActivity(Intent(this, AboutActivity::class.java))
                true
            }
            R.id.action_export_config -> {
                exportConfig()
                true
            }
            R.id.action_import_config -> {
                importConfig()
                true
            }
            else -> super.onOptionsItemSelected(item)
        }
    }
    
    private fun exportConfig() {
        // TODO: Implement config export
        Snackbar.make(findViewById(android.R.id.content), "Export config - TODO", Snackbar.LENGTH_SHORT).show()
    }
    
    private fun importConfig() {
        // TODO: Implement config import
        Snackbar.make(findViewById(android.R.id.content), "Import config - TODO", Snackbar.LENGTH_SHORT).show()
    }
    
    override fun onResume() {
        super.onResume()
        refreshStats()
        updateEngineUI()
    }
    
    override fun onDestroy() {
        super.onDestroy()
        // Don't stop engine on destroy - let it run in background if needed
    }
}