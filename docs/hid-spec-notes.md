# HID Spec Notes

- Android side uses `BluetoothHidDevice` with a basic mouse descriptor.
- Descriptor advertises buttons + relative X/Y movement.
- Vendor firmware differences exist; some devices reject HID_DEVICE role.
- Fallback path for Sprint-0 is UDP-only pointer injection through desktop daemon.
