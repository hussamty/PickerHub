//! PickerHub's own palettes: the set bundled with the app, and the weekly files that add to it.
//!
//! A file holds a schema version, its editions and its palettes. `curation/` has the sources, one file for
//! each edition, and `scripts/palettes.py` turns them into `src/palettes.json`. Nothing is read without going
//! through `parse`, which refuses a file with one bad entry: a palette is right or it isn't published.
use crate::color::Color;
use crate::names::{self, oklch};
use crate::palette_engine::{APART, Five, LEAD};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

pub const SCHEMA: u32 = 1;
/// The day the first palette of the bundled set is shown: 1 January 2027, counted from 1970.
const FIRST_DAY: i64 = 20_819;
/// No lead color returns within two weeks, nor one closer to it than the colors of a palette may be.
pub const QUIET_DAYS: usize = 14;
pub const LEADS_APART: f64 = APART;
/// The least difference between any two palettes of the set (`palette_engine::between`).
pub const UNLIKE: f64 = 0.06;
/// The most of the set one hue family may lead.
pub const FAMILY_SHARE: f64 = 0.2;
pub const MOODS: [&str; 12] = [
    "calm", "warm", "natural", "cool", "vivid", "deep", "soft", "earthy", "playful", "elegant",
    "retro", "fresh",
];
pub const USES: [&str; 8] = [
    "web",
    "app",
    "brand",
    "social",
    "packaging",
    "editorial",
    "interior",
    "event",
];
/// The compositions `ui/src/lib/art.ts` can draw a palette as.
pub const ART: [&str; 14] = [
    "sun", "arches", "star", "tiles", "petals", "blocks", "orbit", "ribbons", "leaves", "steps",
    "fans", "table", "sails", "moon",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    pub ar: String,
    pub en: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edition {
    pub id: String,
    pub name: Words,
    pub note: Words,
    /// A trend edition's season, as dates. When it has passed the palettes stay in the gallery and leave
    /// the daily choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: Words,
    pub note: Words,
    /// Ground, ink, lead, second, pop.
    pub colors: [String; 5],
    pub moods: Vec<String>,
    pub uses: Vec<String>,
    pub edition: String,
    /// The day it was published. In a weekly file, also the day it is the palette of.
    pub date: String,
    pub art: String,
}
impl Entry {
    /// `parse` has read the colors, so this can't fail for an entry that came through it.
    pub fn five(&self) -> Five {
        Five::parse(&self.colors).expect("a parsed palette has five colors")
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    pub schema: u32,
    pub license: String,
    pub editions: Vec<Edition>,
    /// The palettes in the order their days come, starting over at the end.
    pub palettes: Vec<Entry>,
    /// The order of the days once a trend edition's season has passed: the ids of all the other palettes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evergreen: Vec<String>,
}

/// Days since 1970 of a `YYYY-MM-DD` date (Howard Hinnant's `days_from_civil`), or `None` when it is not one.
pub fn day(date: &str) -> Option<i64> {
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let part = |r: std::ops::Range<usize>| {
        let s = &date.get(r)?;
        s.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| s.parse::<i64>().ok())?
    };
    let (y, m, d) = (part(0..4)?, part(5..7)?, part(8..10)?);
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    let of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468)
}

fn slug(s: &str) -> bool {
    (2..=48).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
fn arabic(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}
/// Both languages, within `max` characters, each in its own script.
fn complete(words: &Words, max: usize) -> bool {
    let fits = |s: &str| {
        let n = s.chars().count();
        (2..=max).contains(&n) && s.trim() == s && !s.chars().any(char::is_control)
    };
    fits(&words.ar) && fits(&words.en) && arabic(&words.ar) && !arabic(&words.en)
}

/// Everything wrong with one entry, in words for the curator.
pub fn faults(entry: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |what: String| out.push(format!("{}: {what}", entry.id));
    if !slug(&entry.id) {
        say("the id must be lowercase letters, digits and dashes".into());
    }
    if !complete(&entry.name, 40) {
        say("the name needs both languages, 2 to 40 characters each".into());
    }
    if !complete(&entry.note, 140) {
        say("the note needs both languages, up to 140 characters each".into());
    }
    if entry.moods.is_empty() || entry.moods.len() > 3 {
        say("one to three moods".into());
    }
    for (list, known) in [(&entry.moods, &MOODS[..]), (&entry.uses, &USES[..])] {
        for (i, tag) in list.iter().enumerate() {
            if !known.contains(&tag.as_str()) || list[..i].contains(tag) {
                say(format!("unknown or repeated tag {tag}"));
            }
        }
    }
    if entry.uses.is_empty() || entry.uses.len() > 4 {
        say("one to four uses".into());
    }
    if !ART.contains(&entry.art.as_str()) {
        say(format!("unknown composition {}", entry.art));
    }
    if day(&entry.date).is_none() {
        say(format!("{} is not a date", entry.date));
    }
    match Five::parse(&entry.colors) {
        None => say("five colors as #RRGGBB".into()),
        Some(five) => {
            for p in five.problems() {
                say(format!("{} ({})", p.detail, p.code));
            }
        }
    }
    out
}
/// What is wrong with a set as a whole: repeats, near-copies, and one hue family taking over.
pub fn set_faults(palettes: &[Entry]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: [HashSet<&str>; 3] = Default::default();
    for e in palettes {
        for (set, value) in seen.iter_mut().zip([&e.id, &e.name.en, &e.name.ar]) {
            if !set.insert(value) {
                out.push(format!("{}: {value} is used twice", e.id));
            }
        }
    }
    let fives: Vec<Option<Five>> = palettes.iter().map(|e| Five::parse(&e.colors)).collect();
    for (i, a) in fives.iter().enumerate() {
        for (j, b) in fives.iter().enumerate().skip(i + 1) {
            if let (Some(a), Some(b)) = (a, b) {
                let apart = crate::palette_engine::between(a, b);
                if apart < UNLIKE {
                    out.push(format!(
                        "{} and {} look alike ({apart:.3})",
                        palettes[i].id, palettes[j].id
                    ));
                }
            }
        }
    }
    if palettes.len() >= 30 {
        let mut led: BTreeMap<&str, usize> = BTreeMap::new();
        for five in fives.iter().flatten() {
            *led.entry(family(five.0[LEAD])).or_default() += 1;
        }
        for (name, count) in led {
            if count as f64 > palettes.len() as f64 * FAMILY_SHARE {
                out.push(format!("{name} leads {count} of {}", palettes.len()));
            }
        }
    }
    out
}
/// Leads that come back too soon when palettes are shown in this order, over and over.
pub fn order_faults(palettes: &[&Entry]) -> Vec<String> {
    let leads: Vec<Color> = palettes.iter().map(|e| e.five().0[LEAD]).collect();
    let n = leads.len();
    if n <= QUIET_DAYS {
        return Vec::new();
    }
    (0..n)
        .flat_map(|i| (1..=QUIET_DAYS).map(move |back| (i, (i + n - back) % n)))
        .filter(|(i, j)| leads[*i].delta_e(leads[*j]) < LEADS_APART)
        .map(|(i, j)| format!("{} comes too soon after {}", palettes[i].id, palettes[j].id))
        .collect()
}
/// The palettes of the evergreen order; an error names an id that is missing, repeated or in a season.
pub fn evergreen(set: &Collection) -> Result<Vec<&Entry>, String> {
    let trend = |e: &Entry| {
        set.editions
            .iter()
            .any(|x| x.id == e.edition && x.until.is_some())
    };
    let mut left: Vec<&Entry> = set.palettes.iter().filter(|e| !trend(e)).collect();
    let mut out = Vec::new();
    for id in &set.evergreen {
        let at = left
            .iter()
            .position(|e| e.id == *id)
            .ok_or_else(|| format!("evergreen: {id}"))?;
        out.push(left.swap_remove(at));
    }
    match left.first() {
        Some(e) if !set.evergreen.is_empty() => Err(format!("evergreen: {} is missing", e.id)),
        _ => Ok(out),
    }
}
/// The hue family of a color, as the gallery's filter names it.
pub fn family(color: Color) -> &'static str {
    let (l, c, h) = oklch(color);
    names::family(l, c, h).english()
}

/// Reads and checks a file. The error says what is wrong, for the curator and the log.
pub fn parse(text: &str) -> Result<Collection, String> {
    let set: Collection = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if set.schema != SCHEMA {
        return Err(format!("schema {} is not {SCHEMA}", set.schema));
    }
    let mut out = Vec::new();
    for e in &set.editions {
        if !slug(&e.id) || !complete(&e.name, 40) || !complete(&e.note, 140) {
            out.push(format!("edition {} is incomplete", e.id));
        }
        if e.until.as_deref().is_some_and(|d| day(d).is_none()) {
            out.push(format!("edition {} has a bad date", e.id));
        }
    }
    for p in &set.palettes {
        out.extend(faults(p));
    }
    out.extend(set_faults(&set.palettes));
    out.extend(evergreen(&set).err());
    if set.palettes.is_empty() {
        out.push("no palettes".into());
    }
    if out.is_empty() {
        Ok(set)
    } else {
        Err(out.join("\n"))
    }
}

/// The set that ships with the app, in the order its days come.
pub fn bundled() -> &'static Collection {
    static SET: OnceLock<Collection> = OnceLock::new();
    SET.get_or_init(|| {
        serde_json::from_str(include_str!("palettes.json"))
            .expect("the bundled palettes are checked by the tests")
    })
}

/// A palette as the gallery lists it, with what its filters ask for.
#[derive(Clone, Debug, Serialize)]
pub struct Card<'a> {
    #[serde(flatten)]
    pub entry: &'a Entry,
    pub on: [String; 5],
    /// The lead's hue family, in English (`names::Family`).
    pub family: &'static str,
    /// `light`, `deep` or `mid`: how the three accents weigh together.
    pub weight: &'static str,
}
pub fn card(entry: &Entry) -> Card<'_> {
    let five = entry.five();
    // The lead covers more than the other two together, so it counts as much.
    let light = |i: usize| oklch(five.0[i]).0;
    let weight = (light(LEAD) * 2. + light(3) + light(4)) / 4.;
    Card {
        entry,
        on: five.0.map(|c| five.on(c).hex()),
        family: family(five.0[LEAD]),
        // About a third of the launch set each.
        weight: if weight >= 0.7 {
            "light"
        } else if weight < 0.645 {
            "deep"
        } else {
            "mid"
        },
    }
}

/// The last day of the first season to pass, if the set has a trend edition.
pub fn season_ends(set: &Collection) -> Option<i64> {
    set.editions
        .iter()
        .filter_map(|e| day(e.until.as_deref()?))
        .min()
}
/// The palette of a day, counted from 1970: the same for everyone with the same set. A weekly palette
/// has a day of its own. Every other day takes the next palette in order, and once a trend edition's
/// season has passed the evergreen order takes over. The script arranges both so that like leads stay two
/// weeks apart, also across the change.
pub fn of_day<'a>(set: &'a Collection, weekly: &'a [Entry], today: i64) -> &'a Entry {
    if let Some(e) = weekly.iter().find(|e| day(&e.date) == Some(today)) {
        return e;
    }
    if let Some(end) = season_ends(set)
        && today > end
        && !set.evergreen.is_empty()
    {
        let id = &set.evergreen[(today - end - 1).rem_euclid(set.evergreen.len() as i64) as usize];
        if let Some(e) = set.palettes.iter().find(|e| e.id == *id) {
            return e;
        }
    }
    &set.palettes[(today - FIRST_DAY).rem_euclid(set.palettes.len() as i64) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_counted_as_calendars_do() {
        assert_eq!(day("1970-01-01"), Some(0));
        assert_eq!(day("2027-01-01"), Some(FIRST_DAY));
        assert_eq!(
            day("2028-03-01").unwrap() - day("2028-02-28").unwrap(),
            2,
            "2028 is a leap year"
        );
        for bad in [
            "2027-13-01",
            "2027-1-1",
            "27-01-0100",
            "2027/01/01",
            "٢٠٢٧-٠١-٠١",
            "",
        ] {
            assert_eq!(day(bad), None, "{bad}");
        }
    }
    #[test]
    fn the_bundled_set_passes_every_check() {
        let set = parse(include_str!("palettes.json")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(set.palettes.len(), 120);
        assert_eq!(
            order_faults(&set.palettes.iter().collect::<Vec<_>>()),
            Vec::<String>::new()
        );
        let evergreen = evergreen(&set).unwrap();
        assert_eq!(evergreen.len(), 105);
        assert_eq!(order_faults(&evergreen), Vec::<String>::new());
        for e in &set.palettes {
            assert!(
                set.editions.iter().any(|x| x.id == e.edition),
                "{} has no edition",
                e.id
            );
        }
        for list in [
            MOODS
                .map(|m| {
                    set.palettes
                        .iter()
                        .filter(|p| p.moods.iter().any(|x| x == m))
                        .count()
                })
                .to_vec(),
            USES.map(|m| {
                set.palettes
                    .iter()
                    .filter(|p| p.uses.iter().any(|x| x == m))
                    .count()
            })
            .to_vec(),
            ART.map(|m| set.palettes.iter().filter(|p| p.art == m).count())
                .to_vec(),
        ] {
            assert!(
                list.iter().all(|n| *n >= 4),
                "a filter with almost nothing in it: {list:?}"
            );
        }
    }
    #[test]
    fn the_new_set_is_livelier_than_the_old_one() {
        // The audit's numbers: 1.9 of 7 cards with visible color, and light grounds 0.004 apart.
        let set = bundled();
        let fives: Vec<Five> = set.palettes.iter().map(Entry::five).collect();
        let vivid: usize = fives
            .iter()
            .flat_map(|f| f.0)
            .filter(|c| oklch(*c).1 >= 0.05)
            .count();
        assert!(
            vivid as f64 / fives.len() as f64 >= 3.,
            "{vivid} colorful cards"
        );
        for part in [0, 1] {
            let mut gaps: Vec<f64> = Vec::new();
            for (i, a) in fives.iter().enumerate() {
                gaps.extend(fives[i + 1..].iter().map(|b| a.0[part].delta_e(b.0[part])));
            }
            gaps.sort_by(f64::total_cmp);
            let median = gaps[gaps.len() / 2];
            assert!(
                median >= if part == 0 { 0.025 } else { 0.07 },
                "part {part}: {median:.3}"
            );
        }
    }
    #[test]
    fn every_day_has_its_palette_and_leads_keep_their_distance() {
        let set = bundled();
        let start = day("2026-12-20").unwrap();
        let mut last: Vec<Color> = Vec::new();
        for d in start..start + 900 {
            let e = of_day(set, &[], d);
            assert_eq!(e, of_day(set, &[], d));
            let lead = e.five().0[LEAD];
            for (back, before) in last.iter().rev().take(QUIET_DAYS).enumerate() {
                assert!(
                    lead.delta_e(*before) >= LEADS_APART,
                    "{} {} days after a like lead",
                    e.id,
                    back + 1
                );
            }
            last.push(lead);
        }
    }
    #[test]
    fn a_season_that_has_passed_leaves_the_daily_choice() {
        let set = bundled();
        let edition = set
            .editions
            .iter()
            .find(|e| e.until.is_some())
            .expect("a trend edition");
        let end = day(edition.until.as_deref().unwrap()).unwrap();
        let shown =
            |from: i64| (from..from + 200).any(|d| of_day(set, &[], d).edition == edition.id);
        assert!(shown(FIRST_DAY) && !shown(end + 1));
    }
    #[test]
    fn the_gallery_filters_divide_the_set() {
        let cards: Vec<Card> = bundled().palettes.iter().map(card).collect();
        for weight in ["light", "mid", "deep"] {
            let n = cards.iter().filter(|c| c.weight == weight).count();
            assert!((20..=70).contains(&n), "{n} are {weight}");
        }
        let json = serde_json::to_value(&cards[0]).unwrap();
        assert!(json["name"]["ar"].is_string() && json["colors"].as_array().unwrap().len() == 5);
    }
    #[test]
    fn a_weekly_palette_is_shown_on_its_own_day() {
        let set = bundled();
        let mut e = set.palettes[3].clone();
        e.date = "2027-02-02".into();
        let weekly = [e];
        let d = day("2027-02-02").unwrap();
        assert_eq!(of_day(set, &weekly, d), &weekly[0]);
        assert_ne!(of_day(set, &weekly, d + 1), &weekly[0]);
    }
    #[test]
    fn one_bad_entry_refuses_the_file() {
        let mut set = bundled().clone();
        set.palettes.truncate(3);
        set.evergreen.clear();
        let text = |s: &Collection| serde_json::to_string(s).unwrap();
        assert!(parse(&text(&set)).is_ok());
        let spoil = |f: &dyn Fn(&mut Collection)| {
            let mut s = set.clone();
            f(&mut s);
            parse(&text(&s)).unwrap_err()
        };
        assert!(spoil(&|s| s.schema = 2).contains("schema"));
        assert!(spoil(&|s| s.palettes[1].name.ar = "Olive".into()).contains("both languages"));
        assert!(spoil(&|s| s.palettes[1].colors[2] = "red".into()).contains("five colors"));
        assert!(
            spoil(&|s| s.palettes[1].colors[2] = s.palettes[1].colors[3].clone()).contains("close")
        );
        assert!(spoil(&|s| s.palettes[1].id = s.palettes[0].id.clone()).contains("used twice"));
        assert!(
            spoil(&|s| s.palettes[1].colors = s.palettes[0].colors.clone()).contains("look alike")
        );
        assert!(spoil(&|s| s.palettes[1].moods = vec!["loud".into()]).contains("tag"));
        assert!(spoil(&|s| s.palettes.clear()).contains("no palettes"));
        assert!(spoil(&|s| s.evergreen = vec!["gone".into()]).contains("evergreen"));
        assert!(parse("{}").is_err() && parse("").is_err());
        let more = text(&set).replacen("{", "{\"extra\":1,", 1);
        assert!(parse(&more).is_err(), "an unknown field");
    }
}
