# The phone companion

PickerHub on an Android phone: the desktop app's own pages and Rust color engine, laid out for a narrow screen
around a camera. It opens on the camera, because that is what a phone adds to the work.

## What it does

- **Camera.** The ring reads the color under it and names it. **White paper** sets the colors right under any lamp:
  point the ring at a lit sheet and press it. Each press of the button keeps a color, and what was kept becomes a
  palette. **Whole scene** sends the view to the Images page.
- **QR codes.** A palette in a QR code (**Palette tools → QR code for a phone** on the desktop) is offered as soon as
  the camera sees it, and saved in one press.
- **Photos and files.** Pictures come from the phone's own picker, and palettes, projects and backups from its files.
  What is exported opens the phone's share sheet.
- **The same pages** as the desktop: today's palette and the gallery, palettes, contrast, images, gradients,
  history, themes, moodboards and projects. Going back returns through the pages in the order they were opened.

What a phone can't have is left out: the eyedropper over other apps, the tray, global shortcuts and Font Finder.

**Privacy.** The app has no permission to use the network, so nothing can leave the phone unless you share it. It asks
for the camera when the camera page first opens, once; the page says how to allow it later. Camera pictures are read in
memory and never saved. The library stays in the app's own folder, and a phone and a computer exchange palettes by QR
code or by file: nothing is synchronized.

## Where it lives

| Part | Role |
| --- | --- |
| `mobile/src/lib.rs` | Starts the app and registers the shared commands |
| `mobile/src/phone.rs` | What only a phone does: picked files in, shared files out, the camera's permission, codes in camera frames |
| `mobile/gen/android/…/PhonePlugin.kt` | The Android side of it: share sheet, system bars, permission, settings page |
| `mobile/gen/android/app/src/main/AndroidManifest.xml` | The two permissions: camera and vibration |
| `crates/shell` | The library, its edits and the commands both apps use |
| `ui/mobile.html`, `ui/src/mobile/App.svelte` | The shell around the pages: header, bottom bar, going back |
| `ui/src/mobile/Camera.svelte`, `viewfinder.svelte.ts`, `camera.ts` | The camera page, its state, and its arithmetic with tests |
| `ui/src/mobile/bridge.ts` | Where a phone differs in what the pages ask for, so the pages need not know |

Four things differ from the desktop and are easy to break:

- **Bytes go to Rust as text.** Android's web view can't put bytes in a request, so `send` in `ui/src/lib/ipc.ts`
  sends them as base64 on the phone, and `crates/shell/src/body.rs` reads both. A command that takes a file must use
  these two. The tests in a desktop window send text as well, so they fail if one doesn't.
- **Files go through the app's cache.** A picked file is handed to Rust first (`phone_offer`), then the ordinary
  command reads it. A written file is offered to other apps from `files/out/`, the only folder they are ever let into.
- **Android's question about the camera hides the page** for as long as it is on screen. `camera.follow` must not take
  that for leaving the app: it would ask twice, and a second no is final.
- **Going back is the web view's history.** `App.svelte` keeps one entry before the first page, so that a sheet opened
  there closes too, and puts the app behind the others when that entry is reached.

## Build and test

In a desktop window, for everything but Android itself:

```bash
npm --prefix ui run build:mobile
```

```bash
cargo build -p pickerhub-mobile --features custom-protocol,qa
```

```bash
python3 tests/companion.py
```

It walks the app upright and on its side, in both languages. `python3 tests/companion.py a11y` audits it with axe-core
and needs a build of its own (see the file).

For a phone you need the Android SDK (platform 37), NDK 28.2, Java 17 and the Rust target:

```bash
rustup target add aarch64-linux-android
```

```bash
cd mobile && ANDROID_HOME=$HOME/Android/Sdk NDK_HOME=$HOME/Android/Sdk/ndk/28.2.13676358 ../ui/node_modules/.bin/tauri android build --debug --apk --target aarch64 --ci
```

The file is `mobile/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`. Copy it to a phone, or
install it over USB with `adb install -r`. Android 8 or later, with a web view of version 111 or later: older ones get
updated through the store like any other app.

A release build (`--apk` without `--debug`) is about 11 MB for one processor type, and a phone takes it only once it is
signed. The packages on the releases page are signed with the project's key ([release.md](release.md), "The phone
companion"); sign your own with a key of your own (`scripts/android_key.sh`, `scripts/sign_android.sh`). A phone never
updates from one key to another: remove the app first, after sharing a backup from its settings.

## What is checked by hand

On 25 December 2026 an Android 14 emulator (web view 113) answered these: the camera's permission given, refused and
refused for good; the live view upright and on its side; picking photos and files; sharing a palette and a PNG;
the keyboard, the back button, both themes, and the release build. Colors in a real camera, warmth, speed and
TalkBack need a phone in the hand: [beta-checklist.md](beta-checklist.md), "The phone".
