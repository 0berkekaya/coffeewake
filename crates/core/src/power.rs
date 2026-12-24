// All calls run on the engine thread. Never keep a display request without a system request.
#[cfg(target_os = "macos")]
mod native {
    use std::ffi::c_void;
    type CF = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(a: CF, s: *const i8, encoding: u32) -> CF;
        fn CFRelease(a: CF);
    }
    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOPMAssertionCreateWithName(t: CF, level: u32, name: CF, id: *mut u32) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
    }
    #[derive(Default)]
    pub struct Power([u32; 2]);
    impl Power {
        pub fn apply(&mut self, active: bool, display: bool) -> Result<(), String> {
            for i in if active { [0, 1] } else { [1, 0] } {
                let wanted = active && (i == 0 || display);
                let slot = &mut self.0[i];
                if (*slot != 0) == wanted {
                    continue;
                }
                // SAFETY: both CF strings live until the synchronous call returns, each reference is released once.
                let rc = unsafe {
                    if wanted {
                        let make = |p| CFStringCreateWithCString(std::ptr::null(), p, 0x08000100);
                        let kind = make(
                            [
                                c"PreventUserIdleSystemSleep",
                                c"PreventUserIdleDisplaySleep",
                            ][i]
                                .as_ptr(),
                        );
                        let name = make(c"Coffeewake".as_ptr());
                        let rc = IOPMAssertionCreateWithName(kind, 255, name, slot);
                        CFRelease(kind);
                        CFRelease(name);
                        rc
                    } else {
                        let rc = IOPMAssertionRelease(*slot);
                        if rc == 0 {
                            *slot = 0
                        }
                        rc
                    }
                };
                if rc != 0 {
                    return Err(format!("IOKit error {rc}"));
                }
            }
            Ok(())
        }
    }
}
#[cfg(windows)]
mod native {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }
    #[derive(Default)]
    pub struct Power(u32);
    impl Power {
        pub fn apply(&mut self, active: bool, display: bool) -> Result<(), String> {
            let flags = 0x80000000 | u32::from(active) | (u32::from(active && display) << 1);
            if self.0 != flags {
                // SAFETY: these flags affect only the calling engine thread.
                if unsafe { SetThreadExecutionState(flags) } == 0 {
                    return Err("Windows refused the sleep request".into());
                }
                self.0 = flags;
            }
            Ok(())
        }
    }
}
pub use native::Power;
impl Drop for Power {
    fn drop(&mut self) {
        let _ = self.apply(false, false);
    }
}
