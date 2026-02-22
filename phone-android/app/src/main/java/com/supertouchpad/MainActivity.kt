package com.supertouchpad

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    private val hidController by lazy { BluetoothHidController(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        NativeBridge.initUdp("127.0.0.1", 55555)
        setContent {
            MaterialTheme {
                TouchpadScreen(
                    onToggleHid = { hidController.setEnabled(it) },
                    onSampleRateChanged = { NativeBridge.setSampleRate(it) },
                    onUdpConfig = { ip, port -> NativeBridge.initUdp(ip, port) }
                )
            }
        }
    }
}

@Composable
private fun TouchpadScreen(
    onToggleHid: (Boolean) -> Unit,
    onSampleRateChanged: (Int) -> Unit,
    onUdpConfig: (String, Int) -> Unit,
) {
    var hidEnabled by remember { mutableStateOf(false) }
    var udpEnabled by remember { mutableStateOf(true) }
    var sampleRate by remember { mutableStateOf(120) }
    var host by remember { mutableStateOf("192.168.1.2") }
    var port by remember { mutableStateOf("55555") }
    var touchPoint by remember { mutableStateOf(Offset.Unspecified) }

    Column(
        modifier = Modifier.fillMaxSize().padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onClick = {
                hidEnabled = !hidEnabled
                onToggleHid(hidEnabled)
            }) { Text(if (hidEnabled) "Bluetooth HID ON" else "Bluetooth HID OFF") }
            Button(onClick = {
                udpEnabled = !udpEnabled
                NativeBridge.setUdpEnabled(udpEnabled)
            }) { Text(if (udpEnabled) "UDP ON" else "UDP OFF") }
        }

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf(60, 120, 240).forEach { rate ->
                Button(onClick = {
                    sampleRate = rate
                    onSampleRateChanged(rate)
                }) { Text("${rate}Hz") }
            }
            Text("Current: ${sampleRate}Hz")
        }

        OutlinedTextField(value = host, onValueChange = { host = it }, label = { Text("Daemon IP") })
        OutlinedTextField(value = port, onValueChange = { port = it }, label = { Text("Daemon Port") })
        Button(onClick = { onUdpConfig(host, port.toIntOrNull() ?: 55555) }) { Text("Apply UDP target") }

        Canvas(
            modifier = Modifier
                .fillMaxWidth()
                .height(420.dp)
                .pointerInput(Unit) {
                    detectDragGestures(
                        onDragStart = { start -> touchPoint = start },
                        onDrag = { change, dragAmount ->
                            touchPoint = change.position
                            NativeBridge.encodeAndSendFrame(dragAmount.x, dragAmount.y, if (udpEnabled) 1 else 0)
                        },
                        onDragEnd = { touchPoint = Offset.Unspecified }
                    )
                }
        ) {
            drawRect(Color(0xFF10161C))
            if (touchPoint != Offset.Unspecified) {
                drawCircle(Color.Cyan, radius = 28f, center = touchPoint)
            }
        }

        Text("Touchpad active. Move finger on the canvas to stream UDP frames.")
    }
}

object NativeBridge {
    init {
        System.loadLibrary("gesture_engine")
    }

    external fun initUdp(host: String, port: Int)
    external fun setUdpEnabled(enabled: Boolean)
    external fun setSampleRate(hz: Int)
    external fun encodeAndSendFrame(dx: Float, dy: Float, active: Int)
}
