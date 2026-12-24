//! What only a phone does: the camera's frames read for palettes in QR codes, files handed in by the web view's
//! own picker, files handed out through Android's share sheet, and the camera's permission (`PhonePlugin.kt`).
use pickerhub_images::qr;
use pickerhub_shell::body::{bytes, header};
use pickerhub_shell::files::{Phone, unopened, unsaved};
use pickerhub_shell::state::AppError;
use serde_json::{Value, json};
use tauri::ipc::Request;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime, State};

/// The Android side of this app: sharing, and the edges the system bars take from the window.
#[cfg(target_os = "android")]
struct Android<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("phone")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            _app.manage(Android(_api.register_android_plugin(
                "org.pickerhub.companion",
                "PhonePlugin",
            )?));
            Ok(())
        })
        .build()
}

fn invalid() -> AppError {
    AppError::new("invalid", "طلب غير صالح.")
}

/// Keeps a file the user picked for the command that reads it next (`files::ask_which`).
#[tauri::command]
pub fn phone_offer(phone: State<'_, Phone>, request: Request<'_>) -> Result<(), AppError> {
    let name = header(&request, "x-name").ok_or_else(invalid)?;
    phone.offer(&name, &bytes(&request)?).map_err(unopened)
}

/// Hands a file that was just written to an app the user picks.
#[tauri::command]
pub async fn phone_share(app: AppHandle, name: String) -> Result<(), AppError> {
    let path = app.state::<Phone>().out(&name).map_err(unsaved)?;
    if !path.is_file() {
        return Err(invalid());
    }
    #[cfg(target_os = "android")]
    app.state::<Android<tauri::Wry>>()
        .0
        .run_mobile_plugin::<()>("share", json!({"path": path}))
        .map_err(unsaved)?;
    Ok(())
}

/// How much of each edge the system bars cover, in CSS pixels, and whether the keyboard is open. The icons on
/// the bars turn dark or light to match the theme on show.
#[tauri::command]
pub async fn phone_edges(app: AppHandle, light: bool) -> Result<Value, AppError> {
    #[cfg(target_os = "android")]
    return app
        .state::<Android<tauri::Wry>>()
        .0
        .run_mobile_plugin("edges", json!({"light": light}))
        .map_err(|_| invalid());
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, light);
        Ok(json!({"top": 0, "right": 0, "bottom": 0, "left": 0, "typing": false}))
    }
}

/// Whether this app may use the camera, and whether Android would still show its question if it may not.
#[tauri::command]
pub async fn phone_camera(app: AppHandle) -> Result<Value, AppError> {
    #[cfg(target_os = "android")]
    return app
        .state::<Android<tauri::Wry>>()
        .0
        .run_mobile_plugin("camera", ())
        .map_err(|_| invalid());
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(json!({"allowed": true, "ask": true}))
    }
}

/// Puts the app behind the others, as going back from its first page does. It stays as it was.
#[tauri::command]
pub async fn phone_leave(app: AppHandle) -> Result<(), AppError> {
    #[cfg(target_os = "android")]
    app.state::<Android<tauri::Wry>>()
        .0
        .run_mobile_plugin::<()>("leave", ())
        .map_err(|_| invalid())?;
    #[cfg(not(target_os = "android"))]
    let _ = app;
    Ok(())
}

/// Opens this app's page in the phone's settings, where a permission refused for good can be given.
#[tauri::command]
pub async fn phone_settings(app: AppHandle) -> Result<(), AppError> {
    #[cfg(target_os = "android")]
    app.state::<Android<tauri::Wry>>()
        .0
        .run_mobile_plugin::<()>("settings", ())
        .map_err(|_| invalid())?;
    #[cfg(not(target_os = "android"))]
    let _ = app;
    Ok(())
}

/// The palette in a QR code the camera sees, if there is one. The bytes are the frame in grey, one to a pixel;
/// its width rides in a header beside them.
#[tauri::command]
pub async fn camera_code(request: Request<'_>) -> Result<Option<Value>, AppError> {
    let grey = bytes(&request)?;
    let width: usize = header(&request, "x-width")
        .and_then(|w| w.parse().ok())
        .filter(|w| *w > 0 && grey.len() % w == 0 && grey.len() <= 4 << 20)
        .ok_or_else(invalid)?;
    let found = qr::read_grey(width, grey.len() / width, &grey);
    Ok(found
        .iter()
        .find_map(|text| qr::palette_in(text))
        .map(|(name, colors)| json!({"name": name, "colors": colors})))
}
