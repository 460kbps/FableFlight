//! The Android entry point: NativeActivity loads `libfablegame.so` and calls
//! `android_main` on its own thread. Everything else is the desktop game.
//!
//! The only Android-specific setup is where files go (Android has no `$HOME`
//! or XDG directories), the window flags, and the event loop, which must be
//! given the activity (winit cannot find one on its own).

use std::path::{Path, PathBuf};
use winit::platform::android::activity::{AndroidApp, WindowManagerFlags};

/// Called by android-activity's NativeActivity glue.
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    init(&app);
    // A panic still has to leave a log behind, then let the process die
    // instead of unwinding through the Java/native boundary.
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::android_run(app)));
    match run {
        Ok(Ok(())) => {}
        Ok(Err(e)) => log::error!("fableflight stopped: {e:#}"),
        Err(_) => log::error!("fableflight panicked; see crash.log"),
    }
}

fn init(app: &AndroidApp) {
    // Full screen (no status bar), and the screen stays awake while flying.
    // These flags must be set before the window itself is created.
    app.set_window_flags(
        WindowManagerFlags::FULLSCREEN | WindowManagerFlags::KEEP_SCREEN_ON,
        WindowManagerFlags::FORCE_NOT_FULLSCREEN,
    );

    let internal = app.internal_data_path().unwrap_or_else(|| PathBuf::from("/data/local/tmp/fableflight"));
    // The external files folder is visible to file managers and to `adb pull`,
    // which makes game.log, crash.log and the caches easy to get at.
    let external = app.external_data_path().filter(|p| !p.as_os_str().is_empty());
    let config = internal.join("config");
    let cache = external.as_ref().map(|p| p.join("cache")).unwrap_or_else(|| internal.join("cache"));
    let data = external.as_ref().map(|p| p.join("data")).unwrap_or_else(|| internal.join("data"));
    for d in [&internal, &config, &cache, &data] {
        if let Err(e) = std::fs::create_dir_all(d) {
            eprintln!("creating {}: {e}", d.display());
        }
    }
    // Relative writes (screenshots, flight saves) land in the app's own folder.
    let _ = std::env::set_current_dir(&internal);
    // SAFETY: this runs on android_main's thread before the game starts any
    // thread of its own; nothing is reading the environment concurrently.
    unsafe {
        set_var("FABLE_CONFIG_DIR", &config);
        set_var("FABLE_CACHE_DIR", &cache);
        set_var("FABLE_DATA_DIR", &data);
        set_var("FABLE_HOME_DIR", &internal);
        set_var("HOME", &internal);
        set_var("TMPDIR", &cache);
        set_var("RUST_BACKTRACE", Path::new("1"));
        // Very Low is 1x MSAA; asking for it before the device is picked keeps
        // the first frame (and the shader count) light.
        if std::env::var_os("FABLE_MSAA").is_none() {
            set_var("FABLE_MSAA", Path::new("1"));
        }
    }
}

unsafe fn set_var(k: &str, v: &Path) {
    unsafe { std::env::set_var(k, v) };
}
