# GridCraft for Android

An Android wrapper for [GridCraft](https://github.com/fpqayoom/gridcraft), following its `main`
branch. The app hosts the upstream egui UI in an Android `NativeActivity` and uses Android's
Storage Access Framework (SAF) for opening, inserting pictures, and saving files.

## Build

Requirements: Rust, the Android NDK, Android SDK platform 35, Java 17+, and
[`cargo-ndk`](https://github.com/bbqsrc/cargo-ndk).

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release
gradle -p android assembleDebug
```

The APK is written to `android/app/build/outputs/apk/debug/app-debug.apk`. The GitHub Actions
workflow builds and uploads the same debug APK for pushes, pull requests, and manual runs.

## Platform notes

The SAF bridge opens workbook and picture bytes through the upstream UI's asynchronous host
services. Save/export uses Android's `ACTION_CREATE_DOCUMENT`; PDF export is available there too.
Plain-text Paste and the From Clipboard data import can read the Android system clipboard. Paste
Special still requires GridCraft's internal cell clipboard. Desktop printer discovery and native
spooler submission are not provided on Android.

The UI library does not call `rfd` directly: the desktop host supplies synchronous `rfd` callbacks.
The wrapper instead uses the UI's asynchronous open and download services, which fit Android's
activity-result-based document picker.
