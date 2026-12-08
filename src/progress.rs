//! Start-up progress for the launcher (src/bin/fableflight-launcher.rs). With
//! `FABLE_PROGRESS` set, each stage of the start is printed on stdout as a
//! line `@fable-progress <stage>`; the launcher times them against the last
//! start to draw its progress bar. Without it nothing is printed.
//!
//! The stages, in order: `boot` (main), `window`, `gpu` (adapter and device),
//! `shaders` (the pipelines start compiling, most of a cold start), four
//! `shaders-part` (each batch done), `shaders-done`, `aircraft` (the first
//! aircraft built), `world` (the game set up) and `ready` (the first frame).
use std::io::Write;
use std::sync::OnceLock;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("FABLE_PROGRESS").is_some())
}

/// Reports a stage of the start (a no-op unless the launcher asked).
pub fn step(stage: &str) {
    // On Android there is no launcher window, so the same stages drive a native
    // progress dialog until the game has a first frame.
    #[cfg(target_os = "android")]
    match stage {
        "window" => crate::android::progress_show("Preparing FableFlight…"),
        "gpu" => {
            crate::android::progress_show("Starting graphics…");
            crate::android::progress_update("Starting graphics…", Some(10));
        }
        "shaders" => {
            crate::android::toast("FableFlight: compiling shaders (first start is slow)");
            crate::android::progress_update("Compiling shaders — first start can take a minute…", None);
        }
        "shaders-part" => {
            static PARTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = PARTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            crate::android::progress_update("Compiling shaders…", Some(15 + n * 10));
        }
        "shaders-done" => crate::android::progress_update("Shaders ready; loading aircraft and scenery…", Some(60)),
        "aircraft" => crate::android::progress_update("Building aircraft…", Some(80)),
        "world" => crate::android::progress_update("Loading world…", Some(85)),
        "ready" => crate::android::progress_done(),
        _ => {}
    }
    if on() {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "@fable-progress {stage}");
        let _ = out.flush();
    }
}

/// Reports a background download on the same dialog (60-75% of the start).
pub fn download(_done: usize, _total: usize) {
    #[cfg(target_os = "android")]
    crate::android::progress_download(_done, _total);
}
