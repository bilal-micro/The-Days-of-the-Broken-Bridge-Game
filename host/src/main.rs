use std::path::PathBuf;
use std::process::ExitCode;

use days_of_the_broken_bridge_core::{DaysOfTheBrokenBridge, set_host_clock};

fn desktop_wall_clock() -> Option<(i64, Option<i32>)> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    i64::try_from(secs).ok().map(|s| (s, None))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        set_host_clock(Some(desktop_wall_clock));
        let root = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from))
            .filter(|dir| dir.join("mindpalace.toml").is_file())
            .unwrap_or_else(|| PathBuf::from("."));
        let default_args = vec![
            "preview".to_owned(),
            "--path".to_owned(),
            root.to_string_lossy().into_owned(),
        ];
        return mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>(&default_args);
    }
    if args.first().map(|s| s.as_str()) == Some("preview") {
        set_host_clock(Some(desktop_wall_clock));
    } else {
        set_host_clock(None);
    }
    mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>(&args)
}
