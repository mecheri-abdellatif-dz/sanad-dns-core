package com.sanad.dns

import android.os.Bundle
import android.view.MenuItem
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.recyclerview.widget.LinearLayoutManager
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class FilterListsActivity : AppCompatActivity() {
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_filter_lists)
        
        setSupportActionBar(findViewById(R.id.toolbar))
        supportActionBar?.setDisplayHomeAsUpEnabled(true)
        supportActionBar?.title = getString(R.string.filter_lists)
        
        setupUI()
        loadFilterLists()
    }
    
    private fun setupUI() {
        btn_add_filter_list.setOnClickListener {
            showAddFilterListDialog()
        }
        
        rv_filter_lists.layoutManager = LinearLayoutManager(this)
        // rv_filter_lists.adapter = FilterListAdapter(...)
    }
    
    private fun loadFilterLists() {
        lifecycleScope.launch {
            val lists = withContext(Dispatchers.IO) {
                SanadManager.getInstance(this@FilterListsActivity).getFilterLists()
            }
            // Update adapter with lists
        }
    }
    
    private fun showAddFilterListDialog() {
        // TODO: Show dialog to add filter list
        Toast.makeText(this, "Add filter list - TODO", Toast.LENGTH_SHORT).show()
    }
    
    override fun onOptionsItemSelected(item: MenuItem): Boolean {
        if (item.itemId == android.R.id.home) {
            finish()
            return true
        }
        return super.onOptionsItemSelected(item)
    }
}