//! WebKit draws the page in a process of its own, which a graphics driver can bring down. The window would then
//! stay blank until the app is started again, so the page is loaded again instead. Nothing is lost by it: the
//! library and its undo history live in this process, and the page opens where it was.
use std::cell::RefCell;
use std::time::{Duration, Instant};
use webkit2gtk::WebViewExt;

/// A page that ends this often within a minute is left alone: loading it again isn't the cure.
const TRIES: usize = 3;

pub fn keep(window: &tauri::WebviewWindow) {
    let watched = window.with_webview(|webview| {
        let ends = RefCell::new(Vec::<Instant>::new());
        webview
            .inner()
            .connect_web_process_terminated(move |view, reason| {
                let mut ends = ends.borrow_mut();
                ends.retain(|at| at.elapsed() < Duration::from_secs(60));
                eprintln!("PickerHub: the page's process ended ({reason:?})");
                crate::support::failed("page", "ended");
                if ends.len() < TRIES {
                    ends.push(Instant::now());
                    // `reload` does nothing for a page that never finished loading.
                    match view.uri() {
                        Some(address) => view.load_uri(&address),
                        None => view.reload(),
                    }
                }
            });
    });
    if let Err(e) = watched {
        eprintln!("PickerHub: the page isn't watched ({e})");
    }
}
