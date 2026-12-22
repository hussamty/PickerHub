//! The font engine as the app runs it: the real executable, spoken to over its pipes.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

struct Engine {
    child: Child,
    input: Option<ChildStdin>,
    output: ChildStdout,
    next: u64,
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}
impl Engine {
    fn start(home: &Path) -> Engine {
        let mut child = Command::new(env!("CARGO_BIN_EXE_pickerhub"))
            .arg("--font-engine")
            .arg(root().join("resources"))
            .arg(home)
            // The machine's own fonts stay out of the test, and so do its language settings.
            .env("XDG_DATA_DIRS", "/nonexistent")
            .env("XDG_DATA_HOME", "/nonexistent")
            .env("HOME", home)
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Engine {
            input: child.stdin.take(),
            output: child.stdout.take().unwrap(),
            child,
            next: 0,
        }
    }
    fn send(&mut self, message: &Value, bytes: &[u8]) {
        let json = serde_json::to_vec(message).unwrap();
        let input = self.input.as_mut().unwrap();
        input.write_all(&(json.len() as u32).to_le_bytes()).unwrap();
        input
            .write_all(&(bytes.len() as u32).to_le_bytes())
            .unwrap();
        input.write_all(&json).unwrap();
        input.write_all(bytes).unwrap();
        input.flush().unwrap();
    }
    fn ask(&mut self, op: Value, bytes: &[u8]) -> u64 {
        self.next += 1;
        self.send(&json!({"do": {"id": self.next, "op": op}}), bytes);
        self.next
    }
    /// The next answer that is not progress.
    fn answer(&mut self) -> (Value, Vec<u8>) {
        loop {
            let mut head = [0u8; 8];
            self.output.read_exact(&mut head).unwrap();
            let size = |at: usize| u32::from_le_bytes(head[at..at + 4].try_into().unwrap());
            let mut json = vec![0; size(0) as usize];
            self.output.read_exact(&mut json).unwrap();
            let mut bytes = vec![0; size(4) as usize];
            self.output.read_exact(&mut bytes).unwrap();
            let reply: Value = serde_json::from_slice(&json).unwrap();
            if reply.get("progress").is_none() {
                return (reply, bytes);
            }
        }
    }
    fn call(&mut self, op: Value, bytes: &[u8]) -> (Value, Vec<u8>) {
        let id = self.ask(op, bytes);
        let (reply, bytes) = self.answer();
        let body = reply.get("done").unwrap_or(&reply["failed"]);
        assert_eq!(body["id"], id, "{reply}");
        match reply.get("done") {
            Some(done) => (done["value"].clone(), bytes),
            None => (reply["failed"]["failure"].clone(), bytes),
        }
    }
    fn ends(mut self) -> bool {
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.success();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        false
    }
}
fn picture(name: &str) -> (Value, Vec<u8>) {
    let dir = root().join("../crates/fonts/tests/fixtures");
    let list: Value =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let samples = list["samples"].as_array().unwrap();
    let sample = samples.iter().find(|s| s["id"] == name).unwrap().clone();
    let bytes = std::fs::read(dir.join(sample["file"].as_str().unwrap())).unwrap();
    (sample, bytes)
}

#[test]
fn a_picture_is_opened_read_and_matched() {
    let home = tempfile::tempdir().unwrap();
    let mut engine = Engine::start(home.path());
    let (sample, bytes) = picture("smoke-pair");
    let (size, preview) = engine.call(json!({"op": "open", "source": "a"}), &bytes);
    assert!(size["width"].as_u64().unwrap() > 50);
    assert_eq!(&preview[1..4], b"PNG");
    let (lines, _) = engine.call(json!({"op": "lines", "source": "a"}), &[]);
    assert_eq!(lines.as_array().unwrap().len(), 2);
    for (run, family) in sample["runs"]
        .as_array()
        .unwrap()
        .iter()
        .zip(["Poppins", "Almarai"])
    {
        let op = json!({"op": "answer", "source": "a", "region": run["region"], "choice": "auto", "text": null});
        let (found, _) = engine.call(op, &[]);
        assert_eq!(found["runs"][0]["candidates"][0]["family"], family);
        assert_eq!(found["transcription"]["origin"], "ocr");
        assert_eq!(found["crop"]["scale"], 1.0);
    }
    // Out of the picture, empty, and big enough to overflow: refused, and the engine goes on.
    for region in [
        json!([0, 0, 0, 9]),
        json!([1, 1, 99999, 9]),
        json!([4294967295u32, 0, 9, 9]),
    ] {
        let op = json!({"op": "crop", "source": "a", "region": region});
        assert_eq!(engine.call(op, &[]).0, "request");
    }
    let (failure, _) = engine.call(json!({"op": "open", "source": "b"}), b"not a picture");
    assert_eq!(failure, "request");
    // A picture that was given back is gone.
    engine.call(json!({"op": "open", "source": "a"}), &bytes);
    engine.call(json!({"op": "close", "source": "a"}), &[]);
    assert_eq!(
        engine.call(json!({"op": "lines", "source": "a"}), &[]).0,
        "missing"
    );
    // Nothing of the picture or its text reached the disk.
    let mut names: Vec<_> = std::fs::read_dir(home.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["index.json"]);
    let index = std::fs::read_to_string(home.path().join("index.json")).unwrap();
    assert!(!index.contains("Theme Forge"));
}

#[test]
fn a_stopped_job_ends_and_the_next_one_works() {
    let home = tempfile::tempdir().unwrap();
    let mut engine = Engine::start(home.path());
    let (sample, bytes) = picture("smoke-0");
    engine.call(json!({"op": "open", "source": "a"}), &bytes);
    let op = json!({"op": "answer", "source": "a", "region": sample["region"], "choice": "auto", "text": null});
    let slow = engine.ask(op.clone(), &[]);
    let next = engine.ask(op, &[]);
    engine.send(&json!({"stop": {"id": slow}}), &[]);
    let (first, _) = engine.answer();
    assert_eq!(first["failed"], json!({"id": slow, "failure": "stopped"}));
    let (second, _) = engine.answer();
    assert_eq!(second["done"]["id"], next);
    assert_eq!(
        second["done"]["value"]["runs"][0]["candidates"][0]["family"],
        "Inter"
    );
}

#[test]
fn it_leaves_with_the_app_and_on_nonsense() {
    let home = tempfile::tempdir().unwrap();
    let mut engine = Engine::start(home.path());
    engine.call(json!({"op": "shown"}), &[]);
    drop(engine.input.take());
    assert!(engine.ends());
    let mut engine = Engine::start(home.path());
    engine
        .input
        .as_mut()
        .unwrap()
        .write_all(&[0xff; 64])
        .unwrap();
    assert!(engine.ends());
}
