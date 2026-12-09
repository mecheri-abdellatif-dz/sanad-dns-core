package com.sanad.dns

import android.os.Bundle
import android.view.MenuItem
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class CustomRulesActivity : AppCompatActivity() {
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_custom_rules)
        
        setSupportActionBar(findViewById(R.id.toolbar))
        supportActionBar?.setDisplayHomeAsUpEnabled(true)
        supportActionBar?.title = getString(R.string.custom_rules)
        
        setupUI()
        loadCustomRules()
    }
    
    private fun setupUI() {
        btn_add_rule.setOnClickListener {
            showAddRuleDialog()
        }
        
        rv_custom_rules.layoutManager = LinearLayoutManager(this)
        // rv_custom_rules.adapter = CustomRuleAdapter(...)
    }
    
    private fun loadCustomRules() {
        lifecycleScope.launch {
            val rules = withContext(Dispatchers.IO) {
                SanadManager.getInstance(this@CustomRulesActivity).getCustomRules()
            }
            // Update adapter with rules
        }
    }
    
    private fun showAddRuleDialog() {
        // TODO: Show dialog to add custom rule
        Toast.makeText(this, "Add custom rule - TODO", Toast.LENGTH_SHORT).show()
    }
    
    override fun onOptionsItemSelected(item: MenuItem): Boolean {
        if (item.itemId == android.R.id.home) {
            finish()
            return true
        }
        return super.onOptionsItemSelected(item)
    }
}