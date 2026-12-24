//! Font Finder's commands. The interface names pictures, faces and jobs by opaque ids; the
//! pictures, the font files and every decision about a license stay on this side.
pub mod engine;
pub mod host;
pub use pickerhub_shell::sources;
pub mod wire;

use crate::images::{self, Picture};
use crate::state::AppError;
use engine::{Ask, Engine, Slot};
use pickerhub::forge::typography::{self, ThemeFont, Typography};
use pickerhub_fonts::catalog::Action;
use pickerhub_fonts::reader::Choice;
use pickerhub_fonts::service::{Drawing, Portable, Wanted};
use pickerhub_store::type_export;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sources::{Owner, Sources};
use tauri::ipc::{Channel, Response};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use wire::{Op, Region};

#[derive(Serialize, Clone)]
pub struct Progress {
    done: usize,
    total: usize,
}
fn report(channel: Channel<Progress>) -> Option<Box<dyn Fn(usize, usize) + Send>> {
    Some(Box::new(move |done, total| {
        let _ = channel.send(Progress { done, total });
    }))
}
fn invalid() -> AppError {
    AppError::new("invalid", "طلب غير صالح.")
}
/// Names the interface makes up: short and plain.
fn plain(id: &str) -> Result<(), AppError> {
    let fine = !id.is_empty()
        && id.len() <= 80
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
    if fine { Ok(()) } else { Err(invalid()) }
}
/// Runs a command and notes how long it took, or the code it failed with, in the opt-in log.
async fn timed<T>(
    operation: &str,
    work: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppError> {
    let started = crate::support::start();
    let result = work.await;
    match &result {
        Ok(_) => crate::support::measured(operation, started),
        Err(e) if e.code != "superseded" => crate::support::failed(operation, &e.code),
        Err(_) => {}
    }
    result
}

/// Keeps a picture for Font Finder and answers with its preview.
pub async fn show(app: &AppHandle, title: String, picture: Picture) -> Result<Response, AppError> {
    if let Picture::Encoded(bytes) = &picture {
        images::check(bytes)?;
    }
    let id = tauri::Manager::state::<Sources>(app)
        .inner()
        .park(Owner::Fonts, title, picture);
    present(app, &id).await
}
async fn present(app: &AppHandle, id: &str) -> Result<Response, AppError> {
    use tauri::Manager;
    let sources = app.state::<Sources>();
    let shown = timed("font-open", app.state::<Engine>().show(app, id)).await;
    match shown {
        Ok((size, preview)) => {
            let name = sources.title(id).unwrap_or_default();
            let header = json!({"source": id, "name": name, "width": size["width"], "height": size["height"]});
            Ok(images::respond(&header, &preview))
        }
        Err(e) => {
            sources.release(id);
            Err(e)
        }
    }
}

/// A dropped or example picture: its bytes, with its name in a header beside them.
#[tauri::command]
pub async fn font_open(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<Response, AppError> {
    let bytes = pickerhub_shell::body::bytes(&request)?;
    if bytes.len() > images::MAX_BYTES {
        return Err(images::too_large());
    }
    let title = pickerhub_shell::body::header(&request, "x-name");
    let title = title.unwrap_or_else(|| "image".into());
    show(&app, title, Picture::Encoded(bytes.into_owned())).await
}
#[tauri::command]
pub async fn font_open_file(app: AppHandle) -> Result<Response, AppError> {
    let path = match crate::files::chosen() {
        Some(path) => Some(path),
        None => images::pick_file(&app)?,
    };
    let Some(path) = path else {
        return Ok(Response::new(Vec::new()));
    };
    let (name, bytes) = tauri::async_runtime::spawn_blocking(move || images::read_file(&path))
        .await
        .map_err(|_| images::unreadable())??;
    if let Some(reply) = images::foreign(&name, &bytes) {
        return Ok(reply);
    }
    show(&app, name, Picture::Encoded(bytes)).await
}
#[tauri::command]
pub async fn font_paste(app: AppHandle) -> Result<Response, AppError> {
    let reader = app.clone();
    let (name, picture) = tauri::async_runtime::spawn_blocking(move || images::clipboard(&reader))
        .await
        .map_err(|_| images::unreadable())??;
    if let Picture::Encoded(bytes) = &picture
        && let Some(reply) = images::foreign(&name, bytes)
    {
        return Ok(reply);
    }
    show(&app, name, picture).await
}
/// A region of the screen, drawn by the person.
#[tauri::command]
pub async fn font_capture(app: AppHandle) -> Result<Response, AppError> {
    match crate::region::take(&app).await? {
        Some(picture) => show(&app, "لقطة شاشة".into(), picture).await,
        None => Ok(Response::new(Vec::new())),
    }
}
/// Continues with the picture another page has just read, at its full size.
#[tauri::command]
pub async fn font_adopt(
    app: AppHandle,
    sources: State<'_, Sources>,
    source: String,
) -> Result<Response, AppError> {
    plain(&source)?;
    let id = sources.adopt(&source).await?;
    present(&app, &id).await
}
/// Forgets a picture, here and in the engine.
#[tauri::command]
pub async fn font_release(
    app: AppHandle,
    sources: State<'_, Sources>,
    engine: State<'_, Engine>,
    source: String,
) -> Result<(), AppError> {
    plain(&source)?;
    sources.release(&source);
    // An engine that is not running holds nothing, and is not started to be told so.
    if engine.holds() {
        engine
            .call(&app, Op::Close { source }, Ask::default())
            .await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn font_lines(
    app: AppHandle,
    engine: State<'_, Engine>,
    source: String,
    job: String,
) -> Result<Value, AppError> {
    plain(&source)?;
    plain(&job)?;
    let ask = Ask {
        job: Some((Slot::Lines, job)),
        seconds: 45,
        ..Default::default()
    };
    Ok(
        timed("font-lines", engine.call(&app, Op::Lines { source }, ask))
            .await?
            .0,
    )
}
#[tauri::command]
pub async fn font_crop(
    app: AppHandle,
    engine: State<'_, Engine>,
    source: String,
    region: Region,
) -> Result<Response, AppError> {
    plain(&source)?;
    let (header, png) = engine
        .call(&app, Op::Crop { source, region }, Ask::default())
        .await?;
    Ok(images::respond(&header, &png))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRequest {
    job_id: String,
    source_id: String,
    region_id: String,
    /// Raised by the interface with every change of the region, the text or the language.
    input_revision: u64,
    region: Region,
    choice: Choice,
    #[serde(default)]
    text: Option<String>,
}
/// Reads and matches one region. The ids come back untouched, so that a late answer is known.
#[tauri::command]
pub async fn font_match(
    app: AppHandle,
    engine: State<'_, Engine>,
    request: MatchRequest,
    progress: Channel<Progress>,
) -> Result<Value, AppError> {
    for id in [&request.job_id, &request.source_id, &request.region_id] {
        plain(id)?;
    }
    if request.text.as_ref().is_some_and(|t| t.len() > 4096) {
        return Err(AppError::new(
            "font_text_long",
            "النص أطول من سطر واحد. اختر سطراً أقصر.",
        ));
    }
    let ask = Ask {
        job: Some((Slot::Match, request.job_id.clone())),
        report: report(progress),
        seconds: 45,
    };
    let op = Op::Answer {
        source: request.source_id.clone(),
        region: request.region,
        choice: request.choice,
        text: request.text,
    };
    let (mut value, _) = timed("font-match", engine.call(&app, op, ask)).await?;
    value["jobId"] = json!(request.job_id);
    value["sourceId"] = json!(request.source_id);
    value["regionId"] = json!(request.region_id);
    value["inputRevision"] = json!(request.input_revision);
    Ok(value)
}
#[tauri::command]
pub fn font_cancel(engine: State<'_, Engine>, job: String) {
    engine.cancel(&job);
}
/// Draws text with one exact face: a mask of coverage bytes the page colors.
#[tauri::command]
pub async fn font_draw(
    app: AppHandle,
    engine: State<'_, Engine>,
    drawing: Drawing,
) -> Result<Response, AppError> {
    plain(&drawing.face_id)?;
    let (header, mask) = engine.call(&app, Op::Draw(drawing), Ask::default()).await?;
    Ok(images::respond(&header, &mask))
}

/// Looks for new, changed and removed fonts, then says what there is.
#[tauri::command]
pub async fn font_refresh(
    app: AppHandle,
    engine: State<'_, Engine>,
    job: String,
    rebuild: bool,
    progress: Channel<Progress>,
) -> Result<Value, AppError> {
    plain(&job)?;
    let ask = Ask {
        job: Some((Slot::Index, job)),
        report: report(progress),
        seconds: 60,
    };
    Ok(timed(
        "font-index",
        engine.call(&app, Op::Refresh { rebuild }, ask),
    )
    .await?
    .0)
}
/// Adds a pack, a font file or a folder the user picks; `kind` chooses the dialog.
#[tauri::command]
pub async fn font_import(
    app: AppHandle,
    engine: State<'_, Engine>,
    job: String,
    kind: String,
    progress: Channel<Progress>,
) -> Result<Option<Value>, AppError> {
    plain(&job)?;
    let dialog = app.dialog().file();
    let path = match (crate::files::chosen(), kind.as_str()) {
        (Some(path), _) => Some(path),
        (_, "folder") => dialog
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok()),
        (_, "file") => dialog
            .add_filter("TTF / OTF / TTC", &["ttf", "otf", "ttc", "otc"])
            .blocking_pick_file()
            .and_then(|p| p.into_path().ok()),
        (_, "pack") => dialog
            .add_filter("PickerHub", &[pickerhub_fonts::pack::EXTENSION])
            .blocking_pick_file()
            .and_then(|p| p.into_path().ok()),
        _ => return Err(invalid()),
    };
    let Some(path) = path else { return Ok(None) };
    let ask = Ask {
        job: Some((Slot::Index, job)),
        report: report(progress),
        seconds: 120,
    };
    let (value, _) = timed("font-import", engine.call(&app, Op::Import { path }, ask)).await?;
    Ok(Some(value))
}
#[tauri::command]
pub async fn font_remove(
    app: AppHandle,
    engine: State<'_, Engine>,
    id: String,
) -> Result<(), AppError> {
    plain(&id)?;
    engine.call(&app, Op::Remove { id }, Ask::default()).await?;
    Ok(())
}
#[tauri::command]
pub async fn font_license(
    app: AppHandle,
    engine: State<'_, Engine>,
    face: String,
) -> Result<Value, AppError> {
    plain(&face)?;
    Ok(engine
        .call(&app, Op::License { face }, Ask::default())
        .await?
        .0)
}
/// Saves the exact packaged file together with its own license, as one zip. Only a face whose file
/// is in the reviewed catalog gets this far, whatever the page believed.
#[tauri::command]
pub async fn font_save(
    app: AppHandle,
    engine: State<'_, Engine>,
    face: String,
) -> Result<Option<String>, AppError> {
    plain(&face)?;
    let (header, bytes) = engine.call(&app, Op::Save { face }, Ask::default()).await?;
    let broken = || AppError::new("save_failed", "تعذّر حفظ الملف");
    let mut at = 0;
    let mut files = Vec::new();
    for file in header["files"].as_array().ok_or_else(broken)? {
        let (name, size) = (file[0].as_str(), file[1].as_u64());
        let (Some(name), Some(size)) = (name, size) else {
            return Err(broken());
        };
        let end = at + size as usize;
        let data = bytes.get(at..end).ok_or_else(broken)?;
        files.push((name.to_string(), data.to_vec()));
        at = end;
    }
    let zip = pickerhub_fonts::pack::bundle(&files).map_err(|_| broken())?;
    let family: String = header["family"]
        .as_str()
        .unwrap_or("font")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    crate::files::save(&app, &format!("{family}.zip"), zip)
}
/// Opens a face's official page or download in the browser. The address comes from the reviewed
/// catalog in the engine, never from the page or from a font.
#[tauri::command]
pub async fn font_link(
    app: AppHandle,
    engine: State<'_, Engine>,
    face: String,
    action: Action,
) -> Result<String, AppError> {
    plain(&face)?;
    let (value, _) = engine
        .call(&app, Op::Link { face, action }, Ask::default())
        .await?;
    let url = value.as_str().ok_or_else(invalid)?.to_string();
    if !url.starts_with("https://") {
        return Err(invalid());
    }
    if !crate::files::testing() {
        tauri_plugin_opener::open_url(&url, None::<&str>)
            .map_err(|e| AppError::new("open_failed", "تعذّر فتح المتصفح.").with_detail(e))?;
    }
    Ok(url)
}
/// Which of a theme's fonts are here, and which face stands for each.
#[tauri::command]
pub async fn font_find(
    app: AppHandle,
    engine: State<'_, Engine>,
    wanted: Vec<Wanted>,
) -> Result<Vec<Value>, AppError> {
    let mut found = Vec::new();
    for one in wanted.into_iter().take(16) {
        found.push(engine.call(&app, Op::Find(one), Ask::default()).await?.0);
    }
    Ok(found)
}
/// A style of a face, as the results show it.
#[derive(Deserialize)]
pub struct Styled {
    style: String,
    weight: f64,
    italic: bool,
    axes: std::collections::BTreeMap<String, f64>,
}
/// What a theme stores to name a face: its family and style, its file's digest and, for a reviewed
/// open font alone, its license and its file's real name.
#[tauri::command]
pub async fn font_portable(
    app: AppHandle,
    engine: State<'_, Engine>,
    face: String,
    styled: Styled,
) -> Result<ThemeFont, AppError> {
    plain(&face)?;
    let (value, _) = engine
        .call(&app, Op::Portable { face }, Ask::default())
        .await?;
    let named: Portable = serde_json::from_value(value).map_err(|_| invalid())?;
    let font = ThemeFont {
        family: named.family,
        style: styled.style,
        weight: styled.weight,
        italic: styled.italic,
        axes: styled.axes,
        generic: named.generic,
        sha256: named.sha256,
        index: named.index,
        license: named.license,
        file: named.file,
        ..Default::default()
    };
    if !typography::is_font(&font) {
        return Err(invalid());
    }
    Ok(font)
}
/// The code that uses a font, for the clipboard or a file: a file name and its text.
#[tauri::command]
pub fn font_code(
    font: ThemeFont,
    script: String,
    format: String,
) -> Result<(String, String), AppError> {
    let mut chosen = Typography::new();
    let name = font.family.clone();
    chosen
        .entry("body".into())
        .or_default()
        .insert(script, font);
    if !typography::is_typography(&chosen) {
        return Err(invalid());
    }
    let text = type_export::render(&chosen, &format)?;
    let name: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
    let name = if name.is_empty() { "font" } else { &name };
    Ok((format!("{name}.{}", type_export::extension(&format)), text))
}
/// Lets the engine go when the page is left for good: its memory with it.
#[tauri::command]
pub fn font_close(engine: State<'_, Engine>) {
    engine.close();
}
