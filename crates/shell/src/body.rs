//! What a request carries besides plain arguments: a file's bytes, and its name beside them.
use crate::images::percent_decode;
use crate::state::AppError;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::borrow::Cow;
use tauri::ipc::{InvokeBody, Request};

/// The bytes in a request. A desktop's web view sends them as they are. Android's can't put any in a request, so
/// from there they come as text (`send` in ui/src/lib/ipc.ts).
pub fn bytes<'a>(request: &'a Request<'_>) -> Result<Cow<'a, [u8]>, AppError> {
    of(request.body()).ok_or_else(|| AppError::new("invalid", "طلب غير صالح."))
}
fn of(body: &InvokeBody) -> Option<Cow<'_, [u8]>> {
    match body {
        InvokeBody::Raw(bytes) => Some(Cow::Borrowed(bytes)),
        InvokeBody::Json(value) => {
            let text = value.get("base64")?.as_str()?;
            STANDARD.decode(text).ok().map(Cow::Owned)
        }
    }
}
/// A header's text. Headers are ASCII, so the interface percent-encodes the names of files.
pub fn header(request: &Request<'_>, name: &str) -> Option<String> {
    let value = request.headers().get(name)?.to_str().ok()?;
    Some(percent_decode(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bytes_come_as_they_are_or_as_text() {
        let raw = InvokeBody::Raw(vec![0, 159, 255]);
        assert_eq!(of(&raw).as_deref(), Some(&[0, 159, 255][..]));
        let text = InvokeBody::Json(json!({"base64": "AJ//"}));
        assert_eq!(of(&text).as_deref(), Some(&[0, 159, 255][..]));
        let empty = InvokeBody::Json(json!({"base64": ""}));
        assert_eq!(of(&empty).as_deref(), Some(&[][..]));
        for other in [json!([1, 2]), json!({"base64": "%%"}), json!(null)] {
            assert!(of(&InvokeBody::Json(other)).is_none());
        }
    }
}
