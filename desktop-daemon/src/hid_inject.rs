//! Platform HID mouse injection backends.

use anyhow::Result;

pub trait HidInjector {
    fn inject_relative(&mut self, dx: i32, dy: i32) -> Result<()>;
}

#[cfg(target_os = "linux")]
pub mod platform {
    use super::HidInjector;
    use anyhow::Result;
    use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
    use evdev::{AttributeSet, EventType, InputEvent, Key, RelativeAxisType};

    pub struct LinuxUInput {
        dev: VirtualDevice,
    }

    impl LinuxUInput {
        pub fn create() -> Result<Self> {
            let mut keys = AttributeSet::<Key>::new();
            keys.insert(Key::BTN_LEFT);

            let mut rel = AttributeSet::<RelativeAxisType>::new();
            rel.insert(RelativeAxisType::REL_X);
            rel.insert(RelativeAxisType::REL_Y);

            let dev = VirtualDeviceBuilder::new()?
                .name("SuperTouchpad Mouse")
                .with_keys(&keys)?
                .with_relative_axes(&rel)?
                .build()?;

            Ok(Self { dev })
        }
    }

    impl HidInjector for LinuxUInput {
        fn inject_relative(&mut self, dx: i32, dy: i32) -> Result<()> {
            let events = [
                InputEvent::new(EventType::RELATIVE, RelativeAxisType::REL_X.0, dx),
                InputEvent::new(EventType::RELATIVE, RelativeAxisType::REL_Y.0, dy),
                InputEvent::new(EventType::SYNCHRONIZATION, 0, 0),
            ];
            self.dev.emit(&events)?;
            Ok(())
        }
    }
}

#[cfg(target_os = "windows")]
pub mod platform {
    use super::HidInjector;
    use anyhow::Result;

    pub struct WindowsInjector;

    impl WindowsInjector {
        pub fn create() -> Result<Self> {
            Ok(Self)
        }
    }

    impl HidInjector for WindowsInjector {
        fn inject_relative(&mut self, _dx: i32, _dy: i32) -> Result<()> {
            Ok(())
        }
    }
}

#[cfg(target_os = "macos")]
pub mod platform {
    use super::HidInjector;
    use anyhow::Result;

    pub struct MacInjector;

    impl MacInjector {
        pub fn create() -> Result<Self> {
            Ok(Self)
        }
    }

    impl HidInjector for MacInjector {
        fn inject_relative(&mut self, _dx: i32, _dy: i32) -> Result<()> {
            Ok(())
        }
    }
}
