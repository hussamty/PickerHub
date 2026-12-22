//! Original pictures, kept for a short while so that letters can be read at their real size.
//! The interface only ever holds an opaque name. One picture per owner, compressed, in memory only;
//! a new one replaces the old, leaving releases it, and an hour untouched forgets it.
use crate::images::{self, Picture};
use crate::state::AppError;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const KEEP: Duration = Duration::from_secs(3600);

/// Who a picture is kept for. Each page has a slot of its own and cannot empty another's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Owner {
    Images,
    Forge,
    Fonts,
}
impl Owner {
    pub fn parse(name: &str) -> Option<Owner> {
        match name {
            "images" => Some(Owner::Images),
            "forge" => Some(Owner::Forge),
            _ => None,
        }
    }
}

struct Source {
    id: String,
    owner: Owner,
    name: String,
    /// Absent while bare pixels are still being compressed.
    bytes: Option<Arc<[u8]>>,
    used: Instant,
}
#[derive(Default, Clone)]
pub struct Sources(Arc<Mutex<Vec<Source>>>);

/// Not guessable from another one, and never reused.
fn name() -> String {
    use std::hash::{BuildHasher, Hasher};
    let half = || std::hash::RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", half(), half())
}
fn missing() -> AppError {
    AppError::new(
        "source_missing",
        "لم تعد الصورة الأصلية متاحة. افتحها من جديد.",
    )
}

/// Bare pixels as a fast, lossless file, a few times smaller than they are.
fn compress(image: &image::RgbaImage) -> Option<Arc<[u8]>> {
    let mut out = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        std::io::Cursor::new(&mut out),
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );
    image.write_with_encoder(encoder).ok()?;
    Some(out.into())
}

impl Sources {
    /// Keeps a picture for its owner and returns its name.
    pub fn park(&self, owner: Owner, title: String, picture: Picture) -> String {
        let id = name();
        let (bytes, pixels) = match picture {
            Picture::Encoded(bytes) => (Some(Arc::from(bytes)), None),
            Picture::Pixels(pixels) => (None, Some(pixels)),
        };
        self.put(Source {
            id: id.clone(),
            owner,
            name: title,
            bytes,
            used: Instant::now(),
        });
        if let Some(pixels) = pixels {
            // Whoever analyses a pasted picture is not kept waiting for its copy.
            let (all, id) = (self.clone(), id.clone());
            std::thread::spawn(move || {
                let bytes = compress(&pixels).filter(|b| b.len() <= images::KEPT_BYTES);
                let mut list = all.0.lock().unwrap();
                match bytes {
                    Some(bytes) => {
                        if let Some(s) = list.iter_mut().find(|s| s.id == id) {
                            s.bytes = Some(bytes);
                        }
                    }
                    None => list.retain(|s| s.id != id),
                }
            });
        }
        id
    }
    fn put(&self, source: Source) {
        let id = source.id.clone();
        {
            let mut list = self.0.lock().unwrap();
            list.retain(|s| s.owner != source.owner);
            list.push(source);
        }
        let all = self.clone();
        // One timer per picture, not a poll: it goes back to sleep only while the picture is used.
        tauri::async_runtime::spawn(async move {
            loop {
                let left = {
                    let mut list = all.0.lock().unwrap();
                    let Some(at) = list.iter().position(|s| s.id == id) else {
                        return;
                    };
                    let left = KEEP.saturating_sub(list[at].used.elapsed());
                    if left.is_zero() {
                        list.remove(at);
                        return;
                    }
                    left
                };
                tokio::time::sleep(left).await;
            }
        });
    }
    /// The same picture for Font Finder, which then keeps it whatever its first owner does.
    pub async fn adopt(&self, id: &str) -> Result<String, AppError> {
        let bytes = self.bytes(id).await?;
        let title = self.title(id).ok_or_else(missing)?;
        let own = name();
        self.put(Source {
            id: own.clone(),
            owner: Owner::Fonts,
            name: title,
            bytes: Some(bytes),
            used: Instant::now(),
        });
        Ok(own)
    }
    pub fn title(&self, id: &str) -> Option<String> {
        let list = self.0.lock().unwrap();
        list.iter().find(|s| s.id == id).map(|s| s.name.clone())
    }
    /// The compressed picture, waiting a moment for one that has only just arrived.
    pub async fn bytes(&self, id: &str) -> Result<Arc<[u8]>, AppError> {
        for _ in 0..400 {
            {
                let mut list = self.0.lock().unwrap();
                let source = list.iter_mut().find(|s| s.id == id).ok_or_else(missing)?;
                source.used = Instant::now();
                if let Some(bytes) = &source.bytes {
                    return Ok(bytes.clone());
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        Err(missing())
    }
    pub fn release(&self, id: &str) {
        self.0.lock().unwrap().retain(|s| s.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_owner_keeps_one_picture_of_its_own() {
        tauri::async_runtime::block_on(async {
            let all = Sources::default();
            let park = |owner, byte: u8| all.park(owner, "x".into(), Picture::Encoded(vec![byte]));
            let first = park(Owner::Images, 1);
            let forge = park(Owner::Forge, 2);
            let mine = all.adopt(&first).await.unwrap();
            let second = park(Owner::Images, 3);
            // Replaced for its owner; the adopted copy and the other page's picture stay.
            assert_eq!(all.bytes(&first).await.unwrap_err().code, "source_missing");
            assert_eq!(&all.bytes(&second).await.unwrap()[..], [3]);
            assert_eq!(&all.bytes(&forge).await.unwrap()[..], [2]);
            assert_eq!(&all.bytes(&mine).await.unwrap()[..], [1]);
            all.release(&mine);
            assert!(all.adopt(&mine).await.is_err());
            assert_ne!(first, second);
        });
    }
    #[test]
    fn bare_pixels_are_kept_without_loss() {
        tauri::async_runtime::block_on(async {
            let all = Sources::default();
            let image = image::RgbaImage::from_fn(31, 7, |x, y| {
                image::Rgba([x as u8, y as u8, 9, 100 + x as u8])
            });
            let id = all.park(Owner::Forge, "x".into(), Picture::Pixels(image.clone()));
            let bytes = all.bytes(&id).await.unwrap();
            assert_eq!(images::decode(&bytes).unwrap(), image);
        });
    }
}
