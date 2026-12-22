//! The font engine's own process: this same executable, started with a hidden argument and no
//! window. Pictures, font files and the text recognizer are untrusted or heavy, so they are kept
//! away from the library and the color picker: a crash here ends one job, and the memory goes back
//! to the system when the process leaves after a quiet minute and a half.
use super::wire::{Call, Op, Region, Reply, read, write};
use pickerhub_fonts::service::{Failure, Question, Service};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_secs(90);
/// The picture shown for choosing a line: sharp on a large window, small to send.
const PREVIEW: u32 = 1800;
/// Crops above this are reduced before they are read; no line of text needs more.
const CROP: f32 = 3_000_000.0;

/// Runs until the app closes the pipe or nothing was asked for a while.
pub fn run(args: &[String]) {
    let [resources, home] = args else { return };
    #[cfg(unix)]
    // SAFETY: lowers this process's own priority; there is nothing to get wrong.
    unsafe {
        let _ = libc::nice(5);
    }
    let current = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let dropped: Arc<Mutex<HashSet<u64>>> = Arc::default();
    let (tx, rx) = channel::<(u64, Op, Vec<u8>)>();
    {
        let (current, stop, dropped) = (current.clone(), stop.clone(), dropped.clone());
        std::thread::spawn(move || {
            let mut input = std::io::stdin().lock();
            loop {
                match read::<Call>(&mut input) {
                    Ok((Call::Do { id, op }, bytes)) => {
                        if tx.send((id, op, bytes)).is_err() {
                            break;
                        }
                    }
                    Ok((Call::Stop { id }, _)) => {
                        // Under one lock with the start of a job, so that neither misses the other.
                        let mut dropped = dropped.lock().unwrap();
                        dropped.insert(id);
                        if current.load(Ordering::SeqCst) == id {
                            stop.store(true, Ordering::SeqCst);
                        }
                    }
                    // The app is gone, whatever this process was doing.
                    Err(_) => std::process::exit(0),
                }
            }
        });
    }
    let out = Mutex::new(std::io::stdout());
    let send = |reply: &Reply, bytes: &[u8]| {
        if write(&mut *out.lock().unwrap(), reply, bytes).is_err() {
            std::process::exit(0);
        }
    };
    let mut host = Host {
        resources: PathBuf::from(resources),
        home: PathBuf::from(home),
        service: None,
        picture: None,
        crops: Vec::new(),
        next: 0,
    };
    while let Ok((id, op, bytes)) = rx.recv_timeout(IDLE) {
        {
            let mut dropped = dropped.lock().unwrap();
            current.store(id, Ordering::SeqCst);
            stop.store(dropped.remove(&id), Ordering::SeqCst);
        }
        let last = Mutex::new(Instant::now() - Duration::from_secs(1));
        let progress = |done: usize, total: usize| {
            let mut last = last.lock().unwrap();
            if last.elapsed() > Duration::from_millis(80) {
                *last = Instant::now();
                send(&Reply::Progress { id, done, total }, &[]);
            }
        };
        let result = if stop.load(Ordering::SeqCst) {
            Err(Failure::Stopped)
        } else {
            host.serve(op, bytes, &stop, &progress)
        };
        match result {
            Ok((value, bytes)) => send(&Reply::Done { id, value }, &bytes),
            Err(failure) => send(&Reply::Failed { id, failure }, &[]),
        }
        current.store(0, Ordering::SeqCst);
        let mut dropped = dropped.lock().unwrap();
        if dropped.len() > 256 {
            dropped.clear();
        }
    }
}

struct Picture {
    source: String,
    image: image::RgbaImage,
}
/// A crop the service has already turned into ink, with how much it was reduced.
struct Known {
    source: String,
    region: Region,
    id: u64,
    scale: f32,
    size: (u32, u32),
}
struct Host {
    resources: PathBuf,
    home: PathBuf,
    service: Option<Service>,
    picture: Option<Picture>,
    crops: Vec<Known>,
    next: u64,
}
type Served = Result<(Value, Vec<u8>), Failure>;

fn plain(value: impl serde::Serialize) -> Served {
    Ok((
        serde_json::to_value(value).map_err(|_| Failure::Request)?,
        Vec::new(),
    ))
}
fn png(image: &image::RgbaImage) -> Result<Vec<u8>, Failure> {
    let mut out = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        std::io::Cursor::new(&mut out),
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );
    image
        .write_with_encoder(encoder)
        .map_err(|_| Failure::Request)?;
    Ok(out)
}

impl Host {
    fn service(&mut self) -> Result<&mut Service, Failure> {
        if self.service.is_none() {
            self.service = Some(Service::open(&self.resources, &self.home)?);
        }
        self.service.as_mut().ok_or(Failure::Resources)
    }
    /// The service with an index: the first question of a session looks for new fonts first.
    fn ready(
        &mut self,
        stop: &AtomicBool,
        progress: &(dyn Fn(usize, usize) + Sync),
    ) -> Result<&mut Service, Failure> {
        let service = self.service()?;
        if !service.fresh {
            service.refresh(false, stop, progress)?;
        }
        Ok(service)
    }
    fn picture(&self, source: &str) -> Result<&image::RgbaImage, Failure> {
        self.picture
            .as_ref()
            .filter(|p| p.source == source)
            .map(|p| &p.image)
            .ok_or(Failure::Missing)
    }
    /// The region's own pixels, reduced only when there are far more than letters need.
    fn cut(&self, source: &str, region: Region) -> Result<(image::RgbaImage, f32), Failure> {
        let image = self.picture(source)?;
        let [x, y, w, h] = region;
        let inside = |at: u32, size: u32, all: u32| at.checked_add(size).is_some_and(|e| e <= all);
        if w < 2 || h < 2 || !inside(x, w, image.width()) || !inside(y, h, image.height()) {
            return Err(Failure::Request);
        }
        let crop = image::imageops::crop_imm(image, x, y, w, h).to_image();
        let scale = (CROP / (w as f32 * h as f32)).sqrt().min(1.0);
        if scale < 1.0 {
            let (w, h) = (
                ((w as f32 * scale) as u32).max(2),
                ((h as f32 * scale) as u32).max(2),
            );
            let small = image::imageops::resize(&crop, w, h, image::imageops::FilterType::Triangle);
            return Ok((small, scale));
        }
        Ok((crop, 1.0))
    }

    fn serve(
        &mut self,
        op: Op,
        bytes: Vec<u8>,
        stop: &AtomicBool,
        progress: &(dyn Fn(usize, usize) + Sync),
    ) -> Served {
        match op {
            Op::Open { source } => {
                self.picture = None;
                self.crops.clear();
                if let Some(service) = &mut self.service {
                    service.forget(None);
                }
                let image = crate::images::decode(&bytes).map_err(|_| Failure::Request)?;
                drop(bytes);
                let (width, height) = image.dimensions();
                let longest = width.max(height);
                let preview = if longest > PREVIEW {
                    let fit = |v: u32| {
                        ((u64::from(v) * u64::from(PREVIEW) / u64::from(longest)) as u32).max(1)
                    };
                    let filter = image::imageops::FilterType::Triangle;
                    png(&image::imageops::resize(
                        &image,
                        fit(width),
                        fit(height),
                        filter,
                    ))?
                } else {
                    png(&image)?
                };
                self.picture = Some(Picture { source, image });
                Ok((json!({"width": width, "height": height}), preview))
            }
            Op::Close { source } => {
                if self.picture.as_ref().is_some_and(|p| p.source == source) {
                    self.picture = None;
                }
                self.crops.retain(|c| c.source != source);
                if let Some(service) = &mut self.service {
                    service.forget(None);
                    self.crops.clear();
                }
                plain(true)
            }
            Op::Lines { source } => {
                self.service()?;
                let (Some(picture), Some(service)) = (&self.picture, &mut self.service) else {
                    return Err(Failure::Missing);
                };
                if picture.source != source {
                    return Err(Failure::Missing);
                }
                let (w, h) = picture.image.dimensions();
                let lines = service.lines(picture.image.as_raw(), w as usize, h as usize, stop)?;
                plain(lines)
            }
            Op::Crop { source, region } => {
                let (crop, scale) = self.cut(&source, region)?;
                let header =
                    json!({"width": crop.width(), "height": crop.height(), "scale": scale});
                Ok((header, png(&crop)?))
            }
            Op::Answer {
                source,
                region,
                choice,
                text,
            } => {
                self.ready(stop, progress)?;
                let same = |c: &Known| c.source == source && c.region == region;
                let mut known = self.crops.iter().position(same);
                if known.is_none() {
                    let (crop, scale) = self.cut(&source, region)?;
                    self.next += 1;
                    let (id, size) = (self.next, crop.dimensions());
                    self.service()?
                        .crop(id, crop.as_raw(), size.0 as usize, size.1 as usize)?;
                    if self.crops.len() >= 6 {
                        self.crops.remove(0);
                    }
                    self.crops.push(Known {
                        source,
                        region,
                        id,
                        scale,
                        size,
                    });
                    known = Some(self.crops.len() - 1);
                }
                let at = known.unwrap_or_default();
                let (crop, scale, size) =
                    (self.crops[at].id, self.crops[at].scale, self.crops[at].size);
                let question = Question { crop, choice, text };
                let answer = self.service()?.answer(&question, stop, progress)?;
                let mut value = serde_json::to_value(answer).map_err(|_| Failure::Request)?;
                value["crop"] = json!({"width": size.0, "height": size.1, "scale": scale});
                Ok((value, Vec::new()))
            }
            Op::Draw(drawing) => {
                let (drawn, mask) = self.ready(stop, progress)?.draw(&drawing)?;
                Ok((
                    serde_json::to_value(drawn).map_err(|_| Failure::Request)?,
                    mask,
                ))
            }
            Op::Refresh { rebuild } => {
                self.service()?.refresh(rebuild, stop, progress)?;
                plain(self.service()?.shown())
            }
            Op::Shown => plain(self.ready(stop, progress)?.shown()),
            Op::Import { path } => {
                plain(self.ready(stop, progress)?.import(&path, stop, progress)?)
            }
            Op::Remove { id } => plain(self.ready(stop, progress)?.remove(&id, stop)?),
            Op::Save { face } => {
                let saved = self.ready(stop, progress)?.save(&face)?;
                let sizes: Vec<_> = saved
                    .files
                    .iter()
                    .map(|f| json!([f.0, f.1.len()]))
                    .collect();
                let bytes = saved.files.into_iter().flat_map(|f| f.1).collect();
                Ok((json!({"family": saved.family, "files": sizes}), bytes))
            }
            Op::License { face } => plain(self.ready(stop, progress)?.license_text(&face)?),
            Op::Link { face, action } => plain(self.ready(stop, progress)?.link(&face, action)?),
            Op::Find(wanted) => plain(self.ready(stop, progress)?.find(&wanted)),
            Op::Portable { face } => plain(self.ready(stop, progress)?.portable(&face)?),
        }
    }
}
