package net.is7mc.ldclient.ui.components

import androidx.compose.ui.Alignment
import androidx.compose.material3.TextButton
import androidx.compose.material3.AlertDialog
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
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
    onRemoveAccount: (String) -> Unit,
) {
    val isVi = language == AppLanguage.VI
    var tab by remember { mutableStateOf(AccountKind.OFFLINE) }
    var offlineName by remember { mutableStateOf("") }
    var pendingRemoval by remember { mutableStateOf<AccountSummary?>(null) }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 8.dp)
            .navigationBarsPadding()
            .imePadding(),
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
                    "Đăng nhập Microsoft chưa hỗ trợ trên Android."
                } else {
                    "Microsoft sign-in is not available on Android yet."
                },
                color = Is7mcSecondary,
                fontSize = 13.sp,
            )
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
                    .heightIn(min = 48.dp),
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
                            modifier = Modifier.padding(start = 12.dp, end = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                acct.displayName,
                                color = Is7mcText,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.weight(1f),
                            )
                            Text(
                                text = if (acct.kind == AccountKind.MICROSOFT) "MS" else "OFFLINE",
                                color = if (selected) Is7mcSuccess else Is7mcSecondary,
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                            )
                            TextButton(onClick = { pendingRemoval = acct }) {
                                Text(if (isVi) "Xóa" else "Remove", color = Is7mcError, fontSize = 12.sp)
                            }
                        }
                    }
                }
            }
        }
    }

    pendingRemoval?.let { acct ->
        AlertDialog(
            onDismissRequest = { pendingRemoval = null },
            title = { Text(if (isVi) "Xóa tài khoản?" else "Remove account?") },
            text = { Text(acct.displayName) },
            confirmButton = {
                TextButton(
                    onClick = {
                        onRemoveAccount(acct.accountId)
                        pendingRemoval = null
                    },
                ) { Text(if (isVi) "Xóa" else "Remove", color = Is7mcError) }
            },
            dismissButton = {
                TextButton(onClick = { pendingRemoval = null }) { Text(if (isVi) "Hủy" else "Cancel") }
            },
        )
    }
}
