use std::path::PathBuf;

pub fn log_dir(name: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var("USERPROFILE")
        .map(|s| s + r"\logs")
        .unwrap_or_else(|_| r"C:\Users\Default\logs".to_string());

    #[cfg(target_os = "macos")]
    let base = r"/usr/local/var/logs";

    #[cfg(target_os = "linux")]
    let base = r"/var/logs";

    PathBuf::from(base).join(name)
}
