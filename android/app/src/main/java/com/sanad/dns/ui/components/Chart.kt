package com.sanad.dns.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.canvas.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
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
import com.sanad.dns.ui.theme.rememberSanadColors
import androidx.compose.animation.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.canvas.Canvas
import androidx.compose.foundation.canvas.drawArc
import androidx.compose.foundation.canvas.drawCircle
import androidx.compose.foundation.canvas.drawLine
import androidx.compose.foundation.canvas.drawPoints
import androidx.compose.foundation.canvas.drawRect
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawStyle
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.sanad.dns.ui.theme.SanadColors
import com.sanad.dns.ui.theme.rememberSanadColors
import com.sanad.dns.ui.theme.SanadMotion
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin

/**
 * SANAD-DNS Chart Components - Adaptive Neo-Industrial Design
 * 
 * Custom Canvas charts matching web dashboard:
 * - Line/Area charts for time series
 * - Donut charts for distribution
 * - Bar charts for categorical data
 * - Real-time streaming support
 */

@Composable
fun SanadLineChart(
    modifier: Modifier = Modifier,
    data: List<ChartDataPoint>,
    chartColors: List<Color> = rememberSanadColors().chartColors,
    showArea: Boolean = true,
    showPoints: Boolean = true,
    animate: Boolean = true,
    gridLines: Boolean = true,
    labels: Boolean = true,
    yAxisFormatter: (Float) -> String = { it.toInt().toString() },
    xAxisFormatter: (Float) -> String = { it.toInt().toString() },
    onPointClick: ((ChartDataPoint) -> Unit)? = null
) {
    val colors = rememberSanadColors()
    val chartColor = chartColors.firstOrNull() ?: colors.brandPrimary
    
    // Find min/max for scaling
    val (minY, maxY) = remember(data) {
        if (data.isEmpty()) 0f to 1f else data.map { it.value }.minOrNull()!! to data.map { it.value }.maxOrNull()!!
    }
    val range = max(maxY - minY, 0.001f)
    
    // Animation
    val animationProgress by animateFloatAsState(
        targetValue = if (animate) 1f else 0f,
        animationSpec = androidx.compose.animation.core.tween(SanadMotion.DurationSlow, easing = SanadMotion.EasingStandard),
        label = "chartAnimation"
    )
    
    Canvas(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfaceTertiary, MaterialTheme.shapes.medium)
            .padding(16.dp)
    ) {
        val width = size.width
        val height = size.height
        val padding = 40f // Space for labels
        val chartWidth = width - padding * 2
        val chartHeight = height - padding * 2
        
        // Draw grid lines
        if (gridLines) {
            drawGridLines(
                width = width, height = height, padding = padding,
                chartWidth = chartWidth, chartHeight = chartHeight,
                color = colors.borderPrimary.copy(alpha = 0.3f),
                horizontalLines = 4, verticalLines = data.size.coerceAtMost(10)
            )
        }
        
        // Draw Y-axis labels
        if (labels) {
            drawYAxisLabels(
                padding = padding, chartHeight = chartHeight,
                minY = minY, maxY = maxY, steps = 4,
                color = colors.textTertiary, formatter = yAxisFormatter
            )
        }
        
        // Draw X-axis labels
        if (labels && data.size > 1) {
            drawXAxisLabels(
                padding = padding, chartWidth = chartWidth,
                data = data, color = colors.textTertiary, formatter = xAxisFormatter
            )
        }
        
        // Draw area (filled)
        if (showArea && data.size > 1) {
            drawAreaPath(
                data = data, animationProgress = animationProgress,
                padding = padding, chartWidth = chartWidth, chartHeight = chartHeight,
                minY = minY, range = range,
                color = chartColor.copy(alpha = 0.15f)
            )
        }
        
        // Draw line
        if (data.size > 1) {
            drawLinePath(
                data = data, animationProgress = animationProgress,
                padding = padding, chartWidth = chartWidth, chartHeight = chartHeight,
                minY = minY, range = range,
                color = chartColor, strokeWidth = 2.5f
            )
        }
        
        // Draw points
        if (showPoints && data.size > 0) {
            drawPoints(
                data = data, animationProgress = animationProgress,
                padding = padding, chartWidth = chartWidth, chartHeight = chartHeight,
                minY = minY, range = range,
                color = chartColor, pointRadius = 4f
            )
        }
    }
}

@Composable
fun SanadDonutChart(
    modifier: Modifier = Modifier,
    segments: List<DonutSegment>,
    animate: Boolean = true,
    centerLabel: String? = null,
    centerValue: String? = null,
    strokeWidth: Float = 12f,
    gap: Float = 2f
) {
    val colors = rememberSanadColors()
    
    val totalValue = remember(segments) { segments.sumOf { it.value } }
    val animationProgress by animateFloatAsState(
        targetValue = if (animate) 1f else 0f,
        animationSpec = androidx.compose.animation.core.tween(SanadMotion.DurationSlow, easing = SanadMotion.EasingStandard),
        label = "donutAnimation"
    )
    
    Canvas(
        modifier = modifier
            .fillMaxSize()
            .aspectRatio(1f)
            .padding(16.dp)
    ) {
        val size = min(this.size.width, this.size.height)
        val centerX = size / 2
        val centerY = size / 2
        val radius = (size - strokeWidth) / 2
        
        var startAngle = -90f
        
        segments.forEachIndexed { index, segment ->
            val sweepAngle = if (totalValue > 0) (segment.value / totalValue * 360 * animationProgress) else 0f
            
            if (sweepAngle > 0) {
                drawArc(
                    color = segment.color,
                    startAngle = startAngle + (gap * index),
                    sweepAngle = sweepAngle - gap,
                    useCenter = false,
                    style = Stroke(width = strokeWidth, cap = StrokeCap.Round)
                )
            }
            
            startAngle += sweepAngle
        }
        
        // Center content
        if (centerLabel != null || centerValue != null) {
            val textStyle = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold)
            val labelStyle = MaterialTheme.typography.bodySmall
            
            androidx.compose.foundation.canvas.drawIntoCanvas { canvas ->
                val centerText = centerValue ?: ""
                val labelText = centerLabel ?: ""
                
                // Draw center value
                if (centerText.isNotBlank()) {
                    val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
                    val layout = textMeasurer.measure(
                        text = androidx.compose.ui.text.AnnotatedString(centerText),
                        style = textStyle.color(colors.textPrimary),
                        constraints = androidx.compose.ui.text.TextConstraints(width = radius * 1.5)
                    )
                    canvas.drawText(
                        text = layout,
                        x = centerX - layout.width / 2,
                        y = centerY - layout.height / 2 + 4
                    )
                }
                
                // Draw center label
                if (labelText.isNotBlank()) {
                    val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
                    val layout = textMeasurer.measure(
                        text = androidx.compose.ui.text.AnnotatedString(labelText),
                        style = labelStyle.color(colors.textSecondary),
                        constraints = androidx.compose.ui.text.TextConstraints(width = radius * 1.5)
                    )
                    canvas.drawText(
                        text = layout,
                        x = centerX - layout.width / 2,
                        y = centerY + layout.height + 8
                    )
                }
            }
        }
    }
}

@Composable
fun SanadBarChart(
    modifier: Modifier = Modifier,
    data: List<BarDataPoint>,
    chartColors: List<Color> = rememberSanadColors().chartColors,
    animate: Boolean = true,
    horizontal: Boolean = false,
    showValues: Boolean = true,
    valueFormatter: (Float) -> String = { it.toInt().toString() },
    onBarClick: ((BarDataPoint) -> Unit)? = null
) {
    val colors = rememberSanadColors()
    val animationProgress by animateFloatAsState(
        targetValue = if (animate) 1f else 0f,
        animationSpec = androidx.compose.animation.core.tween(SanadMotion.DurationMedium, easing = SanadMotion.EasingStandard),
        label = "barAnimation"
    )
    
    val maxValue = remember(data) { data.map { it.value }.maxOrNull() ?: 1f }
    
    Canvas(
        modifier = modifier
            .fillMaxSize()
            .background(colors.surfaceTertiary, MaterialTheme.shapes.medium)
            .padding(16.dp)
    ) {
        val width = size.width
        val height = size.height
        val padding = 40f
        val chartWidth = width - padding * 2
        val chartHeight = height - padding * 2
        
        val barCount = data.size
        val barWidth = chartWidth / (barCount * 1.5f)
        val gapWidth = barWidth / 2f
        
        // Draw bars
        data.forEachIndexed { index, point ->
            val barHeight = (point.value / maxValue * chartHeight * animationProgress)
            val x = padding + index * (barWidth + gapWidth) + gapWidth
            val y = height - padding - barHeight
            
            val barColor = point.color ?: chartColors[index % chartColors.size]
            
            drawRect(
                color = barColor,
                topLeft = androidx.compose.ui.geometry.Offset(x, y),
                size = androidx.compose.ui.geometry.Size(barWidth, barHeight),
                style = androidx.compose.ui.graphics.drawscope.Fill,
                shape = RoundedCornerShape(4.dp)
            )
            
            // Draw value on top
            if (showValues) {
                val valueText = valueFormatter(point.value)
                val textStyle = MaterialTheme.typography.labelSmall.copy(
                    fontWeight = FontWeight.Medium,
                    color = colors.textPrimary
                )
                
                androidx.compose.foundation.canvas.drawIntoCanvas { canvas ->
                    val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
                    val layout = textMeasurer.measure(
                        text = androidx.compose.ui.text.AnnotatedString(valueText),
                        style = textStyle,
                        constraints = androidx.compose.ui.text.TextConstraints(width = barWidth * 2)
                    )
                    canvas.drawText(
                        text = layout,
                        x = x + barWidth / 2 - layout.width / 2,
                        y = y - layout.height - 4
                    )
                }
            }
        }
        
        // Draw X-axis labels
        data.forEachIndexed { index, point ->
            val x = padding + index * (barWidth + gapWidth) + gapWidth + barWidth / 2
            val textStyle = MaterialTheme.typography.labelSmall.color(colors.textTertiary)
            
            androidx.compose.foundation.canvas.drawIntoCanvas { canvas ->
                val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
                val layout = textMeasurer.measure(
                    text = androidx.compose.ui.text.AnnotatedString(point.label),
                    style = textStyle,
                    constraints = androidx.compose.ui.text.TextConstraints(width = barWidth * 2)
                )
                canvas.drawText(
                    text = layout,
                    x = x - layout.width / 2,
                    y = height - padding + 16
                )
            }
        }
    }
}

// Data Classes
data class ChartDataPoint(
    val x: Float,
    val value: Float,
    val label: String = "",
    val metadata: Map<String, Any> = emptyMap()
)

data class DonutSegment(
    val label: String,
    val value: Float,
    val color: Color,
    val metadata: Map<String, Any> = emptyMap()
)

data class BarDataPoint(
    val label: String,
    val value: Float,
    val color: Color? = null,
    val metadata: Map<String, Any> = emptyMap()
)

// Real-time Streaming Chart
@Composable
fun SanadStreamingChart(
    modifier: Modifier = Modifier,
    maxPoints: Int = 100,
    chartColor: Color = rememberSanadColors().brandPrimary,
    onNewPoint: ((Float) -> Unit)? = null
) {
    val colors = rememberSanadColors()
    val dataPoints = remember { mutableStateOf<MutableList<ChartDataPoint>>(mutableListOf()) }
    val timeOffset = remember { mutableStateOf(0f) }
    
    // Add new point periodically (for demo)
    androidx.compose.runtime.LaunchedEffect(key1 = Unit) {
        while (true) {
            androidx.compose.runtime.delay(1000)
            val newValue = (Math.random() * 100).toFloat()
            val newPoint = ChartDataPoint(
                x = timeOffset.value,
                value = newValue,
                label = ""
            )
            timeOffset.value += 1f
            
            dataPoints.value = (dataPoints.value + newPoint).takeLast(maxPoints).toMutableList()
            onNewPoint?.invoke(newValue)
        }
    }
    
    SanadLineChart(
        modifier = modifier,
        data = dataPoints.value,
        chartColors = listOf(chartColor),
        showArea = true,
        showPoints = false,
        animate = false,
        gridLines = true,
        labels = false
    )
}

// Helper drawing functions
private fun DrawScope.drawGridLines(
    width: Float, height: Float, padding: Float,
    chartWidth: Float, chartHeight: Float,
    color: Color, horizontalLines: Int, verticalLines: Int
) {
    // Horizontal grid lines
    for (i in 0..horizontalLines) {
        val y = height - padding - (i * chartHeight / horizontalLines)
        drawLine(
            color = color,
            start = androidx.compose.ui.geometry.Offset(padding, y),
            end = androidx.compose.ui.geometry.Offset(width - padding, y),
            strokeWidth = 0.5f
        )
    }
    
    // Vertical grid lines
    for (i in 0..verticalLines) {
        val x = padding + (i * chartWidth / verticalLines)
        drawLine(
            color = color,
            start = androidx.compose.ui.geometry.Offset(x, padding),
            end = androidx.compose.ui.geometry.Offset(x, height - padding),
            strokeWidth = 0.5f
        )
    }
}

private fun DrawScope.drawYAxisLabels(
    padding: Float, chartHeight: Float,
    minY: Float, maxY: Float, steps: Int,
    color: Color, formatter: (Float) -> String
) {
    val textStyle = MaterialTheme.typography.labelSmall.color(color)
    val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
    
    for (i in 0..steps) {
        val value = maxY - (i * (maxY - minY) / steps)
        val y = padding + (i * chartHeight / steps)
        val text = formatter(value)
        
        val layout = textMeasurer.measure(
            text = androidx.compose.ui.text.AnnotatedString(text),
            style = textStyle,
            constraints = androidx.compose.ui.text.TextConstraints(width = padding - 8)
        )
        
        drawText(
            text = layout,
            x = padding - layout.width - 8,
            y = y - layout.height / 2
        )
    }
}

private fun DrawScope.drawXAxisLabels(
    padding: Float, chartWidth: Float,
    data: List<ChartDataPoint>,
    color: Color, formatter: (Float) -> String
) {
    val textStyle = MaterialTheme.typography.labelSmall.color(color)
    val textMeasurer = remember { androidx.compose.ui.text.TextMeasurer() }
    
    val step = max(1, data.size / 8)
    
    for (i in data.indices step step) {
        val point = data[i]
        val x = padding + (point.x / data.last().x * chartWidth)
        val text = point.label.ifBlank { formatter(point.x) }
        
        val layout = textMeasurer.measure(
            text = androidx.compose.ui.text.AnnotatedString(text),
            style = textStyle,
            constraints = androidx.compose.ui.text.TextConstraints(width = chartWidth / 4)
        )
        
        drawText(
            text = layout,
            x = x - layout.width / 2,
            y = size.height - padding + 8
        )
    }
}

private fun DrawScope.drawAreaPath(
    data: List<ChartDataPoint>, animationProgress: Float,
    padding: Float, chartWidth: Float, chartHeight: Float,
    minY: Float, range: Float, color: Color
) {
    val path = Path()
    var first = true
    
    data.forEachIndexed { index, point ->
        val animatedIndex = (index.toFloat() / (data.size - 1) * animationProgress * (data.size - 1)).toInt()
        if (animatedIndex < index) return@forEachIndexed
        
        val x = padding + (point.x / data.last().x * chartWidth)
        val y = size.height - padding - ((point.value - minY) / range * chartHeight)
        
        if (first) {
            path.moveTo(x, size.height - padding)
            path.lineTo(x, y)
            first = false
        } else {
            path.lineTo(x, y)
        }
    }
    
    // Close the path
    val lastPoint = data.last()
    val lastX = padding + (lastPoint.x / data.last().x * chartWidth)
    path.lineTo(lastX, size.height - padding)
    path.close()
    
    drawPath(path, color = color, style = androidx.compose.ui.graphics.drawscope.Fill)
}

private fun DrawScope.drawLinePath(
    data: List<ChartDataPoint>, animationProgress: Float,
    padding: Float, chartWidth: Float, chartHeight: Float,
    minY: Float, range: Float, color: Color, strokeWidth: Float
) {
    val path = Path()
    var first = true
    
    data.forEachIndexed { index, point ->
        val animatedIndex = (index.toFloat() / (data.size - 1) * animationProgress * (data.size - 1)).toInt()
        if (animatedIndex < index) return@forEachIndexed
        
        val x = padding + (point.x / data.last().x * chartWidth)
        val y = size.height - padding - ((point.value - minY) / range * chartHeight)
        
        if (first) {
            path.moveTo(x, y)
            first = false
        } else {
            path.lineTo(x, y)
        }
    }
    
    drawPath(
        path,
        color = color,
        style = Stroke(width = strokeWidth, cap = StrokeCap.Round, join = StrokeJoin.Round)
    )
}

private fun DrawScope.drawPoints(
    data: List<ChartDataPoint>, animationProgress: Float,
    padding: Float, chartWidth: Float, chartHeight: Float,
    minY: Float, range: Float, color: Color, pointRadius: Float
) {
    data.forEachIndexed { index, point ->
        val animatedIndex = (index.toFloat() / (data.size - 1) * animationProgress * (data.size - 1)).toInt()
        if (animatedIndex < index) return@forEachIndexed
        
        val x = padding + (point.x / data.last().x * chartWidth)
        val y = size.height - padding - ((point.value - minY) / range * chartHeight)
        
        drawCircle(
            color = color,
            center = androidx.compose.ui.geometry.Offset(x, y),
            radius = pointRadius,
            style = androidx.compose.ui.graphics.drawscope.Fill
        )
        
        // White center dot
        drawCircle(
            color = MaterialTheme.colorScheme.surface,
            center = androidx.compose.ui.geometry.Offset(x, y),
            radius = pointRadius - 1.5f,
            style = androidx.compose.ui.graphics.drawscope.Fill
        )
    }
}