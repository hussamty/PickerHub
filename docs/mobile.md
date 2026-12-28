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
- **The same tools** as the desktop: today's palette and the gallery, palettes, contrast, images, gradients,
  history, themes, moodboards and projects. Going back closes what is open inside a page first, a project or a theme,
  and then returns through the pages in the order they were opened.
- **Updates.** **Settings → Check for updates** finds the project's latest release, fetches it with its progress shown
  and hands it to Android, which asks before it installs. The library stays.

What a phone can't have is left out: the eyedropper over other apps, the tray, global shortcuts and Font Finder.

**Privacy.** The app goes online only when you press **Check for updates**, to read the release's version and fetch
its package; nothing about you or your colors is sent. Nothing else leaves the phone unless you share it. It asks for
the camera when the camera page first opens, once; the page says how to allow it later. Camera pictures are read in
memory and never saved. The library stays in the app's own folder, and a phone and a computer exchange palettes by QR
code or by file: nothing is synchronized.

## How a page is laid out

The desktop's pages, in an order a thumb can work with. The rules, for anyone who adds to them:

- **What the page is about comes first**: the color, the palettes, the picture. Its settings stand below it, in at most
  two rows of controls, and what is rarely needed is behind **Options**.
- **One main action**, in yellow, in the dock above the bottom bar (`Dock.svelte`). It stays there however far the page
  is scrolled. At most two actions stand beside it, each under its name; an icon alone is only for closing and going back.
- **The bottom bar** has the four tools a phone is used for, and **More**, which lists every tool by what it is for,
  with the settings after them.
- **Menus, choices and sheets rise from the bottom**, and a finger pulls them down again.
- **One step in at a time.** A project, a theme or a palette of the gallery takes the page over. The title says where you
  are and leads back (`pageLevel`).
- **Words are never cut**: not in Arabic, whose marks reach above and below the line, not at 360 pixels, and not with
  larger text.

A narrow window on a computer gets the same pages (`app.compact`), with menus that open where they were pressed.

## Where it lives

| Part | Role |
| --- | --- |
| `mobile/src/lib.rs` | Starts the app and registers the shared commands |
| `mobile/src/phone.rs` | What only a phone does: picked files in, shared files out, the camera's permission, codes in camera frames |
| `mobile/src/update.rs` | What a newer version is, where its package is, and what to say when it can't be had |
| `mobile/gen/android/…/PhonePlugin.kt` | The Android side of it: share sheet, system bars, permission, settings page |
| `mobile/gen/android/…/UpdatePlugin.kt` | The only part that goes online: reads, fetches, checks the package and starts Android's installer |
| `mobile/gen/android/…/MainActivity.kt` | The window: the keyboard, going back, and the system's text size |
| `mobile/gen/android/app/src/main/AndroidManifest.xml` | The permissions: camera, vibration, and for updates the network and asking to install |
| `crates/shell` | The library, its edits and the commands both apps use |
| `ui/mobile.html`, `ui/src/mobile/App.svelte` | The shell around the pages: header, bottom bar, going back |
| `ui/src/components/Dock.svelte`, `PageTitle.svelte`, `BottomBar.svelte` | What every page of a narrow window is built from |
| `ui/src/components/UpdateCheck.svelte`, `ui/src/lib/updates.svelte.ts` | The update button and its state, the same in both apps |
| `ui/src/mobile/Camera.svelte`, `viewfinder.svelte.ts`, `camera.ts` | The camera page, its state, and its arithmetic with tests |
| `ui/src/mobile/bridge.ts` | Where a phone differs in what the pages ask for, so the pages need not know |

Eight things differ from the desktop and are easy to break:

- **Bytes go to Rust as text.** Android's web view can't put bytes in a request, so `send` in `ui/src/lib/ipc.ts`
  sends them as base64 on the phone, and `crates/shell/src/body.rs` reads both. A command that takes a file must use
  these two. The tests in a desktop window send text as well, so they fail if one doesn't.
- **Files go through the app's cache.** A picked file is handed to Rust first (`phone_offer`), then the ordinary
  command reads it. A written file is offered to other apps from `files/out/`, the only folder they are ever let into.
- **Android's question about the camera hides the page** for as long as it is on screen. `camera.follow` must not take
  that for leaving the app: it would ask twice, and a second no is final.
- **Going back is the web view's history.** `App.svelte` keeps one entry before the first page, so that a sheet opened
  there closes too, and puts the app behind the others when that entry is reached. Android skips an entry made without a
  touch, so going back is tried with real ones (`adb shell input tap`), not with clicks from a script. Where the web view
  has nothing to go back to, `MainActivity.onBackPressed` puts the app behind the others as well: Android 11 and older
  would end it.
- **Android can put a new activity in place of the old one while the app runs**, after a change of the system's display
  size for example. It opens a page of its own. The plugins must follow the activity on screen (`onResume`), or the page
  ends up under the system bars and going back closes the app; and the old page must go with its activity (`onDestroy`),
  or it runs on out of sight. `configChanges` in the manifest keeps most changes from doing that. `density` must stay out
  of it: the page would keep the width it had before.
- **A phone's web view can be years older than the desktop's**, and it is another engine than the one the tests use on
  Linux. Web view 113 doesn't stretch what is in a button and draws no color mixed from `currentcolor` in an empty field;
  the base layer of `app.css` sets both. A menu longer than the screen squeezed its title to nothing until the title was
  kept from shrinking (`Menu.svelte`). None of it showed on a computer: `tests/phone_walk.py` looks on the phone itself.
- **A finger has no pointing.** What a mouse is shown on a card it points at must not stand on every card of a phone, where
  it is in the way and easily touched. It goes into the item's menu, or into a step of its own as in a project
  (**Options → Take things out**). A button on a picture takes 44 pixels and shows 34 (`.over` in `app.css`).
- **An update is found by its name.** `mobile/src/update.rs` makes the address of the package from the version alone:
  `PickerHub_<version>_android-arm64.apk`. A release without that exact file has no update for phones.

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

It uses the app as a person would, then walks every page and every sheet and looks for what is cut off, too wide or too
small for a finger: in Arabic and English at 360 × 640, on its side, and with larger text. Name a part to run it alone:
`flow`, `ar`, `en`, `side` or `large`. `python3 tests/companion.py a11y` audits it with axe-core and needs a build of its
own (see the file).

The update button reads a folder instead of the network when `PICKERHUB_RELEASE` names one with a `latest.json` and the
package. Only test builds (`qa`) know that variable.

For a phone you need the Android SDK (platform 37), NDK 28.2, Java 17 and the Rust target:

```bash
rustup target add aarch64-linux-android
```

```bash
cd mobile && ANDROID_HOME=$HOME/Android/Sdk NDK_HOME=$HOME/Android/Sdk/ndk/28.2.13676358 ../ui/node_modules/.bin/tauri android build --debug --apk --target aarch64 --ci
```

The file is `mobile/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`. Copy it to a phone, or
install it over USB with `adb install -r`. Built with `--features qa` as well (and `--target x86_64` for an emulator on a
computer), it lets the same walk of every page and sheet run inside the phone's own web view:

```bash
python3 tests/phone_walk.py
```

The walk adds palettes, themes and a project to the library it finds, so use an emulator or a device with nothing of
yours in it. GitHub doesn't run it: try it before a release.

The app needs Android 8 or later, with a web view of version 111 or later: older ones get updated through the store
like any other app.

A release build (`--apk` without `--debug`) is about 11 MB for one processor type, and a phone takes it only once it is
signed. The packages on the releases page are signed with the project's key ([release.md](release.md), "The phone
companion"); sign your own with a key of your own (`scripts/android_key.sh`, `scripts/sign_android.sh`). A phone never
updates from one key to another: remove the app first, after sharing a backup from its settings.

## What is checked by hand

On 25 December 2026 an Android 14 emulator (web view 113) answered these: the camera's permission given, refused and
refused for good; the live view upright and on its side; picking photos and files; sharing a palette and a PNG;
the keyboard, the back button, both themes, and the release build. On 26 December it also answered: an older build, debug
and release, found the published 2.1.0-beta.1, fetched it, was allowed to install it, was turned down once and tried again,
and opened as the new version with its library; no network; the system's text size, display size and theme changed
while the app was open, and while the camera was live; and going back with real touches, from a menu, a sheet and a page
and out of the app, which then opened again where it had been. On 27 December `tests/phone_walk.py` found nothing cut
off, too wide or too small on any page or sheet: in both languages at 360 × 640, and in Arabic at 412 × 915 and 915 × 412.
Colors in a real camera, warmth, speed and TalkBack need a phone in the hand: [beta-checklist.md](beta-checklist.md),
"The phone".
