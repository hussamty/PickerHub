//! Updates on the phone, when the user presses "Check for updates" and at no other time. The project's latest
//! release says which version it is, in the `latest.json` the desktop reads too. That version's package is fetched
//! and handed to Android, which asks the user, and installs it only over an app signed with the same key.
use pickerhub_shell::state::{AppError, AppState};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Mutex;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

pub use system::plugin;

const RELEASES: &str = "https://github.com/hussamty/PickerHub/releases";

/// What a release says about itself.
#[derive(Deserialize)]
struct Manifest {
    version: String,
    notes: Option<String>,
    pub_date: Option<String>,
}
impl Manifest {
    /// The release's version, when it is newer than the one running.
    fn newer(&self, current: &Version) -> Result<Option<Version>, semver::Error> {
        let version = Version::parse(self.version.trim_start_matches('v'))?;
        Ok((version > *current).then_some(version))
    }
}

/// The package a release carries for phones (docs/release.md). Its address is made here, from the version alone.
fn package(version: &Version) -> String {
    format!("PickerHub_{version}_android-arm64.apk")
}
fn address(version: &Version) -> String {
    format!("{RELEASES}/download/v{version}/{}", package(version))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    version: String,
    current: String,
    notes: Option<String>,
    date: Option<String>,
    /// How much there is to fetch, in bytes.
    size: u64,
}

/// The version the last check found, and the size of its package.
#[derive(Default)]
pub struct Found(Mutex<Option<(Version, u64)>>);

/// Why Android's side did not do what it was asked, in one word: `offline`, `missing` (the release has no such
/// file), `space` or `package` (what was fetched is not this app).
#[derive(Debug)]
struct Refused {
    why: String,
    detail: String,
}
impl Refused {
    fn told(self, otherwise: &str) -> AppError {
        let message = match self.why.as_str() {
            "missing" => "لم تُنشر نسخة الهاتف من هذا الإصدار بعد. أعد المحاولة لاحقاً.",
            "space" => "لا توجد مساحة كافية على الهاتف لتنزيل التحديث.",
            "package" => "الملف الذي نُزّل ليس نسخة صالحة من PickerHub، فلم يُثبّت شيء.",
            _ => otherwise,
        };
        AppError::new("update", message).with_detail(self.detail)
    }
}

/// Whether this build can update itself.
#[tauri::command]
pub fn update_supported() -> bool {
    cfg!(any(target_os = "android", feature = "qa"))
}

/// Asks the project's releases for a newer version. None when this one is current, or when the newer one has not
/// been published for phones.
#[tauri::command]
pub async fn update_check(
    app: AppHandle,
    found: State<'_, Found>,
) -> Result<Option<Offer>, AppError> {
    let fail =
        |e: Refused| e.told("تعذّر البحث عن التحديثات. تأكد من اتصالك بالإنترنت ثم أعد المحاولة.");
    let unread = |e: &dyn std::fmt::Display| {
        fail(Refused {
            why: "unread".into(),
            detail: e.to_string(),
        })
    };
    *found.0.lock().unwrap() = None;
    let text = system::text(&app, &format!("{RELEASES}/latest/download/latest.json"))
        .await
        .map_err(fail)?;
    let release: Manifest = serde_json::from_str(&text).map_err(|e| unread(&e))?;
    let current = &app.package_info().version;
    let Some(version) = release.newer(current).map_err(|e| unread(&e))? else {
        return Ok(None);
    };
    let size = match system::size(&app, &address(&version)).await {
        Ok(size) => size,
        Err(e) if e.why == "missing" => return Ok(None),
        Err(e) => return Err(fail(e)),
    };
    let offer = Offer {
        version: version.to_string(),
        current: current.to_string(),
        notes: release.notes,
        date: release.pub_date,
        size,
    };
    *found.0.lock().unwrap() = Some((version, size));
    Ok(Some(offer))
}

/// Fetches the version the last check found, and hands it to Android to install. Android closes this app to put the
/// new one in its place, so an answer means that did not happen: the user turned it down, or Android did and said why.
#[tauri::command]
pub async fn update_install(
    app: AppHandle,
    found: State<'_, Found>,
    progress: Channel<Value>,
) -> Result<(), AppError> {
    let ready = found.0.lock().unwrap().clone();
    let Some((version, size)) = ready else {
        return Err(AppError::new(
            "update_none",
            "لا يوجد تحديث جاهز. ابحث عن التحديثات أولاً.",
        ));
    };
    system::fetch(&app, &address(&version), &package(&version), size, progress)
        .await
        .map_err(|e| e.told("تعذّر تنزيل التحديث. تأكد من اتصالك بالإنترنت ثم أعد المحاولة."))?;
    app.state::<AppState>().ensure_saved()?;
    system::install(&app, &package(&version), &version)
        .await
        .map_err(|e| e.told("تعذّر تثبيت التحديث. لم يتغير شيء في نسختك الحالية."))
}

/// Android's side of it: `UpdatePlugin.kt`.
#[cfg(target_os = "android")]
mod system {
    use super::*;
    use serde::de::DeserializeOwned;
    use serde_json::json;
    use tauri::plugin::mobile::PluginInvokeError;
    use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
    use tauri::{Runtime, Wry};

    struct Android<R: Runtime>(PluginHandle<R>);

    pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
        Builder::new("update")
            .setup(|app, api| {
                app.manage(Android(api.register_android_plugin(
                    "org.pickerhub.companion",
                    "UpdatePlugin",
                )?));
                Ok(())
            })
            .build()
    }

    async fn ask<T: DeserializeOwned>(
        app: &AppHandle,
        what: &str,
        with: Value,
    ) -> Result<T, Refused> {
        let android = app.state::<Android<Wry>>();
        android
            .0
            .run_mobile_plugin_async(what, with)
            .await
            .map_err(|e| Refused {
                detail: e.to_string(),
                why: match e {
                    PluginInvokeError::InvokeRejected(refused) => refused.code.unwrap_or_default(),
                    _ => String::new(),
                },
            })
    }

    #[derive(Deserialize)]
    struct Text {
        text: String,
    }
    #[derive(Deserialize)]
    struct Size {
        size: u64,
    }

    pub async fn text(app: &AppHandle, url: &str) -> Result<String, Refused> {
        ask::<Text>(app, "text", json!({"url": url}))
            .await
            .map(|a| a.text)
    }
    pub async fn size(app: &AppHandle, url: &str) -> Result<u64, Refused> {
        ask::<Size>(app, "size", json!({"url": url}))
            .await
            .map(|a| a.size)
    }
    pub async fn fetch(
        app: &AppHandle,
        url: &str,
        name: &str,
        size: u64,
        progress: Channel<Value>,
    ) -> Result<(), Refused> {
        ask(
            app,
            "fetch",
            json!({"url": url, "name": name, "size": size, "progress": progress}),
        )
        .await
    }
    pub async fn install(app: &AppHandle, name: &str, version: &Version) -> Result<(), Refused> {
        ask(
            app,
            "install",
            json!({"name": name, "version": version.to_string()}),
        )
        .await
    }
}

/// A desktop window has no Android to ask. A test brings a folder that stands for the release instead.
#[cfg(not(target_os = "android"))]
mod system {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use std::time::Duration;
    use tauri::Runtime;
    use tauri::plugin::{Builder, TauriPlugin};

    pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
        Builder::new("update").build()
    }

    fn refused(why: &str, detail: impl std::fmt::Display) -> Refused {
        Refused {
            why: why.into(),
            detail: detail.to_string(),
        }
    }
    fn file(url: &str) -> Result<PathBuf, Refused> {
        std::env::var_os("PICKERHUB_RELEASE")
            .filter(|_| cfg!(feature = "qa"))
            .map(|folder| PathBuf::from(folder).join(url.rsplit('/').next().unwrap_or_default()))
            .ok_or_else(|| refused("offline", "no release to ask"))
    }

    pub async fn text(_: &AppHandle, url: &str) -> Result<String, Refused> {
        std::fs::read_to_string(file(url)?).map_err(|e| refused("missing", e))
    }
    pub async fn size(_: &AppHandle, url: &str) -> Result<u64, Refused> {
        let about = std::fs::metadata(file(url)?).map_err(|e| refused("missing", e))?;
        Ok(about.len())
    }
    pub async fn fetch(
        _: &AppHandle,
        url: &str,
        _: &str,
        size: u64,
        progress: Channel<Value>,
    ) -> Result<(), Refused> {
        file(url)?;
        for part in 1..=20 {
            std::thread::sleep(Duration::from_millis(60));
            let _ = progress.send(json!({"done": size * part / 20, "total": size}));
        }
        Ok(())
    }
    pub async fn install(_: &AppHandle, _: &str, _: &Version) -> Result<(), Refused> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(released: &str, running: &str) -> Option<String> {
        let release: Manifest =
            serde_json::from_value(serde_json::json!({"version": released})).unwrap();
        release
            .newer(&Version::parse(running).unwrap())
            .unwrap()
            .map(|v| v.to_string())
    }

    #[test]
    fn only_a_later_version_is_an_update() {
        assert_eq!(
            found("2.1.0-beta.2", "2.1.0-beta.1").as_deref(),
            Some("2.1.0-beta.2")
        );
        assert_eq!(
            found("2.1.0-beta.10", "2.1.0-beta.9").as_deref(),
            Some("2.1.0-beta.10")
        );
        assert_eq!(found("v2.1.0", "2.1.0-beta.10").as_deref(), Some("2.1.0"));
        assert_eq!(found("2.1.0-beta.1", "2.1.0-beta.1"), None);
        assert_eq!(found("2.0.9", "2.1.0-beta.1"), None);
        assert_eq!(found("2.1.0-rc.1", "2.1.0"), None);
    }

    #[test]
    fn a_release_that_names_no_version_is_refused() {
        for version in ["", "latest", "2.1", "2.1.0/../../evil"] {
            let release: Manifest =
                serde_json::from_value(serde_json::json!({"version": version})).unwrap();
            assert!(release.newer(&Version::new(1, 0, 0)).is_err(), "{version}");
        }
    }

    #[test]
    fn a_package_is_fetched_from_its_own_release() {
        assert_eq!(
            address(&Version::parse("2.1.0-beta.1").unwrap()),
            "https://github.com/hussamty/PickerHub/releases/download/v2.1.0-beta.1/PickerHub_2.1.0-beta.1_android-arm64.apk"
        );
    }

    #[test]
    fn the_release_is_read_as_the_desktop_reads_it() {
        let release: Manifest = serde_json::from_str(
            r#"{"version": "2.1.0-beta.1", "notes": "PickerHub 2.1.0-beta.1", "pub_date": "2026-12-26T15:50:43Z",
                "platforms": {"linux-x86_64": {"signature": "x", "url": "https://example.com"}}}"#,
        )
        .unwrap();
        assert_eq!(release.notes.as_deref(), Some("PickerHub 2.1.0-beta.1"));
        assert!(release.pub_date.is_some());
    }
}
