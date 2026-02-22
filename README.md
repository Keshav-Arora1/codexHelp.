# SuperTouchpad (Sprint-0 PoC)

Android app + Rust desktop daemon for phone-as-touchpad.

## Repo layout

- `phone-android/`: Kotlin Compose UI + NDK gesture engine + Bluetooth HID skeleton.
- `desktop-daemon/`: Rust UDP listener, protobuf decode, jitter buffer, smoothing, Linux uinput injector.
- `shared/protocol/`: protobuf schema.
- `benchmarks/latency-test/`: latency bench script and sample output.
- `docs/`: protocol, latency, HID, and platform notes.

## Quick start

### Android build
```bash
cd phone-android
gradle --no-daemon assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### Desktop daemon build (Linux)
```bash
cd desktop-daemon
cargo build --release
sudo setfacl -m u:$USER:rw /dev/uinput
./target/release/desktop-daemon --listen-port 55555
```

### Bench
```bash
cd benchmarks/latency-test
python3 phone_sender.py --host <daemon_ip> --port 55555 --hz 120 --samples 300
```

## CI

GitHub Actions builds Linux daemon and Android debug APK, runs rust fmt/clippy/tests.

## Security and privacy

- App requires Bluetooth + network permissions to advertise HID and stream UDP telemetry.
- UDP telemetry is unencrypted on LAN in this PoC. Production should use DTLS/authenticated channel.
- Bluetooth HID behavior can vary by Android vendor firmware; fallback is UDP-based desktop injection.

## Acceptance status (Sprint-0)

- ✅ Android project skeleton and touch canvas UI.
- ✅ JNI native sender writes compact packets over UDP.
- ✅ Rust daemon receives/decode protobuf path, jitter/smoothing, Linux uinput injection.
- ✅ Bench script + sample CSV included.
- ⚠️ macOS and Windows injectors are TODO placeholders for later sprint.
