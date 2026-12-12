package com.sanad.dns

import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.view.Menu
import android.view.MenuItem
import androidx.appcompat.app.AppCompatActivity
import androidx.lifecycle.lifecycleScope
import com.google.android.material.snackbar.Snackbar
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainActivity : AppCompatActivity() {
    
    private val TAG = "MainActivity"
    private var sanadManager: SanadManager? = null
    private var isRunning = false
    private lateinit var binding: com.sanad.dns.databinding.ActivityMainBinding
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = com.sanad.dns.databinding.ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)
        
        setSupportActionBar(binding.toolbar)
        
        sanadManager = SanadManager.getInstance(this)
        
        setupUI()
        observeEngineState()
        refreshStats()
    }
    
    private fun setupUI() {
        // Start/Stop button
        binding.btnStartStop.setOnClickListener {
            if (isRunning) {
                stopEngine()
            } else {
                startEngine()
            }
        }
        
        // VPN button
        binding.btnVpn.setOnClickListener {
            toggleVpn()
        }
        
        // Quick action buttons
        binding.btnFilterLists.setOnClickListener {
            startActivity(Intent(this, FilterListsActivity::class.java))
        }
        
        binding.btnCustomRules.setOnClickListener {
            startActivity(Intent(this, CustomRulesActivity::class.java))
        }
        
        binding.btnQueryLog.setOnClickListener {
            startActivity(Intent(this, QueryLogActivity::class.java))
        }
        
        binding.btnDnsSettings.setOnClickListener {
            startActivity(Intent(this, DnsSettingsActivity::class.java))
        }
        
        binding.btnParentalControl.setOnClickListener {
            startActivity(Intent(this, ParentalControlActivity::class.java))
        }
        
        binding.btnSettings.setOnClickListener {
            startActivity(Intent(this, SettingsActivity::class.java))
        }
        
        // FAB refresh
        binding.fabRefresh.setOnClickListener {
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
                    Snackbar.make(binding.root, "SANAD-DNS started", Snackbar.LENGTH_SHORT).show()
                } else {
                    Snackbar.make(binding.root, "Failed to start SANAD-DNS", Snackbar.LENGTH_LONG).show()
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
                Snackbar.make(binding.root, "SANAD-DNS stopped", Snackbar.LENGTH_SHORT).show()
            }
        }
    }
    
    private fun toggleVpn() {
        if (SanadVpnService.isVpnActive(this)) {
            SanadVpnService.stopVpn(this)
            Snackbar.make(binding.root, "VPN stopped", Snackbar.LENGTH_SHORT).show()
        } else {
            SanadVpnService.startVpn(this)
        }
    }
    
    private fun updateEngineUI() {
        if (isRunning) {
            binding.statusChip.text = getString(R.string.status_running)
            binding.statusChip.chipBackgroundColor = android.content.res.ColorStateList.valueOf(
                getColor(R.color.status_running)
            )
            binding.statusChip.setTextColor(getColor(R.color.on_success))
            binding.btnStartStop.text = getString(R.string.stop)
            binding.btnStartStop.setIconResource(R.drawable.ic_stop)
        } else {
            binding.statusChip.text = getString(R.string.status_stopped)
            binding.statusChip.chipBackgroundColor = android.content.res.ColorStateList.valueOf(
                getColor(R.color.status_stopped)
            )
            binding.statusChip.setTextColor(getColor(R.color.on_error))
            binding.btnStartStop.text = getString(R.string.start)
            binding.btnStartStop.setIconResource(R.drawable.ic_play)
        }
        
        // Update VPN button
        val vpnActive = SanadVpnService.isVpnActive(this)
        binding.btnVpn.text = if (vpnActive) "Stop VPN" else "Start VPN"
        binding.btnVpn.setIconResource(if (vpnActive) R.drawable.ic_vpn_off else R.drawable.ic_vpn)
    }
    
    private fun updateStatsUI(stats: SanadManager.EngineStats) {
        runOnUiThread {
            binding.tvTotalQueries.text = formatNumber(stats.totalQueries)
            binding.tvBlocked.text = formatNumber(stats.blocked)
            binding.tvAllowed.text = formatNumber(stats.allowed)
        }
    }
    
    private fun updateCacheStatsUI(stats: SanadManager.CacheStats) {
        runOnUiThread {
            binding.tvCacheHitRate.text = String.format("%.1f%%", stats.hitRate * 100)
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
        Snackbar.make(binding.root, "Export config - TODO", Snackbar.LENGTH_SHORT).show()
    }
    
    private fun importConfig() {
        // TODO: Implement config import
        Snackbar.make(binding.root, "Import config - TODO", Snackbar.LENGTH_SHORT).show()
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