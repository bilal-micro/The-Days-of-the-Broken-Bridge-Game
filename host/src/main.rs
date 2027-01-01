use std::path::PathBuf;
use std::process::ExitCode;

use days_of_the_broken_bridge_core::{DaysOfTheBrokenBridge, set_host_clock};

#[cfg(unix)]
fn local_tz_offset_min(unix_secs: i64) -> Option<i32> {
    let t = libc::time_t::try_from(unix_secs).ok()?;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: `t` points to a valid `time_t` and `tm` is writable for `localtime_r`.
    let ptr = unsafe { libc::localtime_r(&t, tm.as_mut_ptr()) };
    if ptr.is_null() {
        return None;
    }
    // SAFETY: `localtime_r` returned non-null, so `tm` is initialized.
    let tm = unsafe { tm.assume_init() };
    let mins = i32::try_from(tm.tm_gmtoff / 60).ok()?;
    (-720..=840).contains(&mins).then_some(mins)
}

#[cfg(windows)]
fn local_tz_offset_min(_unix_secs: i64) -> Option<i32> {
    #[repr(C)]
    struct TimeZoneInformation {
        bias: i32,
        standard_name: [u16; 32],
        standard_date: [u16; 8],
        standard_bias: i32,
        daylight_name: [u16; 32],
        daylight_date: [u16; 8],
        daylight_bias: i32,
    }
    unsafe extern "system" {
        fn GetTimeZoneInformation(lp_time_zone_information: *mut TimeZoneInformation) -> u32;
    }
    const TIME_ZONE_ID_STANDARD: u32 = 1;
    const TIME_ZONE_ID_DAYLIGHT: u32 = 2;
    let mut tzi = std::mem::MaybeUninit::<TimeZoneInformation>::zeroed();
    // SAFETY: `tzi` matches Windows API `TIME_ZONE_INFORMATION` layout (172 bytes).
    let state = unsafe { GetTimeZoneInformation(tzi.as_mut_ptr()) };
    if state == u32::MAX {
        return None;
    }
    // SAFETY: `GetTimeZoneInformation` succeeded (`state != TIME_ZONE_ID_INVALID`).
    let tzi = unsafe { tzi.assume_init() };
    let extra_bias = match state {
        TIME_ZONE_ID_STANDARD => tzi.standard_bias,
        TIME_ZONE_ID_DAYLIGHT => tzi.daylight_bias,
        _ => 0,
    };
    let mins = -(tzi.bias.saturating_add(extra_bias));
    (-720..=840).contains(&mins).then_some(mins)
}

#[cfg(not(any(unix, windows)))]
fn local_tz_offset_min(_unix_secs: i64) -> Option<i32> {
    None
}

fn desktop_wall_clock() -> Option<(i64, Option<i32>)> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let unix_secs = i64::try_from(secs).ok()?;
    Some((unix_secs, local_tz_offset_min(unix_secs)))
}

fn inject_desktop_scene(args: &mut Vec<String>) {
    if args
        .iter()
        .any(|arg| arg == "--scene" || arg == "--phone-frame")
    {
        return;
    }
    let root = args
        .iter()
        .position(|arg| arg == "--path")
        .and_then(|idx| args.get(idx + 1))
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(PathBuf::from))
                .filter(|dir| dir.join("mindpalace.toml").is_file())
        })
        .unwrap_or_else(|| PathBuf::from("."));
    let candidate = root.join("main_desktop.scene.json");
    if candidate.is_file() {
        args.push("--scene".to_owned());
        args.push(candidate.to_string_lossy().into_owned());
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        set_host_clock(Some(desktop_wall_clock));
        let root = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from))
            .filter(|dir| dir.join("mindpalace.toml").is_file())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut default_args = vec![
            "preview".to_owned(),
            "--path".to_owned(),
            root.to_string_lossy().into_owned(),
        ];
        inject_desktop_scene(&mut default_args);
        return mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>(&default_args);
    }
    if args.first().map(|s| s.as_str()) == Some("preview") {
        set_host_clock(Some(desktop_wall_clock));
        inject_desktop_scene(&mut args);
    } else {
        set_host_clock(None);
    }
    mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>(&args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_wall_clock_reports_unix_seconds_and_host_tz_offset() {
        let (secs, offset_min) = desktop_wall_clock().expect("desktop wall clock available");
        assert!(secs > 1_700_000_000, "unexpected unix seconds: {secs}");
        let off = offset_min.expect("host local timezone offset available");
        assert!(
            (-720..=840).contains(&off),
            "timezone offset out of range: {off}"
        );
        let sample_off = local_tz_offset_min(1_798_672_500).expect("offset for fixed timestamp");
        assert!((-720..=840).contains(&sample_off));
    }
}
