use std::path::PathBuf;
use std::process::ExitCode;

use days_of_the_broken_bridge_core::DaysOfTheBrokenBridge;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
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
    mp_runner::host::run_with_args::<DaysOfTheBrokenBridge>(&args)
}
