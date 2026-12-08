# FableFlight on Android

This is the Android build of the desktop game: the same Rust/wgpu code, with a
NativeActivity shell, touch flight controls, Android file locations and low-power
defaults. It is an arm64-only sideload build, not a Play Store release.

## Build

You need a PC (or a CI runner) with:

- Rust stable with `rustup target add aarch64-linux-android`
- `cargo install cargo-ndk`
- Android SDK platform 34 and build-tools 34 (aapt2, zipalign, apksigner)
- Android NDK r27 or newer
- JDK 17 (`keytool` comes with it)

Then:

```sh
export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.2.12479018
./android/build-apk.sh
```

The APK is `android/build/FableFlight.apk`; install it with
`adb install -r android/build/FableFlight.apk`. The script signs with a debug key
it generates in `android/build/debug.keystore`; that is fine for sideloading.

The first build links the game's ~170 MB of assets into `libfablegame.so`, so it
is slow and the APK is large. Later builds reuse Cargo's cache.

## Touch controls

- **Left thumb stick**: pitch and roll.
- **Right side drag**: look around (and aim at cockpit controls).
- **THR slider**: throttle, absolute.
- **GEAR / FLAP+ / FLAP- / VIEW / AP / MENU**: gear, flaps, camera, autopilot,
  the in-flight menu.
- **BRAKE / BOOST**: held.
- **RUD< / RUD>**: rudder, held.
- **II** (top right): pause.
- A tap on a cockpit knob or switch works when in the cockpit view; menus are
  ordinary egui and take touch directly.

The globe on the start screen can be dragged with a finger, and a tap picks an
airport.

## Android specifics

- Config is in `files/config` in the app's private storage; cache and data are
  in `Android/data/org.fableflight.mobile/files/`, including `game.log` and
  `crash.log` (visible to file managers and `adb pull`).
- First start uses the **Very Low** preset, 30 fps, dynamic quality, no TAA and
  1x MSAA. Every setting can be changed in the in-game menu afterwards.
- Multiplayer, live traffic, ATC voices and Discord are off by default; they
  remain available in Settings (ATC voices download a large runtime).
- The app asks for landscape and keeps the screen awake; the status bar is
  hidden. VR and the desktop launcher are not built on Android.
- The game needs a Vulkan 1.1 (or GLES 3.0) GPU. Very old or very low-end
  phones may be too slow even at Very Low; the dynamic quality setting will
  lower the resolution further before giving up.
- A 170 MB APK decompresses to a ~200 MB native library on install; allow room
  for it and for downloaded scenery.
