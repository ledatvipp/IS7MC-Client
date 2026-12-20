package net.is7mc.ldclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            Is7mcTheme {
                HomeScreen()
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeScreen() {
    var activeSheet by remember { mutableStateOf<String?>(null) }
    var selectedEngine by remember { mutableStateOf("classic") }
    var selectedVersion by remember { mutableStateOf("1.21.11") }
    var accountTab by remember { mutableStateOf("microsoft") }
    var offlineName by remember { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    listOf(Is7mcBg, Is7mcSurface, Is7mcBg)
                )
            )
            .safeDrawingPadding()
            .padding(horizontal = 20.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        // Top bar
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "IS7MC CLIENT",
                color = Is7mcGold,
                fontWeight = FontWeight.ExtraBold,
                fontSize = 16.sp,
            )
            TextButton(onClick = { activeSheet = "account" }) {
                Text(text = "Tài khoản ▾", color = Is7mcText)
            }
        }

        // Hero
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = "IS7MC\nCLIENT",
                color = Is7mcGold,
                fontSize = 44.sp,
                lineHeight = 42.sp,
                fontWeight = FontWeight.Black,
                fontStyle = FontStyle.Italic,
            )
            Text(
                text = "play.is7mc.net • Chưa kiểm tra",
                color = Is7mcSecondary,
                fontSize = 13.sp,
            )
        }

        // Bottom 3-button action area (48dp+ touch targets)
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp),
                color = Is7mcSurface,
                onClick = { activeSheet = "version" },
            ) {
                Text(
                    text = "${if (selectedEngine == "native") "Native" else "Classic"} • $selectedVersion",
                    color = Is7mcText,
                    modifier = Modifier.padding(14.dp),
                )
            }

            Button(
                onClick = { activeSheet = "account" },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(54.dp),
                shape = RoundedCornerShape(12.dp),
                colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
            ) {
                Text(
                    text = "▶ CHƠI NGAY",
                    color = Is7mcBg,
                    fontWeight = FontWeight.Black,
                    fontSize = 18.sp,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedButton(
                    onClick = { activeSheet = "version" },
                    modifier = Modifier
                        .weight(1f)
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text("Phiên bản", color = Is7mcText)
                }
                OutlinedButton(
                    onClick = { activeSheet = "settings" },
                    modifier = Modifier
                        .weight(1f)
                        .height(48.dp),
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text("Cài đặt", color = Is7mcText)
                }
            }
        }
    }

    if (activeSheet != null) {
        ModalBottomSheet(
            onDismissRequest = { activeSheet = null },
            containerColor = Is7mcSurface,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 20.dp, vertical = 12.dp)
                    .navigationBarsPadding(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                when (activeSheet) {
                    "version" -> {
                        Text("Phiên bản", color = Is7mcText, fontWeight = FontWeight.Bold, fontSize = 18.sp)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = { selectedEngine = "native" }, modifier = Modifier.weight(1f)) {
                                Text("Native")
                            }
                            Button(onClick = { selectedEngine = "classic" }, modifier = Modifier.weight(1f)) {
                                Text("Classic")
                            }
                        }
                        Text("Mặc định IS7MC: 1.21.11 (pending-test). 1.21.4 online bị khóa bảo mật.", color = Is7mcSecondary, fontSize = 12.sp)
                        Button(onClick = { activeSheet = null }, modifier = Modifier.fillMaxWidth()) {
                            Text("Áp dụng")
                        }
                    }
                    "account" -> {
                        Text("Tài khoản", color = Is7mcText, fontWeight = FontWeight.Bold, fontSize = 18.sp)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = { accountTab = "microsoft" }, modifier = Modifier.weight(1f)) {
                                Text("Microsoft")
                            }
                            Button(onClick = { accountTab = "offline" }, modifier = Modifier.weight(1f)) {
                                Text("Offline")
                            }
                        }
                        if (accountTab == "microsoft") {
                            Text("Đăng nhập bằng luồng Microsoft OAuth chính thức (không form mật khẩu).", color = Is7mcSecondary, fontSize = 12.sp)
                        } else {
                            OutlinedTextField(
                                value = offlineName,
                                onValueChange = { if (it.length <= 16) offlineName = it },
                                label = { Text("Tên người chơi (Offline)") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                        Button(onClick = { activeSheet = null }, modifier = Modifier.fillMaxWidth()) {
                            Text("Đóng")
                        }
                    }
                    "settings" -> {
                        Text("Cài đặt", color = Is7mcText, fontWeight = FontWeight.Bold, fontSize = 18.sp)
                        Text("Android build đang chờ cài Android SDK/NDK & thiết bị ARM64 vật lý.", color = Is7mcSecondary, fontSize = 12.sp)
                        Button(onClick = { activeSheet = null }, modifier = Modifier.fillMaxWidth()) {
                            Text("Đóng")
                        }
                    }
                }
            }
        }
    }
}
