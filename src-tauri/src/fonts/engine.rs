//! The app's side of the font engine: starts the process when it is first needed, hands it one
//! question at a time, and starts another if it left, was too slow or fell over.
use super::sources::Sources;
use super::wire::{Call, FLAG, Op, Reply, read, write};
use crate::state::{AppError, AppState};
use pickerhub_fonts::service::Failure;
use serde_json::Value;
use std::collections::HashMap;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tokio::sync::oneshot;

type Outcome = Result<(Value, Vec<u8>), Fault>;
#[derive(Debug)]
enum Fault {
    Failure(Failure),
    /// The process ended before it answered.
    Gone,
}
type Report = Box<dyn Fn(usize, usize) + Send>;
struct Waiter {
    done: oneshot::Sender<Outcome>,
    report: Option<Report>,
}
type Waiting = Arc<Mutex<HashMap<u64, Waiter>>>;

struct Process {
    child: Arc<Mutex<Child>>,
    input: Mutex<ChildStdin>,
    waiting: Waiting,
    alive: Arc<AtomicBool>,
    /// When it last said anything: a question may wait behind a long scan that is getting on.
    heard: Arc<Mutex<Instant>>,
    /// The picture this process has decoded.
    loaded: tokio::sync::Mutex<Option<String>>,
}
impl Process {
    fn start(app: &AppHandle) -> Result<Process, AppError> {
        let failed = || AppError::new("font_engine", "تعذّر تشغيل محرّك الخطوط.");
        let resources = resources(app).ok_or_else(|| {
            AppError::new(
                "font_resources",
                "ملفات مكتشف الخطوط ناقصة. أعد تثبيت PickerHub.",
            )
        })?;
        let home = app.state::<AppState>().folder().join("fonts");
        let program = std::env::current_exe().map_err(|e| failed().with_detail(e))?;
        let mut command = Command::new(program);
        command
            .arg(FLAG)
            .arg(resources)
            .arg(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // Nothing the engine or its libraries print is kept or shown.
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window, below normal priority.
            command.creation_flags(0x0800_0000 | 0x0000_4000);
        }
        let mut child = command.spawn().map_err(|e| failed().with_detail(e))?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(failed());
        };
        let child = Arc::new(Mutex::new(child));
        let own = child.clone();
        let waiting: Waiting = Arc::default();
        let alive = Arc::new(AtomicBool::new(true));
        let heard = Arc::new(Mutex::new(Instant::now()));
        let (calls, living, last) = (waiting.clone(), alive.clone(), heard.clone());
        std::thread::Builder::new()
            .name("font-engine".into())
            .spawn(move || {
                let mut output = std::io::BufReader::new(output);
                while let Ok((reply, bytes)) = read::<Reply>(&mut output) {
                    *last.lock().unwrap() = Instant::now();
                    let mut calls = calls.lock().unwrap();
                    let (id, outcome) = match reply {
                        Reply::Progress { id, done, total } => {
                            if let Some(report) = calls.get(&id).and_then(|c| c.report.as_ref()) {
                                report(done, total);
                            }
                            continue;
                        }
                        Reply::Done { id, value } => (id, Ok((value, bytes))),
                        Reply::Failed { id, failure } => (id, Err(Fault::Failure(failure))),
                    };
                    if let Some(call) = calls.remove(&id) {
                        let _ = call.done.send(outcome);
                    }
                }
                living.store(false, Ordering::SeqCst);
                for (_, call) in calls.lock().unwrap().drain() {
                    let _ = call.done.send(Err(Fault::Gone));
                }
                // Its output is closed, so it is ending: collected here, never left as a zombie.
                let _ = own.lock().unwrap().wait();
            })
            .map_err(|e| failed().with_detail(e))?;
        Ok(Process {
            child,
            input: Mutex::new(input),
            waiting,
            alive,
            heard,
            loaded: tokio::sync::Mutex::new(None),
        })
    }
    fn alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }
    fn end(&self) {
        self.alive.store(false, Ordering::SeqCst);
        let mut child = self.child.lock().unwrap();
        let _ = child.kill();
        let _ = child.wait();
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.end();
    }
}

/// Where the packaged fonts and language data are, whatever folder the app was started from.
fn resources(app: &AppHandle) -> Option<std::path::PathBuf> {
    let folder = app.path().resource_dir().ok()?;
    folder
        .join("fonts/trusted.json")
        .is_file()
        .then_some(folder)
}

/// Work that replaces earlier work of its kind: only the newest matters.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Match,
    Lines,
    Index,
}
#[derive(Default)]
pub struct Ask {
    /// The slot, and the interface's own name for the job.
    pub job: Option<(Slot, String)>,
    pub report: Option<Report>,
    pub seconds: u64,
}
#[derive(Default)]
pub struct Engine {
    process: Mutex<Option<Arc<Process>>>,
    next: AtomicU64,
    jobs: Mutex<HashMap<Slot, (u64, String)>>,
}

fn superseded() -> AppError {
    AppError::new("superseded", "أُلغيت قراءة الصورة")
}
pub fn error(failure: Failure) -> AppError {
    let (code, message) = match failure {
        Failure::Stopped => return superseded(),
        Failure::Resources => (
            "font_resources",
            "ملفات مكتشف الخطوط ناقصة. أعد تثبيت PickerHub.",
        ),
        Failure::Missing => ("font_missing", "لم يعد هذا الخط متاحاً. حدّث فهرس الخطوط."),
        Failure::Request => (
            "font_request",
            "تعذّر تنفيذ الطلب على هذه المنطقة. اختر منطقة أخرى.",
        ),
        Failure::Disk => ("font_disk", "تعذّرت الكتابة على القرص."),
        Failure::Recognizer => (
            "font_ocr",
            "تعذّرت قراءة النص. اكتبه بنفسك لمتابعة المطابقة.",
        ),
        Failure::PackFormat => ("font_pack_format", "هذا الملف ليس حزمة خطوط صالحة."),
        Failure::PackLimits => (
            "font_pack_limits",
            "حزمة الخطوط تتجاوز الحدود المسموحة أو تحوي ملفات غير متوقعة.",
        ),
        Failure::PackDamaged => ("font_pack_damaged", "حزمة الخطوط تالفة. لم يتغير شيء."),
        Failure::NoFonts => ("font_none", "لا توجد خطوط صالحة هنا."),
        Failure::License => (
            "font_license",
            "رخصة هذا الخط غير موثّقة، فلا يمكن حفظه أو فتح مصدره.",
        ),
    };
    AppError::new(code, message)
}

impl Engine {
    fn process(&self, app: &AppHandle) -> Result<Arc<Process>, AppError> {
        let mut slot = self.process.lock().unwrap();
        if let Some(process) = slot.as_ref().filter(|p| p.alive()) {
            return Ok(process.clone());
        }
        let process = Arc::new(Process::start(app)?);
        *slot = Some(process.clone());
        Ok(process)
    }
    fn signal(&self, id: u64) {
        let process = self.process.lock().unwrap().clone();
        if let Some(process) = process {
            // Off the caller's thread: the pipe may be busy taking in a picture.
            std::thread::spawn(move || {
                let mut input = process.input.lock().unwrap();
                let _ = write(&mut *input, &Call::Stop { id }, &[]);
            });
        }
    }
    /// Stops the named job if it is still the one running in its slot.
    pub fn cancel(&self, job: &str) {
        let id = {
            let mut jobs = self.jobs.lock().unwrap();
            let found = jobs.iter().find(|(_, (_, name))| name == job);
            let Some((slot, id)) = found.map(|(slot, (id, _))| (*slot, *id)) else {
                return;
            };
            jobs.remove(&slot);
            id
        };
        self.signal(id);
    }
    /// Ends the process and everything it holds; the next question starts another.
    pub fn close(&self) {
        let process = self.process.lock().unwrap().take();
        if let Some(process) = process {
            process.end();
        }
    }
    pub fn holds(&self) -> bool {
        self.process
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|p| p.alive())
    }

    async fn ask(
        &self,
        process: &Arc<Process>,
        id: u64,
        op: Op,
        bytes: Arc<[u8]>,
        report: Option<Report>,
        seconds: u64,
    ) -> Result<Outcome, AppError> {
        let (tx, rx) = oneshot::channel();
        process
            .waiting
            .lock()
            .unwrap()
            .insert(id, Waiter { done: tx, report });
        if !process.alive() {
            process.waiting.lock().unwrap().remove(&id);
            return Ok(Err(Fault::Gone));
        }
        let sender = process.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let mut input = sender.input.lock().unwrap();
            // A failed write shows as the process's end, which answers every waiting question.
            let _ = write(&mut *input, &Call::Do { id, op }, &bytes);
        });
        let limit = Duration::from_secs(seconds);
        let mut wait = limit;
        tokio::pin!(rx);
        loop {
            if let Ok(outcome) = tokio::time::timeout(wait, &mut rx).await {
                return Ok(outcome.unwrap_or(Err(Fault::Gone)));
            }
            let quiet = process.heard.lock().unwrap().elapsed();
            if quiet >= limit {
                process.end();
                return Err(AppError::new(
                    "font_timeout",
                    "استغرقت العملية وقتاً طويلاً فأُوقفت. جرّب منطقة أصغر.",
                ));
            }
            wait = limit - quiet;
        }
    }

    /// One question and its answer. A process that left while it was being asked is replaced once.
    pub async fn call(
        &self,
        app: &AppHandle,
        op: Op,
        mut ask: Ask,
    ) -> Result<(Value, Vec<u8>), AppError> {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some((slot, name)) = &ask.job {
            let old = self.jobs.lock().unwrap().insert(*slot, (id, name.clone()));
            if let Some((old, _)) = old {
                self.signal(old);
            }
        }
        let current = |ask: &Ask| {
            ask.job.as_ref().is_none_or(|(slot, _)| {
                self.jobs
                    .lock()
                    .unwrap()
                    .get(slot)
                    .is_some_and(|j| j.0 == id)
            })
        };
        let nothing: Arc<[u8]> = Arc::from(Vec::new());
        let mut result = Err(AppError::new("font_engine", "تعذّر تشغيل محرّك الخطوط."));
        for _ in 0..2 {
            if !current(&ask) {
                result = Err(superseded());
                break;
            }
            let process = self.process(app)?;
            if let Some(source) = op.source() {
                let mut loaded = process.loaded.lock().await;
                if loaded.as_deref() != Some(source) {
                    match self.open(app, &process, source).await? {
                        Ok(_) => *loaded = Some(source.to_string()),
                        Err(Fault::Gone) => continue,
                        Err(Fault::Failure(_)) => return Err(crate::images::unreadable()),
                    }
                }
            }
            let report = ask.report.take();
            let outcome = self
                .ask(
                    &process,
                    id,
                    op.clone(),
                    nothing.clone(),
                    report,
                    ask.seconds.max(20),
                )
                .await?;
            match outcome {
                Ok(answer) => {
                    result = Ok(answer);
                    break;
                }
                Err(Fault::Failure(failure)) => {
                    result = Err(error(failure));
                    break;
                }
                Err(Fault::Gone) => {}
            }
        }
        if !current(&ask) {
            return Err(superseded());
        }
        if let Some((slot, _)) = &ask.job {
            self.jobs.lock().unwrap().remove(slot);
        }
        result
    }
    async fn open(
        &self,
        app: &AppHandle,
        process: &Arc<Process>,
        source: &str,
    ) -> Result<Outcome, AppError> {
        let sources = app.state::<Sources>().inner().clone();
        let bytes = sources.bytes(source).await?;
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let op = Op::Open {
            source: source.to_string(),
        };
        self.ask(process, id, op, bytes, None, 60).await
    }
    /// Gives a new picture to the engine and returns its size and a preview.
    pub async fn show(&self, app: &AppHandle, source: &str) -> Result<(Value, Vec<u8>), AppError> {
        for _ in 0..2 {
            let process = self.process(app)?;
            let mut loaded = process.loaded.lock().await;
            match self.open(app, &process, source).await? {
                Ok(shown) => {
                    *loaded = Some(source.to_string());
                    return Ok(shown);
                }
                Err(Fault::Gone) => {}
                Err(Fault::Failure(_)) => return Err(crate::images::unreadable()),
            }
        }
        Err(crate::images::unreadable())
    }
}
