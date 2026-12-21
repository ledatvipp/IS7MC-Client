package net.is7mc.ldclient

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val Is7mcBg = Color(0xFF08090D)
val Is7mcSurface = Color(0xFF11141C)
val Is7mcElevated = Color(0xFF191E2A)
val Is7mcGold = Color(0xFFFFC324)
val Is7mcOrange = Color(0xFFFF8800)
val Is7mcCyan = Color(0xFF38BDF8)
val Is7mcBorder = Color(0xFF3B3124)
val Is7mcText = Color(0xFFF7F7FA)
val Is7mcSecondary = Color(0xFFA4A8B2)
val Is7mcSuccess = Color(0xFF34D399)
val Is7mcError = Color(0xFFF87171)

private val DarkPalette = darkColorScheme(
    primary = Is7mcGold,
    secondary = Is7mcOrange,
    tertiary = Is7mcCyan,
    background = Is7mcBg,
    surface = Is7mcSurface,
    surfaceVariant = Is7mcElevated,
    onPrimary = Is7mcBg,
    onSecondary = Is7mcBg,
    onBackground = Is7mcText,
    onSurface = Is7mcText,
    error = Is7mcError,
)

@Composable
fun Is7mcTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = DarkPalette,
        content = content,
    )
}
