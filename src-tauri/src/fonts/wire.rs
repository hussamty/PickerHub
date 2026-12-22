//! What the app and its font engine say to each other: length-prefixed frames of JSON and bytes
//! over the engine's standard input and output.
use pickerhub_fonts::catalog::Action;
use pickerhub_fonts::reader::Choice;
use pickerhub_fonts::service::{Drawing, Failure, Wanted};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::PathBuf;

/// The hidden argument that makes this executable the engine instead of the app.
pub const FLAG: &str = "--font-engine";
const MAX_JSON: u32 = 16 << 20;
const MAX_BYTES: u32 = 256 << 20;

/// A rectangle in the original picture's pixels: x, y, width, height.
pub type Region = [u32; 4];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Op {
    /// The picture itself follows as bytes: PNG, JPEG or WebP.
    Open {
        source: String,
    },
    Close {
        source: String,
    },
    Lines {
        source: String,
    },
    Crop {
        source: String,
        region: Region,
    },
    Answer {
        source: String,
        region: Region,
        choice: Choice,
        text: Option<String>,
    },
    Draw(Drawing),
    Refresh {
        rebuild: bool,
    },
    Shown,
    Import {
        path: PathBuf,
    },
    Remove {
        id: String,
    },
    Save {
        face: String,
    },
    License {
        face: String,
    },
    Link {
        face: String,
        action: Action,
    },
    Find(Wanted),
    Portable {
        face: String,
    },
}

impl Op {
    /// The picture this needs to have been opened first.
    pub fn source(&self) -> Option<&str> {
        match self {
            Op::Lines { source } | Op::Crop { source, .. } | Op::Answer { source, .. } => {
                Some(source)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Call {
    Do { id: u64, op: Op },
    Stop { id: u64 },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reply {
    Progress { id: u64, done: usize, total: usize },
    Done { id: u64, value: serde_json::Value },
    Failed { id: u64, failure: Failure },
}

pub fn write(out: &mut impl Write, message: &impl Serialize, bytes: &[u8]) -> std::io::Result<()> {
    let json = serde_json::to_vec(message)?;
    out.write_all(&(json.len() as u32).to_le_bytes())?;
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(&json)?;
    out.write_all(bytes)?;
    out.flush()
}

/// The next frame, or an error at the end of the stream or on anything that is not a frame.
pub fn read<T: serde::de::DeserializeOwned>(
    input: &mut impl Read,
) -> std::io::Result<(T, Vec<u8>)> {
    let mut head = [0u8; 8];
    input.read_exact(&mut head)?;
    let size = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let (json, bytes) = (size(0), size(4));
    if json > MAX_JSON || bytes > MAX_BYTES {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut take = |n: u32| -> std::io::Result<Vec<u8>> {
        // Grows as data arrives: a wrong length alone reserves nothing.
        let mut out = Vec::new();
        input.by_ref().take(u64::from(n)).read_to_end(&mut out)?;
        if out.len() as u32 != n {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(out)
    };
    let message = serde_json::from_slice(&take(json)?)?;
    Ok((message, take(bytes)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_round_trip_and_nonsense_is_refused() {
        let mut pipe = Vec::new();
        let call = Call::Do {
            id: 7,
            op: Op::Crop {
                source: "a".into(),
                region: [1, 2, 3, 4],
            },
        };
        write(&mut pipe, &call, b"xyz").unwrap();
        let (back, bytes): (Call, _) = read(&mut pipe.as_slice()).unwrap();
        assert!(matches!(
            back,
            Call::Do {
                id: 7,
                op: Op::Crop {
                    region: [1, 2, 3, 4],
                    ..
                }
            }
        ));
        assert_eq!(bytes, b"xyz");
        assert!(read::<Call>(&mut &pipe[..pipe.len() - 1]).is_err());
        assert!(read::<Call>(&mut &[255u8; 64][..]).is_err());
        assert!(read::<Call>(&mut &[][..]).is_err());
    }
}
