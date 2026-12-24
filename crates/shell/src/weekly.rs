//! Seven new palettes a week, for those who say yes. One small file is fetched from the project's releases:
//! a plain request, with no account and no identifier. It is used only when its minisign signature matches
//! the key this build was made with and every palette in it passes the checks the app's own set passes
//! (`pickerhub::collection::parse`). A bad file is ignored and the last good one stays.
//!
//! The key is `PICKERHUB_PALETTES_PUBKEY` at build time, separate from the updater's, so one leaked key can't
//! affect both. A build without it, or without the `weekly` feature, never asks and never touches the network.
use crate::state::{AppError, AppState};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use pickerhub::collection::{self, Collection, Entry, day};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::{Duration, SystemTime};
use tauri::State;

const ENDPOINT: &str =
    "https://github.com/hussamty/PickerHub/releases/download/palettes/weekly.json";
/// Half a year of palettes is about 80 KB.
#[cfg_attr(not(feature = "weekly"), allow(dead_code))]
const MAX_BYTES: usize = 512 * 1024;
const FILE: &str = "weekly.json";
const PALETTES: usize = 400;
/// At most one request a day.
const REST: Duration = Duration::from_secs(20 * 3600);

/// The palettes in use, read from the last good file.
#[derive(Default)]
pub struct Weekly(RwLock<Vec<Entry>>);
impl Weekly {
    pub fn palettes(&self) -> Vec<Entry> {
        self.0.read().unwrap().clone()
    }
}

fn pubkey() -> Option<&'static str> {
    option_env!("PICKERHUB_PALETTES_PUBKEY")
        .map(str::trim)
        .filter(|k| !k.is_empty())
}
fn supported() -> bool {
    cfg!(feature = "weekly") && pubkey().is_some()
}

/// Where the file is. A QA build can be pointed at a server of its own (tests/weekly_palettes.py).
fn endpoint() -> String {
    #[cfg(feature = "qa")]
    if let Ok(url) = std::env::var("PICKERHUB_WEEKLY_URL") {
        return url;
    }
    ENDPOINT.to_string()
}

/// The Tauri CLI writes keys and signatures as base64 of minisign's own text.
fn text_of(encoded: &str) -> Option<String> {
    let encoded = encoded.trim();
    if encoded.contains('\n') {
        return Some(encoded.to_string());
    }
    String::from_utf8(STANDARD.decode(encoded).ok()?).ok()
}
fn signed(key: &str, bytes: &[u8], signature: &str) -> bool {
    let read = || -> Option<()> {
        let key = PublicKey::decode(&text_of(key)?).ok()?;
        let signature = Signature::decode(&text_of(signature)?).ok()?;
        key.verify(bytes, &signature, false).ok()
    };
    read().is_some()
}
/// The palettes of a file that may be trusted, or why it may not.
fn read(key: &str, bytes: &[u8], signature: &str) -> Result<Vec<Entry>, String> {
    if !signed(key, bytes, signature) {
        return Err("the signature doesn't match".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let set: Collection = collection::parse(text)?;
    if set.palettes.len() > PALETTES {
        return Err(format!("{} palettes", set.palettes.len()));
    }
    let own = collection::bundled();
    let mut days = std::collections::HashSet::new();
    for e in &set.palettes {
        if own.palettes.iter().any(|p| p.id == e.id) {
            return Err(format!("{} is the app's own", e.id));
        }
        if !days.insert(&e.date) {
            return Err(format!("{} has two palettes", e.date));
        }
    }
    Ok(set.palettes)
}
fn newest(palettes: &[Entry]) -> i64 {
    palettes
        .iter()
        .filter_map(|e| day(&e.date))
        .max()
        .unwrap_or(0)
}

fn folder(state: &AppState) -> PathBuf {
    state.folder().join("palettes")
}
/// The last good file, checked again: it has been lying on a disk since.
fn kept(folder: &Path, key: &str) -> Option<Vec<Entry>> {
    let bytes = std::fs::read(folder.join(FILE)).ok()?;
    let signature = std::fs::read_to_string(folder.join(FILE).with_extension("json.sig")).ok()?;
    read(key, &bytes, &signature).ok()
}
/// Takes a new file in when it is good and no older than the one there is.
fn accept(folder: &Path, key: &str, bytes: &[u8], signature: &str) -> Result<Vec<Entry>, String> {
    let palettes = read(key, bytes, signature)?;
    if let Some(old) = kept(folder, key)
        && newest(&old) > newest(&palettes)
    {
        return Err("older than the file in use".into());
    }
    let save = || -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        pickerhub_store::atomic_write(
            &folder.join(FILE).with_extension("json.sig"),
            signature.as_bytes(),
        )?;
        pickerhub_store::atomic_write(&folder.join(FILE), bytes)
    };
    save().map_err(|e| e.to_string())?;
    Ok(palettes)
}
/// Whether a day has passed since the last request, by a file that says when it was.
fn rested(folder: &Path) -> bool {
    std::fs::metadata(folder.join("asked"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_none_or(|d| d >= REST)
}

#[cfg(feature = "weekly")]
async fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .user_agent("PickerHub")
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|e| e.to_string())?;
    let mut reply = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !reply.status().is_success() {
        return Err(format!("status {}", reply.status().as_u16()));
    }
    let mut out = Vec::new();
    while let Some(part) = reply.chunk().await.map_err(|e| e.to_string())? {
        out.extend_from_slice(&part);
        if out.len() > MAX_BYTES {
            return Err("the file is too large".into());
        }
    }
    Ok(out)
}
#[cfg(feature = "weekly")]
async fn download(url: &str) -> Result<(Vec<u8>, String), String> {
    let bytes = fetch(url).await?;
    let signature =
        String::from_utf8(fetch(&format!("{url}.sig")).await?).map_err(|e| e.to_string())?;
    Ok((bytes, signature))
}
#[cfg(not(feature = "weekly"))]
async fn download(_url: &str) -> Result<(Vec<u8>, String), String> {
    Err("this build doesn't download palettes".into())
}

/// Reads the last good file when the user has said yes. Called before the collection is handed out.
pub fn load(state: &AppState, weekly: &Weekly) {
    let on = state.workspace().extra.get("weeklyPalettes") == Some(&json!("on"));
    let palettes = match pubkey() {
        Some(key) if on && supported() => kept(&folder(state), key).unwrap_or_default(),
        _ => Vec::new(),
    };
    *weekly.0.write().unwrap() = palettes;
}
/// Whether this build can fetch weekly palettes at all.
#[tauri::command]
pub fn weekly_supported() -> bool {
    supported()
}
/// Asks for this week's file, when the user has said yes and a day has passed (or `now`). Says whether
/// there is something new. Being offline is no error: what is there stays.
#[tauri::command]
pub async fn weekly_check(
    state: State<'_, AppState>,
    weekly: State<'_, Weekly>,
    now: bool,
) -> Result<Value, AppError> {
    let on = state.workspace().extra.get("weeklyPalettes") == Some(&json!("on"));
    let folder = folder(&state);
    let Some(key) = pubkey().filter(|_| on && supported()) else {
        return Ok(json!({"fresh": false}));
    };
    if !now && !rested(&folder) {
        return Ok(json!({"fresh": false}));
    }
    let _ = std::fs::create_dir_all(&folder);
    let _ = std::fs::write(folder.join("asked"), b"");
    let found = match download(&endpoint()).await {
        Ok((bytes, signature)) => accept(&folder, key, &bytes, &signature),
        Err(e) => Err(e),
    };
    match found {
        Ok(palettes) => {
            let mut current = weekly.0.write().unwrap();
            let fresh = *current != palettes;
            *current = palettes;
            Ok(json!({"fresh": fresh}))
        }
        Err(why) => Ok(json!({"fresh": false, "why": why})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = include_str!("../../../tests/fixtures/weekly/test.pub");
    const GOOD: &[u8] = include_bytes!("../../../tests/fixtures/weekly/weekly.json");
    const SIGNATURE: &str = include_str!("../../../tests/fixtures/weekly/weekly.json.sig");

    #[test]
    fn a_signed_file_is_read_and_a_touched_one_is_not() {
        let palettes = read(KEY, GOOD, SIGNATURE).unwrap();
        assert_eq!(palettes.len(), 7);
        let mut touched = GOOD.to_vec();
        let at = touched.windows(7).position(|w| w == b"#EAF2F7").unwrap();
        touched[at + 6] = b'8';
        assert!(
            read(KEY, &touched, SIGNATURE)
                .unwrap_err()
                .contains("signature")
        );
        for bad in ["", "nonsense", &SIGNATURE[..SIGNATURE.len() / 2]] {
            assert!(read(KEY, GOOD, bad).is_err());
        }
        assert!(read("", GOOD, SIGNATURE).is_err());
        // Another valid key: the one in the updater's place must not open this lock.
        let other = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDE1MEJBQ0Y2RTBDOEQ5MEYKUldRUDJjamc5cXdMRlhtWmtpaFpkbnAvcnNXQXUvZ05QQ1dqQ3NJUnNWbkd2VjFDYWtydTZHR2kK";
        assert!(PublicKey::decode(&text_of(other).unwrap()).is_ok());
        assert!(read(other, GOOD, SIGNATURE).is_err());
    }
    #[test]
    fn the_last_good_file_stays() {
        let dir = tempfile::tempdir().unwrap();
        assert!(kept(dir.path(), KEY).is_none());
        assert_eq!(accept(dir.path(), KEY, GOOD, SIGNATURE).unwrap().len(), 7);
        assert_eq!(kept(dir.path(), KEY).unwrap().len(), 7);
        assert!(accept(dir.path(), KEY, b"{}", SIGNATURE).is_err());
        assert_eq!(kept(dir.path(), KEY).unwrap().len(), 7);
        // Damaged on the disk, it is not used.
        std::fs::write(dir.path().join(FILE), b"{\"schema\":1}").unwrap();
        assert!(kept(dir.path(), KEY).is_none());
        assert_eq!(accept(dir.path(), KEY, GOOD, SIGNATURE).unwrap().len(), 7);
    }
    #[test]
    fn one_request_a_day() {
        let dir = tempfile::tempdir().unwrap();
        assert!(rested(dir.path()));
        std::fs::write(dir.path().join("asked"), b"").unwrap();
        assert!(!rested(dir.path()));
    }
    #[cfg(feature = "weekly")]
    mod network {
        use super::*;
        use std::io::{Read, Write};
        /// A server on this computer that answers each request with the next reply, then stops.
        fn serve(replies: Vec<Vec<u8>>) -> (String, std::thread::JoinHandle<Vec<String>>) {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/weekly.json", listener.local_addr().unwrap());
            let seen = std::thread::spawn(move || {
                replies
                    .into_iter()
                    .map(|reply| {
                        let (mut stream, _) = listener.accept().unwrap();
                        let mut buffer = [0; 4096];
                        let n = stream.read(&mut buffer).unwrap();
                        let _ = stream.write_all(&reply);
                        String::from_utf8_lossy(&buffer[..n]).into_owned()
                    })
                    .collect()
            });
            (url, seen)
        }
        fn ok(body: &[u8]) -> Vec<u8> {
            let mut out = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .into_bytes();
            out.extend_from_slice(body);
            out
        }
        #[tokio::test]
        async fn a_plain_request_that_says_nothing_about_the_user() {
            let (url, seen) = serve(vec![ok(GOOD), ok(SIGNATURE.as_bytes())]);
            let (bytes, signature) = download(&url).await.unwrap();
            assert_eq!(read(KEY, &bytes, &signature).unwrap().len(), 7);
            let requests = seen.join().unwrap();
            assert!(
                requests[0].starts_with("GET /weekly.json HTTP/1.1\r\n")
                    && requests[1].starts_with("GET /weekly.json.sig ")
            );
            for line in requests
                .iter()
                .flat_map(|r| r.lines().skip(1))
                .filter(|l| !l.is_empty())
            {
                let name = line.split(':').next().unwrap().to_ascii_lowercase();
                assert!(
                    ["host", "accept", "user-agent"].contains(&name.as_str()),
                    "sent {line}"
                );
            }
        }
        #[tokio::test]
        async fn too_large_missing_or_unreachable_is_refused() {
            let (url, _) = serve(vec![ok(&vec![b' '; MAX_BYTES + 1])]);
            assert!(fetch(&url).await.unwrap_err().contains("too large"));
            let (url, _) = serve(vec![
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_vec(),
            ]);
            assert_eq!(fetch(&url).await.unwrap_err(), "status 404");
            assert!(fetch("http://127.0.0.1:9/weekly.json").await.is_err());
        }
    }
}
