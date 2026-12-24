//! The daily palette and the gallery: the bundled collection, and the engine's answers for five colors.
use crate::state::{AppError, AppState};
use crate::weekly::{self, Weekly};
use pickerhub::collection::{self, Entry, MOODS};
use pickerhub::palette_engine::{Five, View, assign, shuffle};
use serde_json::{Map, Value, json};
use std::path::Path;
use tauri::State;

fn bad() -> AppError {
    AppError::new("invalid", "طلب غير صالح.")
}
fn five(colors: &[String]) -> Result<Five, AppError> {
    Five::parse(colors).ok_or_else(bad)
}

/// How much each mood appeals, as the daily page learned it: known moods, each from -6 to 6.
pub fn is_taste(value: &Value) -> bool {
    value.as_object().is_some_and(|map| {
        map.iter().all(|(mood, score)| {
            MOODS.contains(&mood.as_str())
                && score.as_f64().is_some_and(|n| (-6. ..=6.).contains(&n))
        })
    })
}
/// The moods PickerHub 1.1 to 2.0.1-beta.2 learned. Their file stays where it is, for a return to them.
fn old_taste(folder: &Path) -> Value {
    let read = || -> Option<Value> {
        let text = std::fs::read_to_string(folder.join("daily_palette_state.json")).ok()?;
        let state: Value = serde_json::from_str(&text).ok()?;
        let moods: Map<String, Value> = state["preferences"]["moods"]
            .as_object()?
            .iter()
            .filter(|(mood, _)| MOODS.contains(&mood.as_str()))
            .filter_map(|(mood, n)| Some((mood.clone(), json!(n.as_f64()?.clamp(-6., 6.)))))
            .collect();
        Some(Value::Object(moods))
    };
    read().unwrap_or_else(|| json!({}))
}

/// The whole collection, once: every palette with what the gallery filters by. The weekly ones come first,
/// the newest of them at the top; one meant for a day to come waits for it.
#[tauri::command]
pub fn collection(
    state: State<'_, AppState>,
    weekly: State<'_, Weekly>,
    today: String,
) -> Result<Value, AppError> {
    let today = collection::day(&today).ok_or_else(bad)?;
    weekly::load(&state, &weekly);
    let set = collection::bundled();
    let mut extra = weekly.palettes();
    extra.retain(|e| collection::day(&e.date).is_some_and(|d| d <= today));
    extra.sort_by(|a, b| b.date.cmp(&a.date));
    let mut editions = serde_json::to_value(&set.editions).map_err(|_| bad())?;
    if let (false, Some(list)) = (extra.is_empty(), editions.as_array_mut()) {
        let name = |ar: &str, en: &str| json!({"ar": ar, "en": en});
        list.insert(0, json!({"id": "weekly", "name": name("كل أسبوع", "Weekly"), "note": name("سبع لوحات جديدة كل أسبوع.", "Seven new palettes every week.")}));
    }
    Ok(json!({
        "license": set.license,
        "editions": editions,
        "palettes": extra.iter().chain(&set.palettes).map(collection::card).collect::<Vec<_>>(),
        "moods": MOODS,
        "uses": collection::USES,
        "taste": old_taste(state.folder()),
    }))
}
/// The palettes of `count` days from `from` (a local date, `YYYY-MM-DD`), as ids.
#[tauri::command]
pub fn palette_days(
    weekly: State<'_, Weekly>,
    from: String,
    count: i64,
) -> Result<Vec<String>, AppError> {
    days(&weekly.palettes(), &from, count)
}
fn days(weekly: &[Entry], from: &str, count: i64) -> Result<Vec<String>, AppError> {
    let first = collection::day(from).ok_or_else(bad)?;
    Ok((first..first + count.clamp(1, 31))
        .map(|d| {
            collection::of_day(collection::bundled(), weekly, d)
                .id
                .clone()
        })
        .collect())
}
#[tauri::command]
pub fn palette_view(colors: Vec<String>) -> Result<View, AppError> {
    Ok(five(&colors)?.view())
}
/// The palette warmer or cooler, deeper or lighter, livelier or calmer; each from -1 to 1.
#[tauri::command]
pub fn palette_tune(
    colors: Vec<String>,
    warmth: f64,
    depth: f64,
    energy: f64,
) -> Result<View, AppError> {
    Ok(five(&colors)?.adjust(warmth, depth, energy).view())
}
/// New colors for the parts that aren't locked. The next seed gives the next idea.
#[tauri::command]
pub fn palette_shuffle(
    colors: Vec<String>,
    locked: [bool; 5],
    seed: u64,
) -> Result<View, AppError> {
    let from = five(&colors)?;
    let models: Vec<Five> = collection::bundled()
        .palettes
        .iter()
        .map(Entry::five)
        .collect();
    Ok(shuffle(&from, locked, &models, seed).view())
}

/// Any palette shown at work: its colors as the five parts, and which of them had to be made.
#[tauri::command]
pub fn palette_assign(colors: Vec<String>) -> Result<Value, AppError> {
    let read = |h: &String| Five::parse(&[h, h, h, h, h]).map(|f| f.0[0]);
    let colors: Vec<_> = colors
        .iter()
        .take(64)
        .map(read)
        .collect::<Option<_>>()
        .ok_or_else(bad)?;
    let (five, made) = assign(&colors);
    Ok(json!({"view": five.view(), "made": made}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn taste_is_known_moods_within_bounds() {
        assert!(is_taste(&json!({})) && is_taste(&json!({"calm": 2, "retro": -6.0})));
        for bad in [
            json!(null),
            json!([1]),
            json!({"loud": 1}),
            json!({"calm": 7}),
            json!({"calm": "2"}),
        ] {
            assert!(!is_taste(&bad), "{bad}");
        }
    }
    #[test]
    fn the_old_moods_carry_over_and_the_old_file_stays() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(old_taste(dir.path()), json!({}));
        let file = dir.path().join("daily_palette_state.json");
        let text = json!({"schema_version": 1, "signature": "x", "preferences": {"moods": {"calm": 4, "warm": -9, "gone": 1}}}).to_string();
        std::fs::write(&file, &text).unwrap();
        assert_eq!(old_taste(dir.path()), json!({"calm": 4.0, "warm": -6.0}));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        std::fs::write(&file, "damaged").unwrap();
        assert_eq!(old_taste(dir.path()), json!({}));
    }
    #[test]
    fn requests_are_checked() {
        let colors: Vec<String> = collection::bundled().palettes[0].colors.to_vec();
        assert_eq!(
            palette_view(colors.clone()).unwrap().colors.to_vec(),
            colors
        );
        assert!(palette_view(colors[..4].to_vec()).is_err());
        assert!(days(&[], "2027-02-30x", 7).is_err());
        assert_eq!(days(&[], "2027-01-01", 7).unwrap().len(), 7);
        assert_eq!(days(&[], "2027-01-01", 9999).unwrap().len(), 31);
    }
}
