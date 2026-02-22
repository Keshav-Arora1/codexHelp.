package com.supertouchpad

import android.annotation.SuppressLint
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothHidDevice
import android.bluetooth.BluetoothProfile
import android.content.Context
import android.util.Log
import java.util.concurrent.Executor

class BluetoothHidController(private val context: Context) {
    private val adapter: BluetoothAdapter? = BluetoothAdapter.getDefaultAdapter()
    private var hidDevice: BluetoothHidDevice? = null

    private val callback = object : BluetoothHidDevice.Callback() {
        override fun onConnectionStateChanged(device: BluetoothDevice?, state: Int) {
            Log.i(TAG, "HID connection state=$state device=$device")
        }
    }

    @SuppressLint("MissingPermission")
    fun setEnabled(enabled: Boolean) {
        if (!enabled) {
            hidDevice?.unregisterApp()
            return
        }

        adapter?.getProfileProxy(context, object : BluetoothProfile.ServiceListener {
            override fun onServiceConnected(profile: Int, proxy: BluetoothProfile?) {
                hidDevice = proxy as? BluetoothHidDevice
                val sdp = BluetoothHidDeviceAppSdpSettings.mouseSdp
                hidDevice?.registerApp(sdp, null, null, Executor { it.run() }, callback)
                Log.i(TAG, "HID app registered")
            }

            override fun onServiceDisconnected(profile: Int) {
                hidDevice = null
            }
        }, BluetoothProfile.HID_DEVICE)
    }

    private object BluetoothHidDeviceAppSdpSettings {
        val mouseDescriptor = byteArrayOf(
            0x05, 0x01, // Usage Page (Generic Desktop)
            0x09, 0x02, // Usage (Mouse)
            0xA1.toByte(), 0x01, // Collection (Application)
            0x09, 0x01, // Usage (Pointer)
            0xA1.toByte(), 0x00, // Collection (Physical)
            0x05, 0x09, // Usage Page (Button)
            0x19, 0x01,
            0x29, 0x03,
            0x15, 0x00,
            0x25, 0x01,
            0x95, 0x03,
            0x75, 0x01,
            0x81.toByte(), 0x02,
            0x95, 0x01,
            0x75, 0x05,
            0x81.toByte(), 0x01,
            0x05, 0x01,
            0x09, 0x30,
            0x09, 0x31,
            0x15, 0x81.toByte(),
            0x25, 0x7F,
            0x75, 0x08,
            0x95, 0x02,
            0x81.toByte(), 0x06,
            0xC0.toByte(),
            0xC0.toByte()
        )

        val mouseSdp = android.bluetooth.BluetoothHidDeviceAppSdpSettings(
            "SuperTouchpad",
            "Phone-as-mouse PoC",
            "SuperTouchpad",
            BluetoothHidDevice.SUBCLASS1_COMBO,
            mouseDescriptor
        )
    }

    companion object {
        private const val TAG = "BluetoothHidController"
    }
}
