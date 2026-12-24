use super::*;
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Battery {
    pub percent: u8,
    pub on_battery: bool,
}

#[cfg(target_os = "macos")]
fn sample() -> Option<Battery> {
    extern "C" {
        fn cw_battery(percent: *mut u8, discharging: *mut u8) -> i32;
    }
    let (mut percent, mut discharging) = (0, 0);
    // SAFETY: both byte pointers live throughout this synchronous C call.
    (unsafe { cw_battery(&mut percent, &mut discharging) } != 0).then_some(Battery {
        percent,
        on_battery: discharging != 0,
    })
}
#[cfg(windows)]
fn sample() -> Option<Battery> {
    #[repr(C)]
    #[derive(Default)]
    struct PowerStatus {
        ac: u8,
        flags: u8,
        percent: u8,
        saver: u8,
        remaining: u32,
        full: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(state: *mut PowerStatus) -> i32;
    }
    let mut p = PowerStatus::default();
    // SAFETY: PowerStatus has the documented SYSTEM_POWER_STATUS layout.
    if unsafe { GetSystemPowerStatus(&mut p) } == 0
        || p.flags & 128 != 0
        || p.percent > 100
        || p.ac > 1
    {
        return None;
    }
    Some(Battery {
        percent: p.percent,
        on_battery: p.ac == 0,
    })
}
pub fn read() -> Option<Battery> {
    use std::sync::Mutex;
    static CACHE: Mutex<Option<(Instant, Option<Battery>)>> = Mutex::new(None);
    let mut lock = CACHE.lock().ok()?;
    if let Some((at, sample)) = *lock {
        if at.elapsed() < Duration::from_secs(4) {
            return sample;
        }
    }
    let value = sample();
    *lock = Some((Instant::now(), value));
    value
}
#[derive(Default, Debug)]
pub enum Guard {
    #[default]
    Ready,
    Warning(Instant),
    Extra(Instant),
}
impl Guard {
    pub fn tick(
        &mut self,
        now: Instant,
        active: bool,
        prefs: &Preferences,
        battery: Option<Battery>,
    ) -> bool {
        if !active
            || !prefs.protect
            || battery.is_some_and(|b| !b.on_battery || b.percent > prefs.threshold)
        {
            *self = Self::Ready;
            return false;
        }
        match self {
            Self::Ready if battery.is_some() => {
                *self = Self::Warning(now + Duration::from_secs(60))
            }
            Self::Warning(end) | Self::Extra(end) if now >= *end => {
                *self = Self::Ready;
                return true;
            }
            _ => (),
        }
        false
    }
    pub fn allow_extra(&mut self, now: Instant) -> Result<()> {
        if !matches!(self,Self::Warning(end) if now<*end) {
            return Err("No pending battery warning".into());
        }
        *self = Self::Extra(now + Duration::from_secs(600));
        Ok(())
    }
    pub fn remaining(&self, now: Instant) -> (Option<u64>, Option<u64>) {
        let left =
            |d: Instant| Some(d.saturating_duration_since(now).as_millis().div_ceil(1000) as u64);
        match self {
            Self::Warning(d) => (left(*d), None),
            Self::Extra(d) => (None, left(*d)),
            Self::Ready => (None, None),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn source(n: u8) -> Option<Battery> {
        Some(Battery {
            percent: n,
            on_battery: true,
        })
    }
    #[test]
    fn unplug_and_cancel() {
        let mut g = Guard::Ready;
        let t = Instant::now();
        let p = Preferences::default();
        for b in [
            None,
            source(21),
            Some(Battery {
                percent: 10,
                on_battery: false,
            }),
        ] {
            assert!(!g.tick(t, true, &p, b));
            assert_eq!(g.remaining(t), (None, None))
        }
        assert!(!g.tick(t, true, &p, source(20)));
        assert_eq!(g.remaining(t).0, Some(60));
        assert!(!g.tick(
            t,
            true,
            &p,
            Some(Battery {
                percent: 17,
                on_battery: false
            })
        ));
        assert_eq!(g.remaining(t).0, None);
        assert!(!g.tick(
            t,
            true,
            &Preferences {
                protect: false,
                ..p
            },
            source(2)
        ));
        assert!(matches!(g, Guard::Ready))
    }
    #[test]
    fn timeout_and_one_extension() {
        let mut g = Guard::Ready;
        let t = Instant::now();
        let p = Preferences::default();
        g.tick(t, true, &p, source(10));
        assert!(g.tick(t + Duration::from_secs(60), true, &p, source(10)));
        g.tick(t, true, &p, source(15));
        g.allow_extra(t).unwrap();
        assert!(g.allow_extra(t).is_err());
        assert!(!g.tick(t + Duration::from_secs(599), true, &p, source(15)));
        assert!(g.tick(t + Duration::from_secs(600), true, &p, source(15)));
    }
    #[test]
    fn old_preferences() {
        let prefs: Preferences = serde_json::from_str(
            r#"{"display":true,"theme":"light","language":"tr","presets":[10,20,60,180]}"#,
        )
        .unwrap();
        assert!(prefs.display && prefs.protect && !prefs.sync_transparency);
        assert_eq!((prefs.threshold, prefs.transparency), (20, 50))
    }
}
