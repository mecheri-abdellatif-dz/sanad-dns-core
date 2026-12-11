package com.sanad.dns

import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.view.Menu
import android.view.MenuItem
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.SanadElevation
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.animation.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.components.SanadBadge
import com.sanad.dns.ui.components.SanadButton
import com.sanad.dns.ui.components.SanadCard
import com.sanad.dns.ui.components.SanadStatusIndicator
import com.sanad.dns.ui.components.SanadSurface
import com.sanad.dns.ui.screens.AboutScreen
import com.sanad.dns.ui.screens.CustomRulesScreen
import com.sanad.dns.ui.screens.DashboardScreen
import com.sanad.dns.ui.screens.DnsSettingsScreen
import com.sanad.dns.ui.screens.FilterListsScreen
import com.sanad.dns.ui.screens.ParentalControlScreen
import com.sanad.dns.ui.screens.QueryLogScreen
import com.sanad.dns.ui.screens.SettingsScreen
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.SanadElevation
import com.sanad.dns.ui.theme.SanadMotion
import com.sanad.dns.ui.theme.rememberSanadColors
import com.sanad.dns.ui.theme.SanadTheme
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.NavType
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * SANAD-DNS Main Activity - Jetpack Compose Navigation
 * 
 * Adaptive Neo-Industrial design with responsive navigation:
 * - Mobile: Bottom navigation bar
 * - Tablet/Desktop: Side navigation rail
 * - RTL/LRT support
 */

@OptIn(ExperimentalMaterial3Api::class)
class MainActivity : ComponentActivity() {
    
    private val TAG = "MainActivity"
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            SanadTheme {
                SanadAppNavHost()
            }
        }
    }
}

@Composable
fun SanadAppNavHost() {
    val navController = rememberNavController()
    val startDestination = "dashboard"
    
    NavHost(navController, startDestination) {
        composable("dashboard") {
            DashboardScreen(viewModel = androidx.lifecycle.viewmodel.compose.viewModel())
        }
        composable("filter-lists") {
            FilterListsScreen()
        }
        composable("query-log") {
            QueryLogScreen()
        }
        composable("dns-settings") {
            DnsSettingsScreen()
        }
        composable("parental-control") {
            ParentalControlScreen()
        }
        composable("custom-rules") {
            CustomRulesScreen()
        }
        composable("settings") {
            SettingsScreen()
        }
        composable("about") {
            AboutScreen()
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SanadScaffold(
    navController: androidx.navigation.NavController,
    content: @Composable (androidx.compose.material3.ScaffoldScope) -> Unit
) {
    val colors = rememberSanadColors()
    val context = LocalContext.current
    val isTablet = context.resources.configuration.smallestScreenWidthDp >= 600
    val isRtl = context.resources.configuration.layoutDirection == android.view.View.LAYOUT_DIRECTION_RTL
    
    // Navigation state
    val navBackStackEntry by navController.currentBackStackEntryAsState()
    val currentRoute = navBackStackEntry?.destination?.route ?: "dashboard"
    
    // Navigation items
    val navItems = remember {
        listOf(
            NavItem("dashboard", "Dashboard", androidx.compose.material.icons.Icons.Filedownload, "Dashboard"),
            NavItem("filter-lists", "Filter Lists", androidx.compose.material.icons.Icons.Filedownload, "Filter Lists"),
            NavItem("query-log", "Query Log", androidx.compose.material.icons.Icons.Filedownload, "Query Log"),
            NavItem("dns-settings", "DNS Settings", androidx.compose.material.icons.Icons.Filedownload, "DNS Settings"),
            NavItem("parental-control", "Parental Control", androidx.compose.material.icons.Icons.Filedownload, "Parental Control"),
            NavItem("custom-rules", "Custom Rules", androidx.compose.material.icons.Icons.Filedownload, "Custom Rules"),
            NavItem("settings", "Settings", androidx.compose.material.icons.Icons.Filedownload, "Settings"),
            NavItem("about", "About", androidx.compose.material.icons.Icons.Filedownload, "About"),
        )
    }
    
    Scaffold(
        topBar = {
            if (!isTablet) {
                TopAppBar(
                    modifier = Modifier.fillMaxWidth(),
                    title = {
                        Text(
                            text = navItems.find { it.route == currentRoute }?.label ?: "SANAD-DNS",
                            style = MaterialTheme.typography.titleLarge,
                            color = colors.textPrimary
                        )
                    },
                    navigationIcon = {
                        // Menu button for drawer (if implemented)
                    },
                    actions = {
                        // Engine status indicator
                        SanadStatusIndicator(
                            state = com.sanad.dns.ui.components.IndicatorState.Active,
                            size = com.sanad.dns.ui.components.IndicatorSize.Small,
                            showPulse = true,
                            label = "Running"
                        )
                    },
                    colors = androidx.compose.material3.TopAppBarDefaults.topAppBarColors(
                        containerColor = colors.surfaceSecondary,
                        titleContentColor = colors.textPrimary,
                        navigationIconContentColor = colors.textPrimary,
                        actionIconContentColor = colors.textPrimary
                    )
                )
            }
        },
        bottomBar = {
            if (!isTablet) {
                NavigationBar(
                    modifier = Modifier.fillMaxWidth(),
                    containerColor = colors.surfaceSecondary,
                    contentColor = colors.textPrimary
                ) {
                    navItems.take(5).forEach { item ->
                        NavigationBarItem(
                            icon = { Icon(item.icon, contentDescription = null, tint = if (currentRoute == item.route) colors.brandPrimary else colors.textTertiary) },
                            label = { Text(item.label, style = MaterialTheme.typography.labelSmall) },
                            selected = currentRoute == item.route,
                            onClick = { navController.navigate(item.route) { popUpTo(navController.graph.findStartDestination().id) { inclusive = true } } }
                        )
                    }
                }
            }
        },
        content = { padding ->
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding)
            ) {
                if (isTablet) {
                    Row(
                        modifier = Modifier.fillMaxSize()
                    ) {
                        // Navigation Rail
                        NavigationRail(
                            modifier = Modifier.fillMaxHeight(),
                            containerColor = colors.surfaceSecondary,
                            contentColor = colors.textPrimary
                        ) {
                            navItems.forEach { item ->
                                NavigationRailItem(
                                    icon = { Icon(item.icon, contentDescription = null, tint = if (currentRoute == item.route) colors.brandPrimary else colors.textTertiary) },
                                    label = { Text(item.label, style = MaterialTheme.typography.labelSmall) },
                                    selected = currentRoute == item.route,
                                    onClick = { navController.navigate(item.route) { popUpTo(navController.graph.findStartDestination().id) { inclusive = true } } }
                                )
                            }
                            
                            // Divider
                            androidx.compose.foundation.layout.Divider(
                                color = colors.borderPrimary,
                                thickness = 1.dp
                            )
                        }
                        
                        // Content
                        content(padding)
                    }
                } else {
                    content(padding)
                }
            }
        },
        containerColor = colors.surfacePrimary
    )
}

data class NavItem(
    val route: String,
    val label: String,
    val icon: ImageVector,
    val description: String
)

@Composable
fun SanadAppNavHost() {
    val navController = rememberNavController()
    val startDestination = "dashboard"
    
    SanadScaffold(navController) { padding ->
        NavHost(navController, startDestination) {
            composable("dashboard") {
                DashboardScreen(viewModel = androidx.lifecycle.viewmodel.compose.viewModel())
            }
            composable("filter-lists") {
                FilterListsScreen()
            }
            composable("query-log") {
                QueryLogScreen()
            }
            composable("dns-settings") {
                DnsSettingsScreen()
            }
            composable("parental-control") {
                ParentalControlScreen()
            }
            composable("custom-rules") {
                CustomRulesScreen()
            }
            composable("settings") {
                SettingsScreen()
            }
            composable("about") {
                AboutScreen()
            }
        }
    }
}