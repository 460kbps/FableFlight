//! The Android entry point: NativeActivity loads `libfablegame.so` and calls
//! `android_main` on its own thread. Everything else is the desktop game.
//!
//! The only Android-specific setup is where files go (Android has no `$HOME`
//! or XDG directories), the window flags, and the event loop, which must be
//! given the activity (winit cannot find one on its own).

use std::path::{Path, PathBuf};
use winit::platform::android::activity::{AndroidApp, WindowManagerFlags};

/// The activity, for posting startup/error toasts to the Java main thread.
static APP: std::sync::Mutex<Option<AndroidApp>> = std::sync::Mutex::new(None);

/// The startup progress dialog, while it is showing.
static DIALOG: std::sync::Mutex<Option<jni::objects::GlobalRef>> = std::sync::Mutex::new(None);
/// The last determinate value written to it, so a background download cannot
/// make the bar jump backwards.
static DIALOG_PERCENT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Run a JNI call on the Java main thread, where the Toast/ProgressDialog
/// handlers have the Looper and window token they need.
fn on_java_main<F>(f: F)
where
    F: FnOnce(&mut jni::JNIEnv, &AndroidApp) -> jni::errors::Result<()> + Send + 'static,
{
    let Some(app) = APP.lock().ok().and_then(|g| g.as_ref().cloned()) else { return };
    let callback_app = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let Ok(vm) = (unsafe { jni::JavaVM::from_raw(callback_app.vm_as_ptr().cast()) }) else { return };
            // Already attached on the Java main thread; this returns the existing attachment.
            let Ok(mut env) = vm.attach_current_thread() else { return };
            if let Err(e) = f(&mut *env, &callback_app) {
                eprintln!("android: {e}");
            }
        }));
    }));
}

/// Called by android-activity's NativeActivity glue.
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    if let Ok(mut slot) = APP.lock() {
        *slot = Some(app.clone());
    }
    toast("FableFlight: starting");
    init(&app);
    toast("FableFlight: loading (first start can take a minute)");
    // A panic still has to leave a log behind, then let the process die
    // instead of unwinding through the Java/native boundary.
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::android_run(app)));
    match run {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            log::error!("fableflight stopped: {e:#}");
            let short: String = format!("FableFlight stopped: {e:#}").chars().take(220).collect();
            toast(&short);
            progress_error(&short);
            std::thread::sleep(std::time::Duration::from_secs(8));
        }
        Err(panic) => {
            let msg = panic.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| panic.downcast_ref::<String>().cloned()).unwrap_or_else(|| "unknown panic".into());
            log::error!("fableflight panicked: {msg}; see crash.log");
            let short: String = format!("FableFlight crashed: {msg}").chars().take(220).collect();
            toast(&short);
            progress_error(&short);
            std::thread::sleep(std::time::Duration::from_secs(8));
        }
    }
}

/// A short Android toast, for startup progress and for errors that would
/// otherwise leave only a black screen (game.log is in the app's external
/// files folder, which is not always easy to reach on Android 11+).
#[cfg(target_os = "android")]
pub fn toast(text: &str) {
    // A JNI call must never take the process down while reporting a failure.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| toast_inner(text)));
}

#[cfg(target_os = "android")]
fn toast_inner(text: &str) {
    use jni::objects::{JObject, JValue};
    let msg = text.to_string();
    on_java_main(move |env, app| {
        let class = env.find_class("android/widget/Toast")?;
        let text = env.new_string(msg.as_str())?;
        let text_obj: &JObject = &text;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let t = env
            .call_static_method(
                class,
                "makeText",
                "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;",
                &[JValue::Object(&activity), JValue::Object(text_obj), JValue::Int(1)],
            )?
            .l()?;
        env.call_method(t, "show", "()V", &[])?;
        Ok(())
    });
}

/// Show the startup progress dialog, or update its message if it is already up.
#[cfg(target_os = "android")]
pub fn progress_show(message: &str) {
    use jni::objects::{JObject, JValue};
    let msg = message.to_string();
    on_java_main(move |env, app| {
        if let Ok(guard) = DIALOG.lock() {
            if let Some(dialog) = guard.as_ref() {
                let text = env.new_string(msg.as_str())?;
                let text_obj: &JObject = &text;
                env.call_method(dialog, "setMessage", "(Ljava/lang/CharSequence;)V", &[JValue::Object(text_obj)])?;
                return Ok(());
            }
        }
        let class = env.find_class("android/app/ProgressDialog")?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let dialog = env.new_object(class, "(Landroid/content/Context;)V", &[JValue::Object(&activity)])?;
        let text = env.new_string(msg.as_str())?;
        let text_obj: &JObject = &text;
        env.call_method(&dialog, "setMessage", "(Ljava/lang/CharSequence;)V", &[JValue::Object(text_obj)])?;
        // STYLE_HORIZONTAL; the bar starts indeterminate while the pipelines compile.
        env.call_method(&dialog, "setProgressStyle", "(I)V", &[JValue::Int(1)])?;
        env.call_method(&dialog, "setMax", "(I)V", &[JValue::Int(100)])?;
        env.call_method(&dialog, "setProgress", "(I)V", &[JValue::Int(0)])?;
        env.call_method(&dialog, "setIndeterminate", "(Z)V", &[JValue::Bool(1)])?;
        env.call_method(&dialog, "setCancelable", "(Z)V", &[JValue::Bool(0)])?;
        env.call_method(&dialog, "show", "()V", &[])?;
        DIALOG_PERCENT.store(0, std::sync::atomic::Ordering::Relaxed);
        let global = env.new_global_ref(&dialog)?;
        if let Ok(mut slot) = DIALOG.lock() {
            *slot = Some(global);
        }
        Ok(())
    });
}

/// Change the dialog's message, and optionally its determinate value (0-100).
#[cfg(target_os = "android")]
pub fn progress_update(message: &str, percent: Option<u32>) {
    use jni::objects::{JObject, JValue};
    let msg = message.to_string();
    on_java_main(move |env, _app| {
        let Ok(guard) = DIALOG.lock() else { return Ok(()) };
        let Some(dialog) = guard.as_ref() else { return Ok(()) };
        let text = env.new_string(msg.as_str())?;
        let text_obj: &JObject = &text;
        env.call_method(dialog, "setMessage", "(Ljava/lang/CharSequence;)V", &[JValue::Object(text_obj)])?;
        match percent {
            Some(p) => {
                let p = p.min(100);
                let prev = DIALOG_PERCENT.load(std::sync::atomic::Ordering::Relaxed);
                if p > prev {
                    DIALOG_PERCENT.store(p, std::sync::atomic::Ordering::Relaxed);
                    env.call_method(dialog, "setIndeterminate", "(Z)V", &[JValue::Bool(0)])?;
                    env.call_method(dialog, "setProgress", "(I)V", &[JValue::Int(p as i32)])?;
                }
            }
            None => {
                env.call_method(dialog, "setIndeterminate", "(Z)V", &[JValue::Bool(1)])?;
            }
        }
        Ok(())
    });
}

/// Report the background ground-texture downloads (60-75% of the start).
#[cfg(target_os = "android")]
pub fn progress_download(done: usize, total: usize) {
    let pct = 60 + (done as u32) * 15 / (total.max(1) as u32);
    progress_update(&format!("Downloading ground textures {done}/{total}"), Some(pct));
}

/// The first frame is up: get the dialog out of the way.
#[cfg(target_os = "android")]
pub fn progress_done() {
    on_java_main(move |env, _app| {
        let dialog = DIALOG.lock().ok().and_then(|mut g| g.take());
        if let Some(dialog) = dialog {
            env.call_method(&dialog, "dismiss", "()V", &[])?;
        }
        Ok(())
    });
}

/// Show a startup failure in the dialog instead of leaving a black screen.
#[cfg(target_os = "android")]
pub fn progress_error(message: &str) {
    use jni::objects::{JObject, JValue};
    let msg = message.to_string();
    on_java_main(move |env, _app| {
        let Ok(guard) = DIALOG.lock() else { return Ok(()) };
        let Some(dialog) = guard.as_ref() else { return Ok(()) };
        let text = env.new_string(msg.as_str())?;
        let text_obj: &JObject = &text;
        env.call_method(dialog, "setIndeterminate", "(Z)V", &[JValue::Bool(0)])?;
        env.call_method(dialog, "setProgress", "(I)V", &[JValue::Int(0)])?;
        env.call_method(dialog, "setMessage", "(Ljava/lang/CharSequence;)V", &[JValue::Object(text_obj)])?;
        Ok(())
    });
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
