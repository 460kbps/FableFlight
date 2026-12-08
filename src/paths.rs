//! Where the game keeps its settings, cache and data.
//!
//! Desktop platforms get the usual `dirs` locations. Android has no such
//! locations: `dirs` returns `None` there, so the Android entry point
//! (`android.rs`) points these at the app's private folders with `FABLE_*_DIR`,
//! set before any thread starts.

use std::path::PathBuf;

fn from_env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

pub fn config_dir() -> Option<PathBuf> {
    from_env("FABLE_CONFIG_DIR").or_else(dirs::config_dir)
}

pub fn cache_dir() -> Option<PathBuf> {
    from_env("FABLE_CACHE_DIR").or_else(dirs::cache_dir)
}

pub fn data_dir() -> Option<PathBuf> {
    from_env("FABLE_DATA_DIR").or_else(dirs::data_dir)
}

pub fn home_dir() -> Option<PathBuf> {
    from_env("FABLE_HOME_DIR").or_else(dirs::home_dir)
}
