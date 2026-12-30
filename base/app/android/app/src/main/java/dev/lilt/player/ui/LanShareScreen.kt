package dev.lilt.player.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.lilt.player.lan.LanShareManager
import kotlinx.coroutines.delay

/**
 * Android side of the LAN library sharing feature. The phone hosts a local
 * service; the PC discovers it on the same Wi-Fi/hotspot and enters this
 * matching code. Nothing leaves the local network.
 */
@Composable
fun LanShareScreen(onBack: () -> Unit) {
    val context = LocalContext.current
    val state by LanShareManager.state.collectAsStateWithLifecycle()
    var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            nowMs = System.currentTimeMillis()
            delay(1_000L)
        }
    }
    val remaining = ((state.pairingExpiresAt - nowMs) / 1000L).coerceAtLeast(0L)

    Scaffold(
        modifier = Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.statusBars),
        topBar = { AppBar(title = t("Connect to computer", "连接电脑"), onBack = onBack) },
    ) { inner ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(inner)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 18.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                t(
                    "Share this phone's library with Lilt on your computer. Both devices must be on the same Wi-Fi or phone hotspot. The library stays read-only for the computer; only playback history, play counts and listening time are sent back.",
                    "把本机曲库共享给同一 Wi-Fi 或手机热点下的电脑版 Lilt。电脑只能读取本机曲库，不能收藏、编辑或删除；电脑播放后会回传最近播放、播放次数和听歌时长。",
                ),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )

            state.error?.let { error ->
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = MaterialTheme.colorScheme.errorContainer,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.onErrorContainer,
                        fontSize = 13.sp,
                        modifier = Modifier.padding(14.dp),
                    )
                }
            }

            if (!state.active) {
                Button(
                    onClick = { LanShareManager.start(context) },
                    enabled = !state.starting,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    if (state.starting) {
                        CircularProgressIndicator(
                            modifier = Modifier.width(18.dp).height(18.dp),
                            strokeWidth = 2.dp,
                        )
                        Spacer(Modifier.width(8.dp))
                    }
                    Text(
                        if (state.starting) t("Starting sharing…", "正在开启共享…")
                        else t("Start sharing", "开启共享"),
                    )
                }
                if (state.pairedDevices.isNotEmpty()) {
                    Text(
                        t("Paired computers", "已配对的电脑") + ": " + state.pairedDevices.joinToString(),
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }

            if (state.active) {
                Surface(
                    shape = RoundedCornerShape(18.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 18.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(
                            t("Matching code", "匹配码"),
                            fontSize = 12.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Spacer(Modifier.height(6.dp))
                        Text(
                            state.pairingCode.chunked(3).joinToString(" "),
                            fontSize = 38.sp,
                            fontWeight = FontWeight.Bold,
                            fontFamily = FontFamily.Monospace,
                            letterSpacing = 2.sp,
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Spacer(Modifier.height(4.dp))
                        Text(
                            if (remaining > 0) {
                                t("Expires in ${remaining}s", "${remaining} 秒后刷新")
                            } else {
                                t("Refreshing…", "正在刷新…")
                            },
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Spacer(Modifier.height(8.dp))
                        TextButton(onClick = { LanShareManager.refreshCode(context) }) {
                            Text(t("New code", "换一个匹配码"))
                        }
                    }
                }

                Text(
                    t(
                        "On the PC open Phone library → Find phone, choose “${state.phoneName}”, then enter this code. Keep sharing on while you listen; the phone can stay locked with the screen off.",
                        "在电脑打开「手机曲库 → 查找手机」，选择「${state.phoneName}」后输入匹配码。听歌期间保持共享开启即可，手机可以锁屏熄屏。",
                    ),
                    fontSize = 12.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )

                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(Modifier.fillMaxWidth().padding(14.dp)) {
                        Text(
                            t("Connected computers", "已连接的电脑"),
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 13.5.sp,
                        )
                        Spacer(Modifier.height(4.dp))
                        Text(
                            if (state.connectedDevices.isEmpty()) t("Waiting for a computer", "等待电脑连接")
                            else state.connectedDevices.joinToString(),
                            fontSize = 13.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }

                if (state.pairedDevices.isNotEmpty()) {
                    Text(
                        t("Paired computers", "已配对的电脑") + ": " + state.pairedDevices.joinToString(),
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
                    if (state.connectedDevices.isNotEmpty()) {
                        OutlinedButton(
                            onClick = { LanShareManager.disconnectAll(context) },
                            modifier = Modifier.weight(1f),
                        ) {
                            Text(t("Disconnect", "断开连接"), fontSize = 12.5.sp)
                        }
                    }
                    if (state.pairedDevices.isNotEmpty()) {
                        OutlinedButton(
                            onClick = { LanShareManager.unpairAll(context) },
                            modifier = Modifier.weight(1f),
                        ) {
                            Text(t("Unpair all", "解除全部配对"), fontSize = 12.5.sp, textAlign = TextAlign.Center)
                        }
                    }
                }

                Button(
                    onClick = { LanShareManager.stop(context) },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(t("Stop sharing", "停止共享"))
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}
