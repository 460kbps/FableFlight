# FableFlight for Android (port)

This branch ports FableFlight to 64-bit Android phones. The desktop game is
unchanged: it now lives in `src/lib.rs` (so Android can build it as a cdylib),
`src/main.rs` is a thin desktop entry point, and the Android-specific pieces are
in `src/android.rs`, `src/touch.rs` and `src/paths.rs`.

## What is added

- **NativeActivity shell, no Java**: `android/AndroidManifest.xml` starts
  `android.app.NativeActivity`, which loads `libfablegame.so` and calls
  `android_main()`.
- **Touch flight controls**: a left thumb stick (pitch/roll), a throttle lever,
  rudder, brakes, gear, flaps, camera, autopilot, the flight panel and pause.
  Menus are egui and take touch directly; the start-screen globe can be dragged
  and tapped; a tap on a cockpit control clicks it.
- **Android storage**: settings go to the app's private `files/config`; cache
  and data (including `game.log` and `crash.log`) go to the shared
  `Android/data/org.fableflight.mobile/files` folder. No storage permission is
  needed.
- **Low-power defaults**: Very Low graphics preset, 0.5x render scale, 30 fps
  cap, dynamic quality, no TAA, 1x MSAA. Multiplayer, live traffic, ATC voices
  and Discord are off on first start. All of it is still in Settings.
- **Lifecycle**: the game saves settings and releases the surface when Android
  pauses the activity, then builds a fresh window/surface on resume.
- **CI**: `.github/workflows/android.yml` builds an arm64 APK and uploads it as
  a workflow artifact.

## Build

See [`android/README.md`](android/README.md). In short, on a PC with Rust,
cargo-ndk, Android SDK 34, build-tools 34, NDK r27 and JDK 17:

```sh
export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018
./android/build-apk.sh
adb install -r android/build/FableFlight.apk
```

The APK is arm64-only and large: the game embeds ~170 MB of assets in
`libfablegame.so`. Expect ~200 MB installed. Use `adb logcat` and the app's
`game.log`/`crash.log` when debugging.

## Known limits of this first port

- Needs a Vulkan 1.1 (or GLES 3.0) GPU with at least 8 storage buffers, 4
  storage textures and 27 samplers per shader stage, like the desktop game.
  Modern Adreno/Mali phones meet this; very old ones do not.
- Very Low is still a full flight simulator: slower phones will use the dynamic
  quality setting and may still drop frames. The game is CPU- and GPU-heavy.
- OpenXR VR, the desktop launcher, Discord's IPC and the AMD FSR runtimes are
  not available on Android (VR and launcher are not built; FSR uses its stub).
- ATC voice input needs the microphone permission, which this shell does not
  request; voice output can still be downloaded in Settings (large).
- The app restarts to the menu when Android kills it in the background; flight
  state is not yet persisted across a process death.
- The APK is debug-signed by the build script (sideload only). A Play Store
  release would need an AAB, an app icon, target-SDK review and a real key.
