//! QA hooks, compiled only with the `qa` feature: run a script in the page, then save a frame of
//! the WebView and quit. `PICKERHUB_EVAL='…' PICKERHUB_SHOT=out.png pickerhub`
#[cfg(all(feature = "qa", target_os = "linux"))]
pub fn schedule(app: tauri::AppHandle) {
    use tauri::Manager;
    use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};
    let shot = std::env::var("PICKERHUB_SHOT").ok();
    let script = std::env::var("PICKERHUB_EVAL").ok();
    if shot.is_none() && script.is_none() {
        return;
    }
    let wait = std::env::var("PICKERHUB_WAIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1200u64);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(2500));
        let window = app.get_webview_window("main").expect("main window");
        if let Some(js) = script {
            window.eval(&js).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
        let Some(path) = shot else { return };
        let handle = app.clone();
        window
            .with_webview(move |webview| {
                webview.inner().snapshot(
                    SnapshotRegion::Visible,
                    SnapshotOptions::INCLUDE_SELECTION_HIGHLIGHTING,
                    None::<&gio::Cancellable>,
                    move |result| {
                        let image = cairo::ImageSurface::try_from(result.expect("snapshot"))
                            .expect("image surface");
                        image
                            .write_to_png(&mut std::fs::File::create(&path).unwrap())
                            .unwrap();
                        handle.exit(0);
                    },
                );
            })
            .unwrap();
    });
}
#[cfg(not(all(feature = "qa", target_os = "linux")))]
pub fn schedule(_app: tauri::AppHandle) {}

/// QA builds tell the interface to load its test hooks (ui/src/qa.ts) before any page script runs.
/// Release builds never register it, so their interface neither loads nor exposes the hooks.
#[cfg(feature = "qa")]
pub fn plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("pickerhub-qa")
        .js_init_script(String::from("window.__PICKERHUB_QA__ = true;"))
        .build()
}

/// QA builds print what a scripted page measured and quit; other builds refuse.
#[tauri::command]
pub fn qa_report(app: tauri::AppHandle, text: String) -> Result<(), String> {
    if cfg!(feature = "qa") {
        println!("{text}");
        app.exit(0);
        Ok(())
    } else {
        let _ = app;
        Err("not a QA build".into())
    }
}

/// QA builds take what a system dialog would return from the environment, since a script cannot
/// work one: `PICKERHUB_CHOOSE` names a file or folder, `PICKERHUB_SAVES` a folder to save into.
#[cfg(feature = "qa")]
fn preset(name: &str) -> Option<std::path::PathBuf> {
    std::env::var_os(name).map(Into::into)
}
#[cfg(not(feature = "qa"))]
fn preset(_name: &str) -> Option<std::path::PathBuf> {
    None
}
/// The file named in the file `PICKERHUB_CHOOSE` points to, so that a test can change its mind.
pub fn chosen() -> Option<std::path::PathBuf> {
    let list = std::fs::read_to_string(preset("PICKERHUB_CHOOSE")?).ok()?;
    Some(list.trim().into())
}
pub fn saves() -> Option<std::path::PathBuf> {
    preset("PICKERHUB_SAVES")
}
/// Whether a QA test is running, which must not open the tester's browser.
pub fn testing() -> bool {
    preset("PICKERHUB_SAVES").is_some()
}
