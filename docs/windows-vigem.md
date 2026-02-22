# Windows ViGEm Plan

Sprint-0 includes stub injector. Planned Sprint-2 integration:

1. Install ViGEmBus driver.
2. Use Rust ViGEm client crate for virtual pointer/gamepad compatibility.
3. Fallback to Win32 `SendInput` if ViGEm unavailable.
