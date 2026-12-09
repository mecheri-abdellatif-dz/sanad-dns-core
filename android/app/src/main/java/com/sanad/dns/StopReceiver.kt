package com.sanad.dns

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

class StopReceiver : BroadcastReceiver() {
    
    override fun onReceive(context: Context, intent: Intent) {
        Log.i("StopReceiver", "Stop action received")
        val serviceIntent = Intent(context, DnsBackgroundService::class.java)
        context.stopService(serviceIntent)
    }
}