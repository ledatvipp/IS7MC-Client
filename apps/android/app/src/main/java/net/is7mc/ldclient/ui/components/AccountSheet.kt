package net.is7mc.ldclient.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.is7mc.ldclient.Is7mcBg
import net.is7mc.ldclient.Is7mcBorder
import net.is7mc.ldclient.Is7mcError
import net.is7mc.ldclient.Is7mcGold
import net.is7mc.ldclient.Is7mcOrange
import net.is7mc.ldclient.Is7mcSecondary
import net.is7mc.ldclient.Is7mcSuccess
import net.is7mc.ldclient.Is7mcText
import net.is7mc.ldclient.core.AccountKind
import net.is7mc.ldclient.core.AccountSummary
import net.is7mc.ldclient.core.AppLanguage

@Composable
fun AccountSheet(
    language: AppLanguage,
    accounts: List<AccountSummary>,
    activeAccountId: String?,
    errorMessage: String?,
    onCreateOffline: (String) -> Unit,
    onSelectAccount: (String) -> Unit,
    onClose: () -> Unit,
) {
    val isVi = language == AppLanguage.VI
    var tab by remember { mutableStateOf(AccountKind.MICROSOFT) }
    var offlineName by remember { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp, vertical = 8.dp)
            .navigationBarsPadding(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = if (isVi) "Tài khoản" else "Accounts",
            color = Is7mcText,
            fontWeight = FontWeight.Bold,
            fontSize = 18.sp,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            FilterChip(
                selected = tab == AccountKind.MICROSOFT,
                onClick = { tab = AccountKind.MICROSOFT },
                label = { Text("Microsoft") },
                modifier = Modifier.weight(1f),
            )
            FilterChip(
                selected = tab == AccountKind.OFFLINE,
                onClick = { tab = AccountKind.OFFLINE },
                label = { Text("Offline") },
                modifier = Modifier.weight(1f),
            )
        }

        if (tab == AccountKind.MICROSOFT) {
            Text(
                text = if (isVi) {
                    "Đăng nhập Microsoft qua trình duyệt hệ thống (OAuth 2.0 + PKCE chính thức, không nhập mật khẩu trong ứng dụng)."
                } else {
                    "Sign in with Microsoft via the system browser (official OAuth 2.0 + PKCE, never an in-app password form)."
                },
                color = Is7mcSecondary,
                fontSize = 12.sp,
            )
            Button(
                onClick = onClose,
                enabled = false,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp),
                shape = RoundedCornerShape(12.dp),
            ) {
                Text(if (isVi) "Chờ cấu hình Client ID Android" else "Android OAuth Client ID pending")
            }
        } else {
            // Offline username field appears strictly in Offline mode.
            OutlinedTextField(
                value = offlineName,
                onValueChange = { if (it.length <= 16) offlineName = it },
                label = { Text(if (isVi) "Tên người chơi (Offline)" else "Player name (Offline)") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            Button(
                onClick = {
                    onCreateOffline(offlineName)
                    offlineName = ""
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp),
                shape = RoundedCornerShape(12.dp),
                colors = ButtonDefaults.buttonColors(containerColor = Is7mcOrange),
            ) {
                Text(
                    text = if (isVi) "Thêm & chọn tài khoản Offline" else "Add & select Offline profile",
                    color = Is7mcBg,
                    fontWeight = FontWeight.Bold,
                )
            }
        }

        errorMessage?.let { msg ->
            Text(text = msg, color = Is7mcError, fontSize = 12.sp)
        }

        if (accounts.isNotEmpty()) {
            Text(
                text = if (isVi) "ĐÃ LƯU" else "SAVED",
                color = Is7mcGold,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
            )
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                accounts.forEach { acct ->
                    val selected = acct.accountId == activeAccountId
                    Surface(
                        onClick = { onSelectAccount(acct.accountId) },
                        shape = RoundedCornerShape(10.dp),
                        color = Is7mcBg,
                        border = BorderStroke(1.dp, if (selected) Is7mcSuccess else Is7mcBorder),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier.padding(12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(acct.displayName, color = Is7mcText, fontWeight = FontWeight.SemiBold)
                            Text(
                                text = if (acct.kind == AccountKind.MICROSOFT) "MS" else "OFFLINE",
                                color = if (selected) Is7mcSuccess else Is7mcSecondary,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                            )
                        }
                    }
                }
            }
        }
    }
}
