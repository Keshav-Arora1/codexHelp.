# Linux uinput

`desktop-daemon` creates `/dev/uinput` virtual relative mouse device.

Permission options:
- Temporary: `sudo setfacl -m u:$USER:rw /dev/uinput`
- Persistent: udev rule for `uinput` group.
